use source::Region;

use crate::extensions::rule::{RuleId, RuleName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Literal {
    Bootstrap(char),
    Extension(Region),
} // assert the origin's region has length 1

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleRef {
    Local(RuleId),
    External(RuleName),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Symbol {
    Literal(Literal),
    Construct(RuleRef),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Symbol(Symbol),
    Seq(Vec<ExprId>),
    Alt(Vec<ExprId>),
    Opt(ExprId),
    Star(ExprId),
    Plus(ExprId),
}
