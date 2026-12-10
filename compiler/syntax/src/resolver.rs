use source::module::path::ModulePath;

use crate::{attributes::Annotation, extensions::GlobalRuleId, tree::SyntaxTree};

pub trait AnnotationResolver {
    fn annotation(&self, rule: GlobalRuleId) -> Option<Annotation>;
}

pub struct ModuleResolver {}

impl ModuleResolver {
    pub fn resolve(&self, tree: &SyntaxTree) -> ModulePath {
        todo!()
    }
}
