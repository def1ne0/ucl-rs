use ucl_syntax::docker::{DockerFile, DockerSyntaxToken, Instr, InstrKind, InstrValue};
use crate::rule::{LintInput, Tree};

pub fn file<'a>(input: &'a LintInput) -> Option<&'a DockerFile> {
    match input.tree {
        Tree::Docker(dockerfile) => Some(dockerfile),
        _ => None
    }
}

pub fn run_like(file: &DockerFile) -> Vec<Instr> {
    file.instructions()
        .filter(|instr| {
            instr.kind() == Some(InstrKind::Run) ||
                (
                    instr.kind() == Some(InstrKind::Onbuild) &&
                    instr.value()
                        .map(|v| v.flat_text().to_uppercase().starts_with("RUN "))
                        .unwrap_or(false)
                )
        })
        .collect()
}

pub fn arg_words(value: &InstrValue) -> Vec<DockerSyntaxToken> {
    value.word_tokens().filter(|t| !t.text().starts_with("--")).collect()
}

#[cfg(test)]
mod tests {
    use ucl_syntax::docker::parse_dockerfile;
    use super::*;
    use rowan::ast::{AstNode};

    #[test]
    fn run_like_test() {
        let src = "RUN smth";
        let file = DockerFile::cast(parse_dockerfile(src).root).unwrap();
        let instructions = run_like(&file);

        assert_eq!(
            instructions.iter().map(|instr| instr.kind().unwrap()).collect::<Vec<_>>(),
            [
                InstrKind::Run
            ]
        )
    }
}