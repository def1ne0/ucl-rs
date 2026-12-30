use tower_lsp::{LspService, Server};
use crate::lsp::Backend;

mod lsp;
mod convert;
mod lsp_diag_sink;

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(|client| Backend { client });
    Server::new(stdin, stdout, socket).serve(service).await;
}
