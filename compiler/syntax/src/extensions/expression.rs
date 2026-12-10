use source::origin::{Origin, Trace};

use crate::extensions::rule::RuleId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(pub usize);

pub type Literal = Origin<char>;
pub type RuleName = Origin<&'static str>;

#[derive(Debug, Clone)]
pub enum RuleRef {
    Local(RuleId),
    External(RuleName),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Symbol(Trace<Literal, RuleRef>),
    Seq(Vec<ExprId>),
    Alt(Vec<ExprId>),
    Opt(ExprId),
    Star(ExprId),
    Plus(ExprId),
}
