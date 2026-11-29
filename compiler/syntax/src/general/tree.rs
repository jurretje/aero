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

impl SyntaxTree {
    pub fn get(&self, id: SyntaxNodeId) -> Option<&Spanned<SyntaxNode>> {
        let SyntaxNodeId(index) = id;
        self.nodes.get(index)
    }
}
