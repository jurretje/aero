use std::collections::HashMap;

use source::origin::Origin;

use crate::{
    attributes::Annotation,
    extensions::expression::{Expr, ExprId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleId(pub usize);

#[derive(Debug, Clone)]
pub struct Rule {
    pub expression: ExprId,
    pub annotation: Option<Annotation>,
}

pub type RuleName = Origin<&'static str>;

#[derive(Debug, Default, Clone)]
pub struct RuleRegistry {
    rules: HashMap<RuleId, Rule>,
    names: HashMap<RuleName, RuleId>,
    expressions: Vec<Expr>,
    next_id: usize,
}

impl RuleRegistry {
    pub fn iter(&self) -> impl Iterator<Item = (&RuleId, &Rule)> {
        self.rules.iter()
    }

    pub fn expression(&self, id: ExprId) -> &Expr {
        let ExprId(index) = id;
        &self.expressions[index]
    }

    pub fn rule_id(&self, name: &RuleName) -> Option<RuleId> {
        self.names.get(name).copied()
    }

    pub fn declare_rule(&mut self, name: RuleName) -> Result<RuleId, RuleName> {
        if self.names.contains_key(&name) {
            return Err(name);
        }

        let id = self.allocate_rule_id();
        self.names.insert(name, id);
        Ok(id)
    }

    pub fn allocate_rule_id(&mut self) -> RuleId {
        let id = RuleId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn is_declared(&self, id: RuleId) -> bool {
        self.names.values().any(|&value| value == id)
    }

    pub fn is_defined(&self, id: RuleId) -> bool {
        self.rules.contains_key(&id)
    }

    pub fn define_rule(&mut self, id: RuleId, rule: Rule) -> Result<(), RuleId> {
        if !self.is_declared(id) || self.is_defined(id) {
            return Err(id);
        }

        self.rules.insert(id, rule);
        Ok(())
    }

    pub fn add_expression(&mut self, expression: Expr) -> ExprId {
        let id = ExprId(self.expressions.len());
        self.expressions.push(expression);
        id
    }
}
