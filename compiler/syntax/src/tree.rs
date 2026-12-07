use source::{origin::Origin, span::Spanned};

use crate::{extension::GlobalRuleId, grammar::rule::Literal};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyntaxNodeId(pub usize);

pub type SyntaxNode = Spanned<Origin<RuleNode, Literal>>;

pub struct RuleNode {
    pub rule: GlobalRuleId,
    children: Vec<SyntaxNodeId>,
}

pub struct SyntaxTree {
    nodes: Vec<SyntaxNode>,
    pub roots: Vec<SyntaxNodeId>,
}

impl SyntaxTree {
    pub fn get(&self, id: SyntaxNodeId) -> Option<&SyntaxNode> {
        let SyntaxNodeId(index) = id;
        self.nodes.get(index)
    }
}
