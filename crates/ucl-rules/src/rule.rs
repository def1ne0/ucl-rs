use ucl_syntax::{DockerFile, EnvFile};
use crate::core::{Diag, Lang, Severity};

pub enum Tree<'a> {
    Env(&'a EnvFile),
    Docker(&'a DockerFile),
}

pub struct LintInput<'a> {
    pub src: &'a str,
    pub tree: Tree<'a>,
}

pub trait Rule: Send + Sync {
    fn id(&self) -> &'static str;
    fn lang(&self) -> Lang;
    fn desc(&self) -> &'static str;
    fn severity(&self) -> Severity;
    fn check(&self, input: &LintInput) -> Vec<Diag>;
}





