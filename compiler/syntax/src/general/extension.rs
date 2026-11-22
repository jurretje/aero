use std::collections::HashMap;

use crate::general::rules::{Rule, RuleId, RuleRegistry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalRuleId {
    pub extension: ExtensionId,
    pub rule: RuleId,
}

pub struct SyntaxExtension {
    pub rule_registry: RuleRegistry,
}

impl SyntaxExtension {
    pub fn iter(&self) -> impl IntoIterator<Item = (RuleId, &Rule)> {
        self.rule_registry
            .rules
            .iter()
            .map(|(id, rule)| (*id, rule))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionId(pub usize);

pub struct ExtensionRegistry {
    extensions: HashMap<ExtensionId, SyntaxExtension>,
    next_id: usize,
}

impl ExtensionRegistry {
    pub fn register(&mut self, extension: SyntaxExtension) -> ExtensionId {
        let id = ExtensionId(self.next_id);
        self.next_id += 1;
        self.extensions.insert(id, extension);
        id
    }

    pub fn get(&self, id: &ExtensionId) -> Option<&SyntaxExtension> {
        self.extensions.get(id)
    }

    pub fn iter(&self) -> impl IntoIterator<Item = (ExtensionId, &SyntaxExtension)> {
        self.extensions.iter().map(|(id, ext)| (*id, ext))
    }
}
