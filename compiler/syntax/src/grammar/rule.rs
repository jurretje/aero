use std::collections::HashMap;

use source::{map::Region, origin::Origin};

use crate::annotations::AnnotationId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(pub usize);

pub type Literal = Origin<char, Region>;

#[derive(Debug, Clone)]
pub enum Expr {
    Symbol(Origin<Literal, RuleRef>),
    Seq(Vec<ExprId>),
    Alt(Vec<ExprId>),
    Opt(ExprId),
    Star(ExprId),
    Plus(ExprId),
}

#[derive(Debug, Clone)]
pub enum RuleRef {
    Local(RuleId),
    External(RuleName),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleId(pub usize);

#[derive(Debug, Clone)]
pub struct Rule {
    pub expression: ExprId,
    pub annotations: Vec<AnnotationId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RuleName {
    Bootstrap(&'static str),
    Source(Region),
}

#[derive(Debug, Default, Clone)]
pub struct RuleRegistry {
    pub rules: HashMap<RuleId, Rule>,
    pub names: HashMap<RuleName, RuleId>,
    pub exprs: Vec<Expr>,
    next_id: usize,
}

impl RuleRegistry {
    pub fn get_expr(&self, id: ExprId) -> Option<&Expr> {
        let ExprId(index) = id;
        self.exprs.get(index)
    }

    pub fn declare_builtin(&mut self, name: &'static str) -> RuleId {
        self.declare_rule(RuleName::Bootstrap(name))
    }

    pub fn declare_rule(&mut self, name: RuleName) -> RuleId {
        let id = RuleId(self.next_id);
        self.next_id += 1;

        self.names.insert(name, id);
        id
    }

    pub fn define_builtin(
        &mut self,
        rule: RuleId,
        build: impl FnOnce(&RuleRegistry) -> Option<ExprBuilder>,
    ) -> Option<RuleId> {
        let expression = build(self)?;
        let id = self.compile(expression);
        self.define_rule(rule, id)
    }

    fn define_rule(&mut self, id: RuleId, expression: ExprId) -> Option<RuleId> {
        self.rules.insert(
            id,
            Rule {
                expression,
                annotations: Vec::new(),
            },
        );
        Some(id)
    }

    fn add_expr(&mut self, expr: Expr) -> ExprId {
        let id = ExprId(self.exprs.len());
        self.exprs.push(expr);
        id
    }
}

pub enum ExprBuilder {
    Symbol(Origin<Literal, RuleRef>),
    Seq(Vec<ExprBuilder>),
    Alt(Vec<ExprBuilder>),
    Opt(Box<ExprBuilder>),
    Star(Box<ExprBuilder>),
    Plus(Box<ExprBuilder>),
}

impl RuleRegistry {
    pub fn ref_rule(&self, rule: RuleId) -> ExprBuilder {
        ExprBuilder::Symbol(Origin::Derived(RuleRef::Local(rule)))
    }

    pub fn ref_builtin(&self, name: &'static str) -> Option<ExprBuilder> {
        Some(ExprBuilder::Symbol(Origin::Derived(RuleRef::Local(
            *self.names.get(&RuleName::Bootstrap(name))?,
        ))))
    }

    pub fn string(&self, s: &'static str) -> ExprBuilder {
        ExprBuilder::Seq(
            s.chars()
                .map(|c| ExprBuilder::Symbol(Origin::Fundamental(Literal::Fundamental(c))))
                .collect(),
        )
    }

    pub fn literal(&self, c: char) -> ExprBuilder {
        ExprBuilder::Symbol(Origin::Fundamental(Literal::Fundamental(c)))
    }

    pub fn alt(&self, expressions: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Alt(expressions.into_iter().collect())
    }

    pub fn seq(&self, expressions: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Seq(expressions.into_iter().collect())
    }

    pub fn opt(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Opt(Box::new(expression))
    }

    pub fn star(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Star(Box::new(expression))
    }

    pub fn plus(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Plus(Box::new(expression))
    }

    pub fn compile(&mut self, builder: ExprBuilder) -> ExprId {
        let expr = match builder {
            ExprBuilder::Seq(items) => {
                Expr::Seq(items.into_iter().map(|item| self.compile(item)).collect())
            }
            ExprBuilder::Alt(items) => {
                Expr::Alt(items.into_iter().map(|item| self.compile(item)).collect())
            }
            ExprBuilder::Opt(item) => Expr::Opt(self.compile(*item)),
            ExprBuilder::Star(item) => Expr::Star(self.compile(*item)),
            ExprBuilder::Plus(item) => Expr::Plus(self.compile(*item)),
            ExprBuilder::Symbol(symbol) => Expr::Symbol(symbol),
        };
        self.add_expr(expr)
    }
}
