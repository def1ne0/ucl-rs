use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity, NumberOrString, Position, Range};
use ucl_rules::core::{Diag, Severity};

pub fn to_lsp_diagnostic(diag: &Diag, src: &str) -> Diagnostic {
    let range = diag
        .span
        .map(|(start, end)| {
            Range {
                start: offset_to_position(src, start),
                end: offset_to_position(src, end),
            }
        })
        .unwrap_or_default();

    let severity = Some(match diag.severity {
        Severity::Error => DiagnosticSeverity::ERROR,
        Severity::Warning => DiagnosticSeverity::WARNING,
        Severity::Advice => DiagnosticSeverity::HINT,
    });

    let mut message = diag.msg.clone();

    if let Some(help) = &diag.help {
        message.push_str("\nhelp: ");
        message.push_str(help)
    }

    Diagnostic {
        range,
        severity,
        code: Some(NumberOrString::String(diag.rule.to_string())),
        source: Some("ucl".to_string()),
        message,
        ..Default::default()
    }
}

fn offset_to_position(src: &str, offset: usize) -> Position {
    let offset = offset.min(src.len());
    let before = &src[..offset];
    let line = before.bytes().filter(|&b| b == b'\n').count() as u32;
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let character = src[line_start..offset].encode_utf16().count() as u32;

    Position { line, character }
}