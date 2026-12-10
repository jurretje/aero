use std::collections::HashSet;

use source::map::{SourceId, SourceMap};

use crate::{extensions::ExtensionId, graph::GraphNodeId};

pub struct ParseResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParsePosition {
    pub source: SourceId,
    pub offset: usize,
}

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

pub struct ParseCandidate {
    pub state: ParseState,
    pub cost: ParseCost,
    pub action: ParseAction,
}

pub struct ParseAction;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionScope {
    extensions: HashSet<ExtensionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub stack: ReturnStack,
    pub scope: ExtensionScope,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReturnStack {
    frames: Vec<ReturnFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReturnFrame {
    extension: ExtensionId,
    node_id: GraphNodeId,
}

pub struct Parser {
    nodes: Vec<SearchNode>,
}

impl Parser {
    pub fn new() -> Self {
        todo!()
    }

    pub fn parse(&mut self, sources: &mut SourceMap, id: SourceId) -> ParseResult {
        todo!()
    }
}
