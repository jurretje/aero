use std::collections::HashSet;

use source::{
    map::{Region, SourceId, SourceMap},
    span::Span,
};

use crate::{
    extension::ExtensionId,
    grammar::{CompiledGrammar, GraphNodeId},
    rules::Literal,
};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub stack: ReturnStack,
    pub scope: ExtensionScope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionScope {
    pub extensions: HashSet<ExtensionId>,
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

    fn successors(
        &self,
        grammar: &CompiledGrammar,
        sources: &SourceMap,
        state: &ParseState,
    ) -> Vec<(ParseState, ParseCost)> {
        let mut result = Vec::new();

        result
    }

    fn match_literal(
        sources: &SourceMap,
        position: ParsePosition,
        literal: &Literal,
    ) -> Option<(Region, ParsePosition)> {
        let source = sources.get_source(position.source);

        let expected = match literal {
            Literal::Bootstrap(c) => {
                let actual = source.get(position.offset..)?;
                let ch = actual.chars().next()?;
                if ch != *c {
                    return None;
                }

                let end = position.offset + ch.len_utf8();

                return Some((
                    Region {
                        source: position.source,
                        span: Span::from(source, position.offset, end),
                    },
                    ParsePosition {
                        offset: end,
                        ..position
                    },
                ));
            }
            Literal::Source(region) => sources.get_text(*region),
        };

        let remaining = source.get(position.offset..)?;

        if !remaining.starts_with(expected) {
            return None;
        }

        let end = position.offset + expected.len();

        Some((
            Region {
                source: position.source,
                span: Span::from(source, position.offset, end),
            },
            ParsePosition {
                offset: end,
                ..position
            },
        ))
    }
}
