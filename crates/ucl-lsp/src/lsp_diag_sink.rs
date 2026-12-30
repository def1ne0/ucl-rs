use ucl_rules::core::Diag;
use crate::convert::to_lsp_diagnostic;

pub struct LspDiagSink<'a> {
    pub out: &'a mut Vec<tower_lsp::lsp_types::Diagnostic>,
    pub text: &'a str,
}

impl Extend<Diag> for LspDiagSink<'_> {
    #[inline]
    fn extend<I: IntoIterator<Item = Diag>>(&mut self, iter: I) {
        self.out.extend(
            iter
                .into_iter()
                .map(|d| to_lsp_diagnostic(d, self.text))
        )
    }
}