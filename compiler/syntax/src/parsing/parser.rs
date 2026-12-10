use std::collections::HashSet;

use source::{
    map::{SourceId, SourceMap},
    provider::SourceProvider,
};

use crate::{extensions::ExtensionId, tree::SyntaxTree};

pub struct ParseResult {
    output: Result<SyntaxTree, ParseError>,
    stats: ParseStats,
}

pub struct ParseError;
#[derive(Debug, Default)]
pub struct ParseStats;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParsePosition {
    pub source: SourceId,
    pub offset: usize,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct SearchNodeId(pub usize);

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
    pub position: ParsePosition,
    pub scope: ExtensionScope,
}

pub struct Parser {}

impl Parser {
    pub fn new() -> Self {
        Self {}
    }

    pub fn parse(
        &mut self,
        provider: &impl SourceProvider,
        sources: &mut SourceMap,
        id: SourceId,
    ) -> ParseResult {
        let source = sources.source(id);

        if let Some(tree) = self.parse_exact(source) {
            return ParseResult {
                output: Ok(tree),
                stats: ParseStats::default(),
            };
        }

        self.recover(source)
    }

    fn parse_exact(&self, source: &str) -> Option<SyntaxTree> {
        todo!()
    }

    fn recover(&self, source: &str) -> ParseResult {
        todo!()
    }
}
