use std::fmt::Debug;
use std::sync::Arc;

pub type CompileJob = Box<dyn FnOnce() -> Result<(), String> + Send>;

pub trait Compiler: Debug + Send + Sync {
    fn compile(&self, job: CompileJob);
}

pub type SharedCompiler = Arc<dyn Compiler>;

#[cfg(test)]
#[derive(Debug)]
pub struct Inline;

#[cfg(test)]
impl Compiler for Inline {
    fn compile(&self, job: CompileJob) {
        let _ = job();
    }
}
