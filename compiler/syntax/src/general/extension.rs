use std::collections::HashMap;

use crate::general::{
    grammar::GrammarGraph,
    rules::{RuleId, RuleRegistry},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalRuleId {
    pub extension: ExtensionId,
    pub rule: RuleId,
}

pub struct SyntaxExtension {
    pub rules: RuleRegistry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionId(pub usize);

pub struct ExtensionRegistry {
    extensions: HashMap<ExtensionId, SyntaxExtension>,
}

impl ExtensionRegistry {
    pub fn register(&mut self, extension: SyntaxExtension) -> ExtensionId {
        let id = todo!();
        self.extensions.insert(id, extension);
        id
    }

    pub fn get(&self, id: &ExtensionId) -> Option<&SyntaxExtension> {
        todo!()
    }

    pub fn resolve_dependencies(&self) {
        todo!()
    }

    pub fn compile(&self) -> Result<GrammarGraph, ()> {
        todo!()
    }
}
