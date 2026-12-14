//
// transporte stdio: el mismo servidor de la libreria, sin HTTP, sin axum, sin puerto.
// El cliente (Claude Code, por ejemplo) lanza este programa como proceso hijo
// y le habla por stdin/stdout.
//
// correr: cargo run --example stdio
//
use mcp_rs::Server;
use rmcp::{ServiceExt, transport::stdio};

//
// funcion principal
//
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // OJO: stdout es el canal del protocolo. Un println! lo corromperia;
    // para mensajes propios usa eprintln! (stderr).
    eprintln!("MCP stdio listo, esperando mensajes por stdin");

    // un solo cliente, una sola sesion: un solo Servidor (no hay fabrica)
    let service = Server::new().serve(stdio()).await?;

    // se queda atendiendo hasta que el cliente cierre stdin
    service.waiting().await?;
    Ok(())
}
