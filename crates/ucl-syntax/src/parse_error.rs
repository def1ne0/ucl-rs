#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub msg: String,
    pub span: (usize, usize),
}

impl ParseError {
    #[inline]
    pub fn new(msg: impl Into<String>, span: (usize, usize)) -> Self {
        ParseError {
            msg: msg.into(),
            span
        }
    }
}