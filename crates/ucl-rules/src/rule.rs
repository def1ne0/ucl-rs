use ucl_syntax::{docker::DockerFile, env::EnvFile};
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
    // TODO: get rid of `dyn Rule` and use static polymorphism
    // const ID: &'static str;
    // const LANG: Lang;
    // const DESC: &'static str;
    // const SEVERITY: Severity;

    fn id(&self) -> &'static str;
    fn lang(&self) -> Lang;
    fn desc(&self) -> &'static str;
    fn severity(&self) -> Severity;
    fn check(&self, input: &LintInput) -> Vec<Diag>;
}





