use std::collections::HashMap;

use crate::general::{
    extension::{ExtensionId, ExtensionRegistry, GlobalRuleId, SyntaxExtension},
    rules::{Expr, ExprId, Literal, RuleRef, RuleRegistry},
};

#[derive(Default)]
pub struct GrammarGraph {
    pub transitions: HashMap<GraphNodeId, Vec<GraphTransition>>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct GraphNodeId(pub usize);

pub enum GraphTransition {
    Epsilon {
        target: GraphNodeId,
    },
    Match {
        target: GraphNodeId,
        literal: Literal,
    },
    Call {
        target: GraphNodeId,
        rule: GlobalRuleId,
    },
    Return,
}

pub struct CompiledGrammar {
    pub graphs: HashMap<ExtensionId, GrammarGraph>,
    pub entries: HashMap<GlobalRuleId, GraphNodeId>,
}

impl CompiledGrammar {
    pub fn compile(registry: &ExtensionRegistry) -> Result<Self, ()> {
        let mut graphs = HashMap::new();
        let mut entries = HashMap::new();

        let mut compiler = GrammarCompiler::new();
        for (id, extension) in registry.iter() {
            let graph = compiler.compile(id, extension, &mut entries)?;
            graphs.insert(id, graph);
        }

        Ok(Self { graphs, entries })
    }
}

#[derive(Debug, Clone, Copy)]
struct Fragment {
    start: GraphNodeId,
    end: GraphNodeId,
}

pub struct GrammarCompiler {
    graph: GrammarGraph,
    next_node: usize,
    current_extension: ExtensionId,
}

impl GrammarCompiler {
    pub fn new() -> Self {
        const PLACEHOLDER: usize = 0;
        Self {
            graph: GrammarGraph::default(),
            next_node: 0,
            current_extension: ExtensionId(PLACEHOLDER),
        }
    }

    pub fn compile(
        &mut self,
        id: ExtensionId,
        extension: &SyntaxExtension,
        entries: &mut HashMap<GlobalRuleId, GraphNodeId>,
    ) -> Result<GrammarGraph, ()> {
        self.current_extension = id;
        self.next_node = 0;

        for (rule_id, rule) in extension.iter() {
            let fragment = self.new_fragment();
            let Fragment { start, end } = fragment;

            entries.insert(
                GlobalRuleId {
                    extension: id,
                    rule: rule_id,
                },
                start,
            );

            self.add_transition(end, GraphTransition::Return);

            self.compile_expr(&extension.rule_registry, rule.expression, fragment)?;
        }

        Ok(std::mem::take(&mut self.graph))
    }

    fn new_node(&mut self) -> GraphNodeId {
        let id = GraphNodeId(self.next_node);
        self.next_node += 1;
        id
    }

    fn new_fragment(&mut self) -> Fragment {
        let start = self.new_node();
        let end = self.new_node();
        Fragment { start, end }
    }

    fn add_transition(&mut self, from: GraphNodeId, transition: GraphTransition) {
        self.graph
            .transitions
            .entry(from)
            .or_default()
            .push(transition);
    }

    fn epsilon(&mut self, from: GraphNodeId, to: GraphNodeId) {
        self.add_transition(from, GraphTransition::Epsilon { target: to });
    }

    fn embed(&mut self, outer: Fragment, inner: Fragment) {
        self.epsilon(outer.start, inner.start);
        self.epsilon(inner.end, outer.end);
    }

    fn compile_expr(
        &mut self,
        rr: &RuleRegistry,
        id: ExprId,
        fragment: Fragment,
    ) -> Result<(), ()> {
        let Fragment { start, end } = fragment;
        match rr.get_expr(id).ok_or(())? {
            // TODO
            Expr::Literal(literal) => {
                self.add_transition(
                    start,
                    GraphTransition::Match {
                        target: end,
                        literal: literal.clone(),
                    },
                );
            }
            Expr::Seq(items) => {
                let mut current = start;
                let mut items = items.iter().peekable();

                while let Some(item) = items.next() {
                    let next = if items.peek().is_none() {
                        end
                    } else {
                        self.new_node()
                    };

                    self.compile_expr(
                        rr,
                        *item,
                        Fragment {
                            start: current,
                            end: next,
                        },
                    )?;
                    current = next;
                }

                if current == start {
                    self.epsilon(start, end);
                }
            }
            Expr::Alt(items) => {
                for item in items {
                    let branch = self.new_fragment();
                    self.compile_expr(rr, *item, branch)?;
                    self.embed(fragment, branch);
                }
            }
            Expr::Opt(item) => self.compile_optional(rr, *item, fragment)?,
            Expr::Star(item) => {
                self.compile_optional(rr, *item, fragment)?;
                self.compile_plus(rr, *item, fragment)?;
            }
            Expr::Plus(item) => self.compile_plus(rr, *item, fragment)?,
            Expr::Ref(rule_ref) => {
                let rule = match *rule_ref {
                    RuleRef::Local(rule) => GlobalRuleId {
                        extension: self.current_extension,
                        rule,
                    },
                    RuleRef::Global(id) => id,
                };

                self.add_transition(start, GraphTransition::Call { target: end, rule });
            }
        }

        Ok(())
    }

    fn compile_optional(
        &mut self,
        rr: &RuleRegistry,
        item: ExprId,
        fragment: Fragment,
    ) -> Result<(), ()> {
        self.epsilon(fragment.start, fragment.end);
        self.compile_expr(rr, item, fragment)?;
        Ok(())
    }

    fn compile_plus(
        &mut self,
        rr: &RuleRegistry,
        item: ExprId,
        fragment: Fragment,
    ) -> Result<(), ()> {
        let inner = self.new_fragment();

        self.compile_expr(rr, item, inner)?;
        self.epsilon(inner.end, inner.start);

        self.embed(fragment, inner);

        Ok(())
    }
}
