use std::collections::HashSet;

use source::{
    map::{SourceId, SourceMap},
    provider::SourceProvider,
};

use crate::{
    extensions::{
        ExtensionId,
        bootstrap::bootstrap,
        builder::BuildError,
        expression::ExprId,
        rule::{RuleId, RuleRegistry},
    },
    tree::SyntaxTree,
};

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

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionScope {
    extensions: HashSet<ExtensionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub position: ParsePosition,
    pub scope: ExtensionScope,
}

pub struct GrammarCursor {
    pub current: ExprId,
    pub stack: Vec<GrammarFrame>,
}

pub struct GrammarFrame {}

pub struct ExpectedSymbols;

pub struct ParserConfig {
    starting_rule: RuleId,
}

pub struct Parser {
    bootstrap: RuleRegistry,
    cfg: ParserConfig,
}

impl Parser {
    pub fn new() -> Result<Self, BuildError> {
        let (bootstrap, starting_rule) = bootstrap()?;

        Ok(Self {
            cfg: ParserConfig { starting_rule },
            bootstrap,
        })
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

    fn expected(&self, state: &ParseState) -> ExpectedSymbols {
        todo!()
    }
}
