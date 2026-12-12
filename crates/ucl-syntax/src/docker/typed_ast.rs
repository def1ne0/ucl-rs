use rowan::{
    Language, SyntaxNode,
    ast::AstNode
};
use crate::docker::parser::{parse_dockerfile, DockerParse};
use crate::docker::syntax_kinds::{DockerLang, DockerSyntax, DockerSyntaxNode, DockerSyntaxToken};

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub enum InstrKind {
    From,
    Run,
    Cmd,
    Label,
    Maintainer,
    Expose,
    Env,
    Add,
    Copy,
    Entrypoint,
    Volume,
    User,
    Workdir,
    Arg,
    Onbuild,
    Stopsignal,
    Healthcheck,
    Shell,
}

impl InstrKind {
    pub fn name(self) -> &'static str {
        match self {
            InstrKind::From => "FROM",
            InstrKind::Run => "RUN",
            InstrKind::Cmd => "CMD",
            InstrKind::Label => "LABEL",
            InstrKind::Maintainer => "MAINTAINER",
            InstrKind::Expose => "EXPOSE",
            InstrKind::Env => "ENV",
            InstrKind::Add => "ADD",
            InstrKind::Copy => "COPY",
            InstrKind::Entrypoint => "ENTRYPOINT",
            InstrKind::Volume => "VOLUME",
            InstrKind::User => "USER",
            InstrKind::Workdir => "WORKDIR",
            InstrKind::Arg => "ARG",
            InstrKind::Onbuild => "ONBUILD",
            InstrKind::Stopsignal => "STOPSIGNAL",
            InstrKind::Healthcheck => "HEALTHCHECK",
            InstrKind::Shell => "SHELL",
        }
    }

    fn from_syntax(kind: DockerSyntax) -> Option<InstrKind> {
        Some(match kind {
            DockerSyntax::N_INSTR_FROM => InstrKind::From,
            DockerSyntax::N_INSTR_RUN => InstrKind::Run,
            DockerSyntax::N_INSTR_CMD => InstrKind::Cmd,
            DockerSyntax::N_INSTR_LABEL => InstrKind::Label,
            DockerSyntax::N_INSTR_MAINTAINER => InstrKind::Maintainer,
            DockerSyntax::N_INSTR_EXPOSE => InstrKind::Expose,
            DockerSyntax::N_INSTR_ENV => InstrKind::Env,
            DockerSyntax::N_INSTR_ADD => InstrKind::Add,
            DockerSyntax::N_INSTR_COPY => InstrKind::Copy,
            DockerSyntax::N_INSTR_ENTRYPOINT => InstrKind::Entrypoint,
            DockerSyntax::N_INSTR_VOLUME => InstrKind::Volume,
            DockerSyntax::N_INSTR_USER => InstrKind::User,
            DockerSyntax::N_INSTR_WORKDIR => InstrKind::Workdir,
            DockerSyntax::N_INSTR_ARG => InstrKind::Arg,
            DockerSyntax::N_INSTR_ONBUILD => InstrKind::Onbuild,
            DockerSyntax::N_INSTR_STOPSIGNAL => InstrKind::Stopsignal,
            DockerSyntax::N_INSTR_HEALTHCHECK => InstrKind::Healthcheck,
            DockerSyntax::N_INSTR_SHELL => InstrKind::Shell,
            _ => return None,
        })
    }
}

pub struct DockerFile {
    syntax: DockerSyntaxNode,
}

