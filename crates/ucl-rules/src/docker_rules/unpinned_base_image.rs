use ucl_syntax::docker::{token_span, DockerSyntax, InstrKind};
use crate::core::{Diag, Lang, Severity};
use crate::docker_rules::file::{file};
use crate::rule::{LintInput, Rule};

pub struct UnpinnedBaseImage;

impl UnpinnedBaseImage {
    const ID: &'static str = "DOCK001";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "base image is not pinned to a version";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for UnpinnedBaseImage {
    fn id(&self) -> &'static str { Self::ID }
    fn lang(&self) -> Lang { Self::LANG }
    fn desc(&self) -> &'static str { Self::DESC }
    fn severity(&self) -> Severity { Self::SEVERITY }

    fn check(&self, input: &LintInput, diags: &mut impl Extend<Diag>) {
        let Some(file) = file(input) else { return; };

        let new_diags = file.instructions_of(InstrKind::From)
            .filter_map(|instr| {
                let value = instr.value()?;

                let tokens = value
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
                    .collect::<Vec<_>>();

                // skip flags
                let mut rest = tokens.as_slice();

                loop {
                    rest = match rest {
                        [flag, eq, _val, tail @ ..]
                        if flag.text().starts_with("--") && eq.text() == "=" =>
                            {
                                tail
                            }
                        [flag, _val, tail @ ..] if flag.text().starts_with("--") => tail,
                        _ => break,
                    };
                }

                let image = rest.first().filter(|t| t.kind() == DockerSyntax::T_WORD)?;
                let img = image.text();

                if img == "scratch" || img.contains('@') {
                    return None;
                }

                let after_slash = img.rsplit('/').next().unwrap_or("");
                let tag = after_slash.split_once(':').map(|(_, t)| t);

                let problem = match tag {
                    None => format!("base image `{img}` has no tag"),
                    Some("latest") => format!("base image `{img}` uses the `latest` tag"),
                    Some(_) => return None,
                };

                let mut d = Diag::new(Self::ID, Self::SEVERITY, problem);
                d.span = Some(token_span(image));
                d.label = Some("unpinned base image".into());
                d.help = Some(format!(
                    "pin an explicit tag or digest, e.g. `FROM {after_slash}:<version>` or \
                 `FROM {img}@sha256:<digest>`, so builds are reproducible"
                ));
                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;

    #[test]
    fn dock001_unpinned_from() {
        let got = ids("FROM node\n");
        assert!(got.contains(&"DOCK001") && got.contains(&"DOCK006") && got.contains(&"DOCK009"));
        assert!(ids("FROM node:latest\n").contains(&"DOCK001"));
        assert!(!ids("FROM node:22\n").contains(&"DOCK001"));
        assert!(!ids("FROM node@sha256:abc123\n").contains(&"DOCK001"));
        assert!(!ids("FROM scratch\n").contains(&"DOCK001"));

        assert!(ids("FROM registry:5000/node\n").contains(&"DOCK001"));

        assert!(!ids("FROM registry:5000/node:22\n").contains(&"DOCK001"));

        assert!(!ids("FROM --platform=$BUILDPLATFORM node:22 AS builder\n").contains(&"DOCK001"));
    }
}