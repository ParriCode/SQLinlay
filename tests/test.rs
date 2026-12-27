use sqlinlay::include_sql;

#[test]
fn prueba() {
    let resultado = include_sql!("consulta.sql");
    println!("resultado ={}", resultado);
}
