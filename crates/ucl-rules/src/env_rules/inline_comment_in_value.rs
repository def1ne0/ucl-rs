use ucl_syntax::env::{token_span, EnvSyntax};
use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::core::{Edit, Fix};
use crate::env_rules::file::file;

pub struct InlineCommentInValue;

impl InlineCommentInValue {
    const ID: &'static str = "ENV004";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "inline comment in value";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for InlineCommentInValue {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn lang(&self) -> Lang {
        Self::LANG
    }

    fn desc(&self) -> &'static str {
        Self::DESC
    }

    fn severity(&self) -> Severity {
        Self::SEVERITY
    }

    fn check(&self, input: &LintInput, diags: &mut impl Extend<Diag>) {
        let Some(file) = file(input) else { return; };
        
        let new_diags = file.entries()
            .filter_map(|e| {
                let comment = e.inline_comment()?;
                let cmt_span = token_span(&comment);
                let commented_text = comment.text().to_string();

                let edit = match e.value().and_then(|v| v.last_token()) {
                    Some(ws) if ws.kind() == EnvSyntax::T_WHITESPACE => {
                        let ws_span = token_span(&ws);
                        Edit::replace((ws_span.0, cmt_span.1), format!("\n{commented_text}"))
                    }
                    _ => Edit::replace(cmt_span, format!("\n{commented_text}")),
                };

                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    "inline comment in value",
                );
                d.span = Some(cmt_span);
                d.label = Some("inline comment".into());
                d.help = Some(
                    "`#` handling differs across dotenv implementations: some keep it as \
                     part of the value, some drop it; keep comments on their own line"
                        .into(),
                );
                d.fix = Some(Fix::new("move comment to its own line", [edit].into_iter()));
                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids, fixed};
    #[test]
    fn env004_inline_comment_fix() {
        assert!(ids("KEY=value # note\n").contains(&"ENV004"));
        assert_eq!(fixed("KEY=value # note\n"), "KEY=value\n# note\n");
        assert!(!ids("KEY=value\n# note\n").contains(&"ENV004"));
    }
}