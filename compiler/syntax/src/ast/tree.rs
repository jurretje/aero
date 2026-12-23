use source::Spanned;

use crate::{
    attributes::Annotation,
    extensions::{ConstructId, expression::Literal},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyntaxNodeId(pub usize);

pub type SyntaxNode = Spanned<NodeKind>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Literal(Literal),
    Construct(ConstructNode),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstructNode {
    pub construct: ConstructId,
    pub annotation: Option<Annotation>,
    pub children: Vec<SyntaxNodeId>,
}

#[derive(Debug)]
pub struct SyntaxTree {
    nodes: Vec<SyntaxNode>,
    pub roots: Vec<SyntaxNodeId>,
}

impl SyntaxTree {
    pub fn new(nodes: Vec<SyntaxNode>, roots: Vec<SyntaxNodeId>) -> Self {
        Self { nodes, roots }
    }

    pub fn get(&self, id: SyntaxNodeId) -> Option<&SyntaxNode> {
        let SyntaxNodeId(index) = id;
        self.nodes.get(index)
    }
}
