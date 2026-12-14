//
// servidor: la capa MCP. Expone el dominio como tools.
// No sabe por que transporte llegan los mensajes (HTTP o stdio).
//
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use crate::domain;
use crate::params::{SaludoParams, SumaParams};

#[derive(Clone)]
pub struct Server {
    tool_router: ToolRouter<Self>,
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}

//
// cada tool solo traduce: params -> dominio -> respuesta
//
#[tool_router]
impl Server {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Saluda a una persona por su nombre")]
    async fn saludo(
        &self,
        Parameters(SaludoParams { nombre }): Parameters<SaludoParams>,
    ) -> String {
        domain::saludar(&nombre)
    }

    #[tool(description = "Suma dos numeros enteros")]
    async fn suma(&self, Parameters(SumaParams { a, b }): Parameters<SumaParams>) -> String {
        domain::sumar(a, b).to_string()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Servidor MCP de prueba: saluda y suma numeros")
    }
}
