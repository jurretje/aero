use std::collections::HashMap;

use crate::grammar::{
    graph::GrammarGraph,
    rule::{Rule, RuleId, RuleName, RuleRegistry},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalRuleId {
    extension: ExtensionId,
    rule: RuleId,
}

impl GlobalRuleId {
    pub fn new(extension: ExtensionId, rule: RuleId) -> Self {
        Self { extension, rule }
    }
}

pub trait RuleResolver {
    fn resolve(&self, name: RuleName) -> Option<GlobalRuleId>;
}

#[derive(Debug)]
pub struct SyntaxExtension(RuleRegistry);

impl SyntaxExtension {
    pub fn iter(&self) -> impl IntoIterator<Item = (RuleId, &Rule)> {
        let Self(reg) = self;
        reg.rules.iter().map(|(id, rule)| (*id, rule))
    }

    pub fn get_registry(&self) -> &RuleRegistry {
        let Self(reg) = self;
        reg
    }
}

#[derive(Debug, Default)]
pub struct ExtensionRegistry {
    extensions: HashMap<ExtensionId, SyntaxExtension>,
    compiled: HashMap<ExtensionId, GrammarGraph>,
    next_id: usize,
}

impl ExtensionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, extension: SyntaxExtension) -> ExtensionId {
        let id = ExtensionId(self.next_id);
        self.next_id += 1;
        self.extensions.insert(id, extension);
        id
    }

    pub fn get(&self, id: ExtensionId) -> Option<&SyntaxExtension> {
        self.extensions.get(&id)
    }

    pub fn iter(&self) -> impl IntoIterator<Item = (ExtensionId, &SyntaxExtension)> {
        self.extensions.iter().map(|(id, ext)| (*id, ext))
    }
}
