//! Cada test comprueba una sola parte de `examples/example.sql`, para saber cual se ha roto.
//! El ultimo, `general`, compara el script entero: original contra minificado.

use rusqlite::fallible_iterator::FallibleIterator;
use rusqlite::{Batch, Connection, types::Value};
use sqlinlay::include_sql;

const ORIGINAL: &str = include_str!("../examples/example.sql");
const MINIFIED: &str = include_sql!("examples/example.sql");

type Rows = Vec<Vec<Value>>;

// Posicion de cada SELECT dentro de example.sql
const OPERATORS: usize = 0;
const GLUED_COMMENTS: usize = 1;
const QUOTED_ALIAS: usize = 2;
const FINAL_QUERY: usize = 3;
const BRACKETS: usize = 4;
const VARIABLES: usize = 5;

/// Ejecuta el script y devuelve la base de datos y las filas de cada SELECT.
/// No se miran los nombres de columna: SQLite los saca del texto fuente,
/// asi que pueden cambiar al quitar comentarios.
fn run(sql: &str) -> (Connection, Vec<Rows>) {
    run_until(sql, usize::MAX)
}

/// Como `run`, pero se para tras `max` SELECT. Asi una parte rota no hace fallar a las anteriores.
fn run_until(sql: &str, max: usize) -> (Connection, Vec<Rows>) {
    let conn = Connection::open_in_memory().unwrap();
    let mut selects = Vec::new();
    let mut batch = Batch::new(&conn, sql);
    while let Some(mut stmt) = batch.next().expect("SQLite no acepta el SQL") {
        let cols = stmt.column_count();
        if cols == 0 {
            stmt.execute([]).unwrap();
        } else {
            selects.push(fetch(&mut stmt, cols));
        }
        if selects.len() == max {
            break;
        }
    }
    (conn, selects)
}

fn fetch(stmt: &mut rusqlite::Statement<'_>, cols: usize) -> Rows {
    // Cada variable recibe su propio nombre como valor, para comprobar que no cambia
    for i in 1..=stmt.parameter_count() {
        let name = stmt.parameter_name(i).unwrap().to_owned();
        stmt.raw_bind_parameter(i, name).unwrap();
    }
    stmt.raw_query()
        .mapped(|row| (0..cols).map(|i| row.get(i)).collect())
        .collect::<Result<_, _>>()
        .unwrap()
}

fn table(conn: &Connection) -> Rows {
    let mut stmt = conn
        .prepare(r#"SELECT id, name, note, n FROM "my  table" ORDER BY id"#)
        .unwrap();
    fetch(&mut stmt, 4)
}

/// Lee del SQL minificado la nota guardada en la fila `name`.
fn note(name: &str) -> String {
    let (conn, _) = run_until(MINIFIED, 1);
    conn.query_row(
        r#"SELECT note FROM "my  table" WHERE name = ?1"#,
        [name],
        |row| row.get(0),
    )
    .unwrap()
}

fn select(index: usize) -> Rows {
    run_until(MINIFIED, index + 1).1.swap_remove(index)
}

fn text(s: &str) -> Value {
    Value::Text(s.to_owned())
}

// ---------- Formato ----------

#[test]
fn comments_are_removed() {
    for comment in [
        "Cabecera",
        "falso comentario",
        "Comentario de línea",
        "backticks",
        "bloque dentro",
        "pegado",
        "y otro",
        "comentario final",
    ] {
        assert!(
            !MINIFIED.contains(comment),
            "queda el comentario {comment:?}"
        );
    }
}

#[test]
fn whitespace_is_collapsed() {
    assert!(MINIFIED.contains("id INTEGER PRIMARY KEY,"));
    assert!(MINIFIED.contains("ORDER BY n DESC;"));
    assert_eq!(MINIFIED, MINIFIED.trim());
}

// ---------- Contenido entre comillas ----------

#[test]
fn quoted_identifiers_are_preserved() {
    let (conn, _) = run_until(MINIFIED, 1);
    let name: String = conn
        .query_row(
            "SELECT name FROM sqlite_master WHERE type = 'table'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(name, "my  table");
}

#[test]
fn spaces_in_literal() {
    assert_eq!(note("plain"), "a    b    c");
}

#[test]
fn line_comment_in_literal() {
    assert_eq!(note("dash"), "x -- not a comment");
}

#[test]
fn block_comment_in_literal() {
    assert_eq!(note("block"), "x /* not a comment */ y");
}

#[test]
fn escaped_quotes() {
    assert_eq!(note("escaped"), "it's 'quoted'");
    assert_eq!(note("only-quotes"), "''");
}

#[test]
fn double_quotes_in_single_quotes() {
    assert_eq!(note("dq-inside"), "say \"hi\" ok");
}

#[test]
fn single_quotes_in_double_quotes() {
    assert_eq!(note("sq-inside"), "say 'hi' ok");
}

#[test]
fn semicolons_in_literal() {
    assert_eq!(note("semicolon"), "a; b; c;");
}

#[test]
fn newline_in_literal() {
    assert_eq!(note("newline"), "line1\nline2    with   spaces");
}

#[test]
fn utf8_in_literal() {
    assert_eq!(note("utf8"), "ñandú 日本 🦀 café");
}

#[test]
fn empty_literal() {
    assert_eq!(note("empty"), "");
}

// ---------- Consultas ----------

#[test]
fn operators_are_not_comments() {
    assert_eq!(select(OPERATORS), [[7, 13, 5, 20, 7].map(Value::Integer)]);
}

#[test]
fn comments_glued_to_tokens() {
    assert_eq!(select(GLUED_COMMENTS), [[1, 2].map(Value::Integer)]);
}

#[test]
fn space_before_quote_is_kept() {
    // 'a' 'b' es el valor a con alias b; 'a''b' es el valor a'b
    assert_eq!(select(QUOTED_ALIAS), [[text("a")]]);
}

#[test]
fn final_query() {
    let names: Vec<Value> = select(FINAL_QUERY)
        .into_iter()
        .map(|mut row| row.swap_remove(0))
        .collect();
    assert_eq!(names, ["escaped", "block", "dash"].map(text));
}

#[test]
fn bracket_identifiers_are_preserved() {
    assert_eq!(select(BRACKETS), [[1, 2, 3, 4].map(Value::Integer)]);
}

#[test]
fn variables_with_parentheses_are_preserved() {
    let names = ["$cfg2(a--b)", "$cfg(it's)", "@cfg(/*x*/)", ":ns::cfg(key)"];
    assert_eq!(select(VARIABLES)[0][..4], names.map(text));
}

#[test]
fn only_first_parentheses_belong_to_variable() {
    // El segundo parentesis es SQL normal: su comentario se cambia por un espacio
    assert!(MINIFIED.contains("$cfg(a--b)IN( )"));
    assert_eq!(select(VARIABLES)[0][4], Value::Integer(0));
}

// ---------- General ----------

#[test]
fn general() {
    let (original_db, original_selects) = run(ORIGINAL);
    let (minified_db, minified_selects) = run(MINIFIED);

    assert!(MINIFIED.len() < ORIGINAL.len());
    assert_eq!(table(&original_db), table(&minified_db));
    assert_eq!(original_selects, minified_selects);
}
