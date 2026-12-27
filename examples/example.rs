use sqlinlay::include_sql;

fn main() {
    let content = include_sql!("examples/example.sql");

    println!("SQL binary content ====\n=======================\n{content}\n======================");
}
