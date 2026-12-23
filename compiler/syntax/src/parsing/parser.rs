use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use source::{SourceId, SourceMap, SourceProvider};

use crate::{
    extensions::{
        ConstructId, ExtensionId, ExtensionRegistry, SyntaxExtension,
        bootstrap::bootstrap,
        builder::BuildError,
        expression::{Expr, ExprId, Literal, RuleRef, Symbol},
    },
    parsing::{
        edit::Edit,
        position::{CursorFrame, ParsePosition},
    },
    tree::SyntaxTree,
};

#[derive(Debug)]
pub struct ParseResult {
    output: Result<SyntaxTree, ParseError>,
    stats: ParseStats,
}

#[derive(Debug)]
pub struct ParseError {}

#[derive(Debug, Default)]
pub struct ParseStats {
    pub total_time: Duration,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionScope {
    extensions: HashSet<ExtensionId>,
}

impl ExtensionScope {
    pub fn bootstrap(id: ExtensionId) -> Self {
        let mut extensions = HashSet::new();
        extensions.insert(id);
        Self { extensions }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub position: ParsePosition,
    pub scope: ExtensionScope,
    pub edits: Vec<Edit>,
}

impl ParseState {
    pub fn new(source: SourceId, bootstrap: ExtensionId) -> Self {
        Self {
            position: ParsePosition::new(source),
            scope: ExtensionScope::bootstrap(bootstrap),
            edits: Vec::new(),
        }
    }

    pub fn push_frame(&mut self, frame: CursorFrame) {
        self.position.frames.push(frame);
    }

    pub fn pop_frame(&mut self) {
        self.position.frames.pop();
    }
}

pub struct ExpectedSymbols;

pub struct ParserConfig {
    start: ConstructId,
}

impl ParserConfig {
    pub fn new(start: ConstructId) -> Self {
        Self { start }
    }
}

pub struct Parser<'a, P: SourceProvider> {
    cfg: ParserConfig,
    bootstrap: ExtensionId,
    extension_registry: ExtensionRegistry,
    provider: &'a P,
    sources: &'a mut SourceMap,
}

pub enum Step {
    Continue(Vec<ParseState>),
    Complete,
    Failure,
}

pub struct ParseCost;

impl<'a, P: SourceProvider> Parser<'a, P> {
    pub fn new(sources: &'a mut SourceMap, provider: &'a P) -> Result<Self, BuildError> {
        let mut extension_registry = ExtensionRegistry::new();
        let (bootstrap_registry, starting_rule) = bootstrap()?;

        let bootstrap = extension_registry.register(SyntaxExtension::from(bootstrap_registry));

        Ok(Self {
            bootstrap,
            cfg: ParserConfig::new(ConstructId {
                extension: bootstrap,
                rule: starting_rule,
            }),
            provider,
            extension_registry,
            sources,
        })
    }

    pub fn parse(&mut self, id: SourceId) -> ParseResult {
        let src = self.sources.source(id);

        let measure = Instant::now();
        if let Ok(tree) = self.parse_exact(src, id) {
            return ParseResult {
                output: Ok(tree),
                stats: ParseStats {
                    total_time: measure.elapsed(),
                },
            };
        }

        self.recover(src)
    }

    fn initial_state(&self, source: SourceId) -> Result<ParseState, ()> {
        let mut state = ParseState::new(source, self.bootstrap);

        let registry = self
            .extension_registry
            .get_registry(self.bootstrap)
            .ok_or_else(|| todo!())?;
        let construct = self.cfg.start;

        state.push_frame(CursorFrame {
            construct,
            expression: registry.rules[&construct.rule].expression,
            sequence_index: 0,
        });

        Ok(state)
    }

    fn parse_exact(&self, src: &str, source: SourceId) -> Result<SyntaxTree, ()> {
        let init = self.initial_state(source)?;

        let mut pending = vec![init];

        while let Some(state) = pending.pop() {
            match self.advance(src, &state, false)? {
                Step::Continue(states) => {
                    pending.extend(states);
                }
                Step::Complete => {
                    todo!()
                }
                Step::Failure => todo!(),
            }
        }

        todo!()
    }

    fn advance(&self, src: &str, state: &ParseState, edits: bool) -> Result<Step, ()> {
        let mut state = state.clone();

        loop {
            let Some(frame) = state.position.frames.last().cloned() else {
                return Ok(Step::Complete);
            };

            let registry = self
                .extension_registry
                .get_registry(frame.construct.extension)
                .ok_or_else(|| todo!())?;

            let expr = registry.get_expression(frame.expression);

            match expr {
                Expr::Symbol(Symbol::Literal(literal)) => {
                    if !self.match_literal(src, &mut state, *literal) {
                        return Ok(Step::Failure);
                    }

                    state.pop_frame();
                }
                Expr::Symbol(Symbol::Construct(rule)) => {
                    let rule = match rule {
                        RuleRef::Local(rule_id) => *rule_id,
                        RuleRef::External(_) => todo!(),
                    };

                    let expression = registry.rules[&rule].expression;

                    state.push_frame(CursorFrame {
                        construct: ConstructId {
                            extension: frame.construct.extension,
                            rule,
                        },
                        expression,
                        sequence_index: 0,
                    });
                }
                Expr::Seq(items) => {
                    let index = frame.sequence_index;

                    if index >= items.len() {
                        todo!()
                    }

                    todo!()
                }
                Expr::Alt(items) => todo!(),
                Expr::Opt(inner) => todo!(),
                Expr::Star(inner) => todo!(),
                Expr::Plus(inner) => todo!(),
            }
        }

        todo!()
    }

    fn match_literal(&self, src: &str, state: &mut ParseState, literal: Literal) -> bool {
        let expected = match literal {
            Literal::Bootstrap(c) => c,
            Literal::Extension(r) => {
                todo!()
            }
        };

        let Some(actual) = src[state.position.offset..].chars().next() else {
            return false;
        };

        if actual != expected {
            return false;
        }

        state.position.offset += actual.len_utf8();
        true
    }

    fn branch(&self, state: &ParseState, expressions: &[ExprId]) -> Step {
        todo!()
    }

    fn distance(&mut self) -> ParseCost {
        todo!()
    }

    fn cached(&self, id: ExprId, start: usize, end: usize, edits: bool) -> Option<()> {
        todo!()
    }
    fn recover(&self, src: &str) -> ParseResult {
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
