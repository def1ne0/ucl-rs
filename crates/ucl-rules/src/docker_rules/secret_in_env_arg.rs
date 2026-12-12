use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file};
use ucl_syntax::docker::{token_span, DockerSyntax, InstrKind};
use crate::util::{is_secret_key_name, is_secret_shaped};

pub struct SecretInEnvArg;

impl SecretInEnvArg {
    const ID: &'static str = "DOCK010";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "secrets in ENV/ARG end up in the image";
    const SEVERITY: Severity = Severity::Error;
}

impl Rule for SecretInEnvArg {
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

    fn check(&self, input: &LintInput) -> Vec<Diag> {
        let Some(file) = file(input) else { return vec![] };
        let mut diags = Vec::new();

        for kind in [InstrKind::Env, InstrKind::Arg] {
            for instr in file.instructions_of(kind) {
                let Some(value) = instr.value() else { continue };

                let tokens: Vec<_> = value
                    .tokens()
                    .filter(|t| {
                        !matches!(
                        t.kind(),
                        DockerSyntax::T_WHITESPACE
                            | DockerSyntax::T_NEWLINE
                            | DockerSyntax::T_LINE_CONT
                            | DockerSyntax::T_COMMENT
                    )
                    })
                    .collect();

                let mut i = 0;
                while i < tokens.len() {
                    let (name_tok, val_tok, step) = match &tokens[i..] {
                        [name, eq, next, after, ..]
                        if name.kind() == DockerSyntax::T_WORD
                            && eq.text() == "="
                            && after.text() == "=" =>
                            {
                                i += 2;
                                continue;
                            }
                        [name, eq] if name.kind() == DockerSyntax::T_WORD && eq.text() == "=" => {
                            i += 2;
                            continue;
                        }
                        // K=V
                        [name, eq, val, ..]
                        if name.kind() == DockerSyntax::T_WORD
                            && eq.text() == "="
                            && val.kind() == DockerSyntax::T_WORD =>
                            {
                                (name, val, 3)
                            }
                        // K V
                        [name, val, ..]
                        if kind == InstrKind::Env
                            && name.kind() == DockerSyntax::T_WORD
                            && val.kind() == DockerSyntax::T_WORD =>
                            {
                                (name, val, 2)
                            }
                        _ => {
                            i += 1;
                            continue;
                        }
                    };

                    i += step;

                    let name = name_tok.text();
                    let val = val_tok.text().trim_matches(&['"', '\''][..]);

                    if !val.is_empty() && (is_secret_key_name(name) || is_secret_shaped(val)) {
                        let instr_name = kind.name();
                        let mut d = Diag::new(
                            Self::ID,
                            Self::SEVERITY,
                            format!("secret in {instr_name}: `{name}`"),
                        );
                        d.span = Some(token_span(val_tok));
                        d.label = Some("secret in image".into());
                        d.help = Some(if kind == InstrKind::Env {
                            "ENV values persist in image layers and `docker history`; \
                         inject secrets at runtime (secret files, orchestrator secrets)"
                                .into()
                        } else {
                            "ARG defaults are visible in `docker history`; pass secrets \
                         with BuildKit `--mount=type=secret` instead"
                                .into()
                        });
                        diags.push(d);
                    }
                }
            }
        }
        diags
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;

    #[test]
    fn dock010_secret_env_arg() {
        // ENV KEY=VALUE form
        assert!(ids("ENV API_TOKEN=abc123\n").contains(&"DOCK010"));
        // ENV KEY VALUE form
        assert!(ids("ENV API_TOKEN abc123\n").contains(&"DOCK010"));
        // ARG with a default
        assert!(ids("ARG PASSWORD=hunter2\n").contains(&"DOCK010"));
        // ARG without a default is fine (value supplied at build time)
        assert!(!ids("ARG PASSWORD\n").contains(&"DOCK010"));
        // secret-shaped value regardless of name
        assert!(ids("ENV MY_KEY=AKIAIOSFODNN7EXAMPLE\n").contains(&"DOCK010"));
        assert!(!ids("ENV PATH=/usr/bin\n").contains(&"DOCK010"));
    }
}