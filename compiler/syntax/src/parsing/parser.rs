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

    pub fn advance_sequence(&mut self, items: &[ExprId]) -> bool {
        let Some(frame) = self.position.frames.last_mut() else {
            return false;
        };

        let Some(expression) = items.get(frame.index).copied() else {
            return true;
        };

        let child = frame.child(expression);
        frame.index += 1;

        self.push_frame(child);
        true
    }

    pub fn branch(&self, expressions: &[ExprId]) -> Vec<Self> {
        expressions
            .iter()
            .enumerate()
            .filter_map(|(index, &expression)| {
                let mut branch = self.clone();
                let frame = branch.position.frames.last_mut()?;
                frame.index = index;
                let child = frame.child(expression);
                branch.push_frame(child);
                Some(branch)
            })
            .collect()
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
        let measure = Instant::now();
        if let Ok(tree) = self.parse_exact(id) {
            return ParseResult {
                output: Ok(tree),
                stats: ParseStats {
                    total_time: measure.elapsed(),
                },
            };
        }

        self.recover(id)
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
            index: 0,
        });

        Ok(state)
    }

    fn parse_exact(&self, source: SourceId) -> Result<SyntaxTree, ()> {
        let init = self.initial_state(source)?;

        let mut pending = vec![init];

        while let Some(state) = pending.pop() {
            dbg!(&state);
            match self.advance(source, &state, false)? {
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

    fn advance(&self, source: SourceId, state: &ParseState, edits: bool) -> Result<Step, ()> {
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
                let mut next = state.clone();

                if !self.match_literal(source, &mut next, *literal) {
                    return Ok(Step::Failure);
                }

                next.pop_frame();
                Ok(Step::Continue(vec![next]))
            }
            Expr::Symbol(Symbol::Construct(rule)) => {
                let rule = match rule {
                    RuleRef::Local(rule_id) => *rule_id,
                    RuleRef::External(_) => todo!(),
                };

                let mut next = state.clone();
                next.pop_frame();

                next.push_frame(CursorFrame {
                    construct: ConstructId {
                        extension: frame.construct.extension,
                        rule,
                    },
                    expression: registry.rules[&rule].expression,
                    index: 0,
                });

                Ok(Step::Continue(vec![next]))
            }
            Expr::Seq(items) => {
                let index = frame.index;

                if index >= items.len() {
                    todo!()
                }

                let mut next = state.clone();
                if !next.advance_sequence(items) {
                    return Ok(Step::Failure);
                }

                Ok(Step::Continue(vec![next]))
            }
            Expr::Alt(items) => {
                let branches = state.branch(items);
                if branches.is_empty() {
                    Ok(Step::Failure)
                } else {
                    Ok(Step::Continue(branches))
                }
            }
            Expr::Opt(inner) => todo!(),
            Expr::Star(inner) => todo!(),
            Expr::Plus(inner) => todo!(),
        }
    }

    fn match_literal(&self, source: SourceId, state: &mut ParseState, literal: Literal) -> bool {
        let expected = literal.resolve(self.sources);

        let Some(actual) = self.sources.source(source)[state.position.offset..]
            .chars()
            .next()
        else {
            return false;
        };

        if actual != expected {
            return false;
        }

        state.position.offset += actual.len_utf8();
        true
    }

    fn distance(&mut self) -> ParseCost {
        todo!()
    }

    fn cached(&self, id: ExprId, start: usize, end: usize, edits: bool) -> Option<()> {
        todo!()
    }
    fn recover(&self, source: SourceId) -> ParseResult {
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
