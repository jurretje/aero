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
    Construct(Construct),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Construct {
    pub id: ConstructId,
    pub annotation: Option<Annotation>,
    pub children: Vec<SyntaxNodeId>,
}

impl Construct {
    pub fn new(id: ConstructId) -> Self {
        Self {
            id,
            annotation: None,
            children: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct SyntaxTree {
    nodes: Vec<SyntaxNode>,
    root: SyntaxNodeId,
}

impl SyntaxTree {
    pub fn new(nodes: Vec<SyntaxNode>, root: SyntaxNodeId) -> Self {
        Self { nodes, root }
    }

    pub fn get(&self, id: SyntaxNodeId) -> Option<&SyntaxNode> {
        let SyntaxNodeId(index) = id;
        self.nodes.get(index)
    }

    pub fn add_construct_to(&mut self, id: SyntaxNodeId) -> SyntaxNodeId {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeBuilder {}

impl TreeBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn finish(self) -> SyntaxTree {
        todo!()
    }
}
