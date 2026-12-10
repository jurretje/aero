use source::{origin::Ontology, span::Spanned};

use crate::extensions::{ConstructId, expression::Literal};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyntaxNodeId(pub usize);

pub type SyntaxNode = Spanned<Ontology<Literal, ConstructNode>>;

pub struct ConstructNode {
    pub construct: ConstructId,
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
