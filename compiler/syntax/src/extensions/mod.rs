use crate::extensions::{
    registry::RuleRegistry,
    rule::{Rule, RuleId},
};

pub mod bootstrap;
pub mod builder;
pub mod expression;
pub mod registry;
pub mod rule;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionId(pub usize);

#[derive(Debug)]
pub struct SyntaxExtension(RuleRegistry);

impl SyntaxExtension {
    pub fn get_registry(&self) -> &RuleRegistry {
        let Self(reg) = self;
        reg
    }

    pub fn iter(&self) -> impl Iterator<Item = (RuleId, &Rule)> {
        self.get_registry().iter().map(|(&id, r)| (id, r))
    }
}
