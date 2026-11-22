use source::map::SourceId;

use crate::general::grammar::GraphNodeId;

pub struct ParseResult;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct SearchNodeId(pub usize);

pub struct SearchNode {
    pub state: ParseState,
    pub cost: ParseCost,
    pub predecessor: Option<SearchNodeId>,
}

pub struct ParseCost;

pub struct ReturnStack {
    // where to return to on a return transition
}

pub struct ParseState {
    pub graph: GraphNodeId,
    pub stack: ReturnStack,
    // todo
}

pub struct Parser {}

impl Parser {
    pub fn new() -> Self {
        todo!()
    }

    pub fn parse(&mut self, source_id: SourceId) -> ParseResult {
        todo!()
    }
}
