# SQLinlay

a lightweight Rust procedural macro that embeds and minifies SQL at compile time. The advantage over the `include_str!()` macro is that it removes comments and unnecessary whitespace with zero runtime overhead.

> **SQLite only.** SQLinlay currently supports the SQLite dialect. Other databases have different quoting and comment rules, so their SQL may be minified incorrectly.

## Usage

```rust,ignore
use sqlinlay::include_sql;

const QUERY: &str = include_sql!("queries/users.sql");
```

This file:

```sql
/* Active users */
SELECT  id,  name   -- only what we need
FROM    users
WHERE   status = 'on  hold';
```

is embedded in your binary as:

```sql
SELECT id, name FROM users WHERE status = 'on  hold';
```

The path is relative to the directory where `rustc` runs, usually the root of the package or workspace. It is **not** relative to the `.rs` file, unlike `include_str!()`.

## Examples

See the [`examples`](https://github.com/ParriCode/SQLinlay/tree/main/examples) directory to explore what SQLinlay can do. [`example.sql`](https://github.com/ParriCode/SQLinlay/blob/main/examples/example.sql) covers the tricky cases: comments inside strings, escaped and mixed quotes, multiline literals, UTF-8 and more.

Clone the repository and run it with:

```sh
cargo run --example example
```

It prints the minified SQL and runs it against an in-memory SQLite database.

## Features

| Feature  | Default | Description                |
|----------|---------|----------------------------|
| `sqlite` | yes     | Support for SQLite dialect |

At least one dialect must be enabled.

## Responsibilities

- Read SQL files during compilation.
- Remove single-line (`--`) and multiline (`/* ... */`) comments.
- Collapse consecutive whitespace into a single space.
- Preserve quoted strings, escaped quotes and quoted identifiers.
- Generate a static string literal containing the minified SQL.

## Design

SQLinlay follows the [KISS (Keep It Simple, Stupid) principle](https://lawsofsoftwareengineering.com/laws/kiss-principle/),
prioritizing simplicity and efficiency while avoiding unnecessary
abstractions and dependencies.

SQL is processed in a single pass, byte by byte, without building
an abstract syntax tree or allocating intermediate tokens.

Since all relevant SQL delimiters are ASCII characters, the input
can be safely processed without decoding individual Unicode characters
while we can support chinese codes for example.

Also, rust macro bring to us zero abstraction cost.

## Scope

SQLinlay is intentionally limited to lexical minification. SQL syntax validation, schema verification, query optimization and execution are outside the scope of this library.

## Limitations

- Identifiers in square brackets (`[my  column]`) are not treated as quoted. Use double quotes or backticks instead.
- Changing only the `.sql` file may not trigger a rebuild, because Cargo does not track it.
