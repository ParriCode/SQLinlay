use rusqlite::Connection;
use sqlinlay::include_sql;

const ORIGINAL: &str = include_str!("example.sql");
const MINIFIED: &str = include_sql!("examples/example.sql");

fn main() -> rusqlite::Result<()> {
    println!("=== SQL minificado ===\n{MINIFIED}\n");
    println!("Tamaño: {} -> {} bytes\n", ORIGINAL.len(), MINIFIED.len());

    // El SQL minificado se ejecuta tal cual en una base de datos en memoria
    let conn = Connection::open_in_memory()?;
    conn.execute_batch(MINIFIED)?;

    println!("=== Filas insertadas ===");
    let mut stmt = conn.prepare(r#"SELECT n, name, note FROM "my  table" ORDER BY n"#)?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let (n, name, note): (i64, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
        println!("{n:>2} | {name:<11} | {note:?}");
    }
    Ok(())
}
