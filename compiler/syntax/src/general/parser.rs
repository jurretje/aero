use source::map::SourceId;

use crate::general::{
    extension::ExtensionId,
    grammar::{CompiledGrammar, GraphNodeId},
};

pub struct ParseResult;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct SearchNodeId(pub usize);

pub struct SearchNode {
    pub state: ParseState,
    pub cost: ParseCost,
    pub predecessor: Option<SearchNodeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParseCost {
    cost: usize,
}

pub struct ParseState {
    pub graph: GraphNodeId,
    pub stack: ReturnStack,
}

pub struct ReturnStack {
    frames: Vec<ReturnFrame>,
}

pub struct ReturnFrame {
    extension: ExtensionId,
    node_id: GraphNodeId,
}

pub struct Parser {
    grammar: CompiledGrammar,
    nodes: Vec<SearchNode>,
}

impl Parser {
    pub fn new() -> Self {
        todo!()
    }

    pub fn parse(&mut self, source_id: SourceId) -> ParseResult {
        todo!()
    }
}
