use source::origin::{Ontology, Origin};

use crate::extensions::rule::{RuleId, RuleName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(pub usize);

pub type Literal = Origin<char>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleRef {
    Local(RuleId),
    External(RuleName),
}

pub type Symbol = Ontology<Literal, RuleRef>;

#[derive(Debug, Clone)]
pub enum Expr {
    Symbol(Symbol),
    Seq(Vec<ExprId>),
    Alt(Vec<ExprId>),
    Opt(ExprId),
    Star(ExprId),
    Plus(ExprId),
}
