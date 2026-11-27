use source::span::Span;

use crate::general::{extension::GlobalRuleId, tree::SyntaxNode};

pub struct ModuleRuleDefinitions {
    identifier: GlobalRuleId,
    separator: GlobalRuleId,
}

pub struct ModulePath {
    segments: Vec<Span>,
}

pub struct ModuleResolver {}

impl ModuleResolver {
    pub fn resolve(node: &SyntaxNode) -> Result<ModulePath, ()> {
        
        
        todo!()
    }
}
