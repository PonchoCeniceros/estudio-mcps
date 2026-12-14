//
// params: el contrato de entrada de cada tool.
// Deserialize -> serde convierte el JSON que manda el modelo en estos structs.
// JsonSchema  -> schemars genera el esquema que el modelo lee en tools/list.
//
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct SaludoParams {
    #[schemars(description = "nombre de la persona a saludar")]
    pub nombre: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct SumaParams {
    #[schemars(description = "primer numero")]
    pub a: i64,
    #[schemars(description = "segundo numero")]
    pub b: i64,
}
