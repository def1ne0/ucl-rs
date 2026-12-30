use tower_lsp::{LanguageServer, lsp_types::*, Client, async_trait};
use ucl_syntax::env::EnvFile;
use rowan::ast::AstNode;
use ucl_rules::core::Diag;
use ucl_rules::rule::{Rule, LintInput, Tree};
use crate::lsp_diag_sink::LspDiagSink;

pub struct Backend {
    pub client: Client
}

#[async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _params: InitializeParams) -> tower_lsp::jsonrpc::Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _params: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "UCL initialized")
            .await;
    }

    async fn shutdown(&self) -> tower_lsp::jsonrpc::Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.validate_document(params.text_document.uri, &params.text_document.text)
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.into_iter().next() {
            self.validate_document(params.text_document.uri, &change.text)
                .await;
        }
    }
}

impl Backend {
    async fn validate_document(&self, uri: Url, text: &str) {
        let diags = if text.is_empty() {
            Vec::new()
        } else {
            let env_rules = ucl_rules::core::env_rules();
            let parsed = ucl_syntax::env::parse_env(text);
            let file = EnvFile::cast(parsed.root).unwrap();
            let input = LintInput { src: text, tree: Tree::Env(&file) };

            let mut out = Vec::with_capacity(parsed.errors.len());
            let mut sink = LspDiagSink { out: &mut out, text };

            sink.extend(parsed.errors.iter().map(Diag::parse_err));

            for rule in env_rules {
                rule.check(&input, &mut sink);
            }

            out
        };

        self.client.publish_diagnostics(
            uri,
            diags,
            None
        ).await;
    }
}