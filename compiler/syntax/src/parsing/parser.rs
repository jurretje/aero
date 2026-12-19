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
        expression::{Expr, ExprId},
        rule::{RuleId, RuleRegistry},
    },
    parsing::edit::Edit,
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

impl ParsePosition {
    pub fn at_eof(&self, sources: &SourceMap) -> bool {
        self.offset >= sources.source(self.source).len()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionScope {
    extensions: HashSet<ExtensionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub position: ParsePosition,
    pub scope: ExtensionScope,
    pub choice_stack: Vec<usize>,
    pub edits: Vec<Edit>,
}

pub struct ExpectedSymbols;

pub struct ParserConfig {
    starting_rule: RuleId,
}

pub struct Parser<'a, T: SourceProvider> {
    bootstrap: RuleRegistry,
    cfg: ParserConfig,
    provider: &'a T,
    sources: &'a mut SourceMap,
}

pub enum Advance {
    Continue(Vec<ParseState>),
    Complete,
    Failure,
}

pub struct ParseCost;

impl<'a, P: SourceProvider> Parser<'a, P> {
    pub fn new(sources: &'a mut SourceMap, provider: &'a P) -> Result<Self, BuildError> {
        let (bootstrap, starting_rule) = bootstrap()?;

        Ok(Self {
            cfg: ParserConfig { starting_rule },
            bootstrap,
            provider,
            sources,
        })
    }

    pub fn parse(&mut self, id: SourceId) -> ParseResult {
        let source = self.sources.source(id);

        if let Ok(tree) = self.parse_exact(source) {
            return ParseResult {
                output: todo!(),
                stats: ParseStats::default(),
            };
        }

        self.recover(source)
    }

    fn initial_state(&self) -> ParseState {
        todo!()
    }

    fn parse_exact(&self, source: &str) -> Result<(), ()> {
        let initial = self.initial_state();

        let mut pending = vec![initial];

        while let Some(state) = pending.pop() {
            match self.advance(source, &state, false) {
                Advance::Continue(states) => {
                    pending.extend(states);
                }
                Advance::Complete => {
                    todo!()
                }
                Advance::Failure => todo!(),
            }
        }

        todo!()
    }

    fn distance(
        &mut self,
        expression_id: ExprId,
        source: &str,
        start: usize,
        end: usize,
        edits: bool,
    ) -> ParseCost {
        if let Some(result) = self.cached(expression_id, start, end, edits) {
            todo!()
        }

        let expr = self.bootstrap.expression(expression_id);

        let cost = match expr {
            Expr::Symbol(s) => todo!(),
            Expr::Seq(items) => {}
            Expr::Alt(items) => {}
            Expr::Opt(inner) => {}
            Expr::Star(inner) => {}
            Expr::Plus(inner) => {}
        };

        todo!()
    }

    fn cached(&self, id: ExprId, start: usize, end: usize, edits: bool) -> Option<()> {
        todo!()
    }

    fn advance(&self, source: &str, state: &ParseState, edits: bool) -> Advance {
        todo!()
    }

    fn recover(&self, source: &str) -> ParseResult {
        todo!()
    }

    fn expected(&self, state: &ParseState) -> ExpectedSymbols {
        todo!()
    }
}

struct Interpretation;
fn interpretations(start: usize, end: usize, source: &str) -> Vec<Interpretation> {
    todo!()
}
