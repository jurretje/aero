use std::collections::HashMap;

use crate::{
    extensions::rule::{Rule, RuleId, RuleRegistry},
    parsing::parser::ExtensionScope,
};

pub mod bootstrap;
pub mod builder;
pub mod expression;
pub mod rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConstructId {
    extension: ExtensionId,
    rule: RuleId,
}

impl ConstructId {
    pub fn new(extension: ExtensionId, rule: RuleId) -> Self {
        Self { extension, rule }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionId(pub usize);

#[derive(Debug)]
pub struct SyntaxExtension {
    registry: RuleRegistry,
    dependencies: ExtensionScope,
}

impl SyntaxExtension {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_registry(&self) -> &RuleRegistry {
        &self.registry
    }

    pub fn iter(&self) -> impl Iterator<Item = (RuleId, &Rule)> {
        self.get_registry().iter().map(|(&id, r)| (id, r))
    }
}

impl Default for SyntaxExtension {
    fn default() -> Self {
        Self {
            registry: Default::default(),
            dependencies: Default::default(),
        }
    }
}

#[derive(Debug, Default)]
pub struct ExtensionRegistry {
    extensions: HashMap<ExtensionId, SyntaxExtension>,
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

    pub fn iter(&self) -> impl Iterator<Item = (ExtensionId, &SyntaxExtension)> {
        self.extensions.iter().map(|(id, ext)| (*id, ext))
    }
}
