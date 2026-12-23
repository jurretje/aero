use std::collections::HashMap;

use source::Region;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleName {
    Bootstrap(&'static str),
    Derived(Region),
}

#[derive(Debug, Default, Clone)]
pub struct RuleRegistry {
    pub rules: HashMap<RuleId, Rule>,
    pub names: HashMap<RuleName, RuleId>,
    pub expressions: Vec<Expr>,
    pub next_id: usize,
}

impl RuleRegistry {
    pub fn get_rule(&self, id: RuleId) -> Option<&Rule> {
        self.rules.get(&id)
    }

    pub fn get_expression(&self, id: ExprId) -> &Expr {
        let ExprId(index) = id;
        &self.expressions[index]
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
