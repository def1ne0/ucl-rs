use rowan::{
    Language, SyntaxNode,
    ast::AstNode
};
use crate::env::{
    syntax_kinds::{EnvLang, EnvSyntax, EnvSyntaxNode, EnvSyntaxToken},
    parser::{EnvParse, parse_env}
};


pub struct EnvFile {
    syntax: EnvSyntaxNode,
}

impl AstNode for EnvFile {
    type Language = EnvLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        kind == EnvSyntax::N_ENV_FILE
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            Some(EnvFile { syntax: node })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl EnvFile {
    pub fn parse(src: &str) -> EnvParse {
        parse_env(src)
    }

    pub fn entries(&self) -> impl Iterator<Item = EnvEntry> {
        self.syntax.children().filter_map(EnvEntry::cast)
    }

    pub fn comment_lines(&self) -> impl Iterator<Item = EnvSyntaxNode> {
        self.syntax.children().filter(|t| t.kind() == EnvSyntax::N_COMMENT_LINE)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvEntry {
    syntax: EnvSyntaxNode,
}

impl AstNode for EnvEntry {
    type Language = EnvLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        kind == EnvSyntax::N_ENTRY
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            Some(EnvEntry { syntax: node })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl EnvEntry {
    pub fn key_token(&self) -> Option<EnvSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
            .find(|t| t.kind() == EnvSyntax::T_WORD)
    }

    pub fn eq_token(&self) -> Option<EnvSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
            .find(|t| t.kind() == EnvSyntax::T_EQ)
    }

    pub fn ws_before_eq(&self) -> Option<EnvSyntaxToken> {
        let mut seen_key = false;

        for el in self.syntax.children_with_tokens() {
            if let Some(tok) = el.into_token() {
                match tok.kind() {
                    EnvSyntax::T_WORD => {
                        if !seen_key {
                            seen_key = true;
                        }
                    }
                    EnvSyntax::T_EQ => return None,
                    EnvSyntax::T_WHITESPACE => {
                        if seen_key {
                            return Some(tok);
                        }
                    },
                    _ => {}
                }
            }
        }

        None
    }

    pub fn value(&self) -> Option<EnvValue> {
        self.syntax.children().find_map(EnvValue::cast)
    }

    pub fn inline_comment(&self) -> Option<EnvSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
            .find(|t| t.kind() == EnvSyntax::T_COMMENT)
    }
}

pub struct EnvValue {
    syntax: EnvSyntaxNode,
}

impl AstNode for EnvValue {
    type Language = EnvLang;

    fn can_cast(kind: <Self::Language as Language>::Kind) -> bool
    where
        Self: Sized,
    {
        kind == EnvSyntax::N_VALUE
    }

    fn cast(node: SyntaxNode<Self::Language>) -> Option<Self>
    where
        Self: Sized,
    {
        if Self::can_cast(node.kind()) {
            Some(EnvValue { syntax: node })
        } else {
            None
        }
    }

    fn syntax(&self) -> &SyntaxNode<Self::Language> {
        &self.syntax
    }
}

impl EnvValue {
    pub fn text(&self) -> String {
        self.syntax.text().to_string()
    }

    pub fn tokens(&self) -> impl Iterator<Item = EnvSyntaxToken> {
        self.syntax
            .children_with_tokens()
            .filter_map(|el| el.into_token())
    }

    pub fn is_ws_only(&self) -> bool {
        self.tokens().all(|t| t.kind() == EnvSyntax::T_WHITESPACE)
    }

    pub fn last_token(&self) -> Option<EnvSyntaxToken> {
        self.syntax.last_token()
    }

    pub fn trimmed_span(&self) -> Option<(usize, usize)> {
        let text = self.text();

        if text.trim().is_empty() {
            return None;
        }

        let full = self.syntax.text_range();
        let lead = text.len() - text.trim_start().len();
        let trail = text.len() - text.trim_end().len();
        let start = usize::from(full.start()) + lead;
        let end = usize::from(full.end()) - trail;

        (start < end).then_some((start, end))
    }
}

#[cfg(test)]
mod tests {
    use crate::env::syntax_kinds::token_span;
    use super::*;

    #[test]
    fn ast_entries_and_errors() {
        let p = parse_env("A=1\nBAD line\nB = 2\n");
        let file = EnvFile::cast(p.root).unwrap();

        let entries: Vec<(String, String)> = file
            .entries()
            .map(|e| (e.key_token().unwrap().text().to_string(), e.value().unwrap().text()))
            .collect();

        assert_eq!(
            entries,
            vec![
                ("A".to_string(), "1".to_string()),
                ("B".to_string(), " 2".to_string()),
            ]
        );
        assert_eq!(p.errors.len(), 1);
        assert_eq!(p.errors[0].span, (4, 12));
    }

    #[test]
    fn value_helpers() {
        let p = parse_env("A=   \nB=\nC= x \n");
        let file = EnvFile::cast(p.root).unwrap();
        let values: Vec<EnvValue> = file.entries()
            .map(|e| e.value().unwrap())
            .collect();
        assert!(values[0].is_ws_only());
        assert_eq!(values[1].text(), "");
        assert_eq!(values[2].trimmed_span().unwrap(), (12, 13));
    }

    #[test]
    fn inline_comment_attached_to_entry() {
        let p = parse_env("KEY=value # note\n");
        let file = EnvFile::cast(p.root).unwrap();
        let entry = file.entries().next().unwrap();
        let comment = entry.inline_comment().unwrap();
        assert_eq!(comment.text(), "# note");
        assert_eq!(token_span(&comment), (10, 16));
    }

    #[test]
    fn kind_round_trip() {
        for &k in EnvSyntax::ALL {
            assert_eq!(EnvSyntax::from_u16(k as u16), k);
        }
    }
}