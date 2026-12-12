use std::fmt;
use std::fmt::{Formatter};
use miette::{Diagnostic, LabeledSpan, Severity as MSeverity};
use ucl_rules::core::{Diag, Severity};

#[derive(Debug)]
pub(crate) struct DiagView {
    pub diag: Diag,
}

impl fmt::Display for DiagView {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.diag.msg)
    }
}

impl std::error::Error for DiagView {}

impl Diagnostic for DiagView {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(self.diag.rule))
    }

    fn severity(&self) -> Option<MSeverity> {
        Some(match self.diag.severity {
            Severity::Error => MSeverity::Error,
            Severity::Warning => MSeverity::Warning,
            Severity::Advice => MSeverity::Advice,
        })
    }

    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.diag.help.as_ref().map(|help| Box::new(help) as Box<dyn fmt::Display>)
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        self.diag.span.map(|(start, end)| {
            let len = end.saturating_sub(start);
            let label = self.diag.label.clone();
            Box::new(std::iter::once(LabeledSpan::new(label, start, len)))
                as Box<dyn Iterator<Item=LabeledSpan>>
        })
    }
}