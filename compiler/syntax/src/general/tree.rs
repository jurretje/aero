use source::span::Spanned;

use crate::general::{extension::GlobalRuleId, rules::Literal};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyntaxNodeId(pub usize);

pub enum SyntaxNode {
    Rule {
        rule: GlobalRuleId,
        children: Vec<SyntaxNodeId>,
    },
    Literal(Literal),
}

pub struct SyntaxTree {
    nodes: Vec<Spanned<SyntaxNode>>,
    pub roots: Vec<SyntaxNodeId>,
}
