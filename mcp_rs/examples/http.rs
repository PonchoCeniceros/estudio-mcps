//
// transporte Streamable HTTP: el servidor MCP como una ruta de axum
//
use mcp_rs::Server;
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::local::LocalSessionManager,
};

//
// funcion principal
//
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // el SDK crea un `Servidor` nuevo por cada sesion de cliente
    let mcp = StreamableHttpService::new(
        || Ok(Server::new()),
        LocalSessionManager::default().into(),
        Default::default(),
    );

    // el MCP es una ruta mas dentro de axum
    let api = axum::Router::new().nest_service("/mcp", mcp);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000").await?;
    println!("MCP escuchando en http://127.0.0.1:8000/mcp");
    axum::serve(listener, api).await?;
    Ok(())
}
