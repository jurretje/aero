use source::module::path::ModulePath;

use crate::{attributes::Annotation, extensions::ConstructId, tree::SyntaxTree};

pub trait AnnotationResolver {
    fn annotation(&self, rule: ConstructId) -> Option<Annotation>;
}

pub struct ModuleResolver {}

impl ModuleResolver {
    pub fn resolve(&self, tree: &SyntaxTree) -> ModulePath {
        todo!()
    }
}
