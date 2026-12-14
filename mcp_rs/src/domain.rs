//
// dominio: la logica del negocio, en Rust puro.
// No sabe nada de MCP, JSON, HTTP ni stdio: se puede probar
// y reutilizar sin ninguna de esas capas.
//

pub fn saludar(nombre: &str) -> String {
    format!("hola, {nombre}")
}

pub fn sumar(a: i64, b: i64) -> i64 {
    a + b
}