impl AstNode for DockerFile {
    type Language = DockerLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        kind == DockerSyntax::N_DOCKER_FILE
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            return Some(DockerFile { syntax: node });
        }

        None
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl DockerFile {
    pub fn parse(src: &str) -> DockerParse {
        parse_dockerfile(src)
    }

    pub fn instructions(&self) -> impl Iterator<Item = Instr> {
        self.syntax.children().filter_map(Instr::cast)
    }

    pub fn instructions_of(&self, kind: InstrKind) -> impl Iterator<Item = Instr> {
        self.instructions().filter(move |i| i.kind() == Some(kind))
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Instr {
    syntax: DockerSyntaxNode,
}

impl AstNode for Instr {
    type Language = DockerLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        InstrKind::from_syntax(kind).is_some()
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            return Some(Instr { syntax: node });
        }

        None
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl Instr {
    pub fn kind(&self) -> Option<InstrKind> {
        InstrKind::from_syntax(self.syntax.kind())
    }

    pub fn keyword_token(&self) -> Option<DockerSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
            .find(|t| t.kind() == DockerSyntax::T_WORD)
    }

    pub fn value(&self) -> Option<InstrValue> {
        self.syntax
            .children()
            .find_map(InstrValue::cast)
    }

    pub fn span(&self) -> (usize, usize) {
        let r = self.syntax.text_range();
        let end = self.value()
            .map(|v| v.syntax.text_range().end())
            .unwrap_or_else(|| r.end());
        (usize::from(r.start()), usize::from(end))
    }
}

pub struct InstrValue {
    syntax: DockerSyntaxNode,
}

impl AstNode for InstrValue {
    type Language = DockerLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        kind == DockerSyntax::N_VALUE
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            return Some(InstrValue { syntax: node });
        }

        None
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl InstrValue {
    pub fn text(&self) -> String {
        self.syntax.text().to_string()
    }

    pub fn tokens(&self) -> impl Iterator<Item = DockerSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
    }

    pub fn word_tokens(&self) -> impl Iterator<Item = DockerSyntaxToken> {
        self.tokens()
            .filter(|t| t.kind() == DockerSyntax::T_WORD)
    }

    pub fn flat_text(&self) -> String {
        // we cannot use `(impl Iterator<Item = &str>)::join(' ')`
        // so write some boilerplate
        self.word_tokens()
            .fold(String::new(), |mut acc, t| {
                if !acc.is_empty() {
                    acc.push(' ')
                }

                acc.push_str(t.text());
                acc
            })
    }

    pub fn first_word(&self) -> Option<DockerSyntaxToken> {
        self.word_tokens().next()
    }

    pub fn is_exec_form(&self) -> bool {
        self.first_word().map(|w| w.text().starts_with('[')).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instr_kinds() {
        let src = "FROM x\nRUN y\nCOPY a b\nADD c d\nENV K=V\nARG A=1\nMAINTAINER m\nWORKDIR /app\nHEALTHCHECK CMD x\n";
        let p = parse_dockerfile(src);
        let file = DockerFile::cast(p.root).unwrap();
        let kinds =
            file.instructions().map(|i| i.kind().unwrap().name()).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec!["FROM", "RUN", "COPY", "ADD", "ENV", "ARG", "MAINTAINER", "WORKDIR", "HEALTHCHECK"]
        );
    }

    #[test]
    fn run_words_span_continuations() {
        let p = parse_dockerfile("RUN apt-get update \\\n && apt-get install -y curl\n");
        let file = DockerFile::cast(p.root).unwrap();
        let run = file.instructions().next().unwrap();
        assert_eq!(run.kind(), Some(InstrKind::Run));
        let value = run.value().unwrap();
        let words = value.word_tokens()
            .map(|t| t.text().to_string())
            .collect::<Vec<_>>();

        assert_eq!(
            words,
            vec!["apt-get", "update", "&&", "apt-get", "install", "-y", "curl"]
        );
        assert!(value.flat_text().contains("apt-get update && apt-get install -y curl"));
        assert_eq!(run.span(), (0, 48));
    }

    #[test]
    fn exec_form_detection() {
        let p = parse_dockerfile("CMD [\"sh\", \"-c\"]\nRUN apt-get update\n");
        let file = DockerFile::cast(p.root).unwrap();
        let mut instrs = file.instructions();
        assert!(instrs.next().unwrap().value().unwrap().is_exec_form());
        assert!(!instrs.next().unwrap().value().unwrap().is_exec_form());
    }

    #[test]
    fn kind_roundtrip() {
        for &k in DockerSyntax::ALL {
            assert_eq!(DockerSyntax::from_u16(k as u16), k);
        }
    }
}



