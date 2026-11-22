use std::collections::HashMap;

use crate::general::{
    extension::ExtensionRegistry,
    rules::{ExprId, Literal, RuleId, RuleRegistry},
};

pub struct GrammarCompiler {
    next_node: usize,
    graph: GrammarGraph,
}

impl GrammarCompiler {
    pub fn new() -> Self {
        Self {
            next_node: 0,
            graph: GrammarGraph {
                transitions: HashMap::new(),
            },
        }
    }

    fn new_node(&mut self) -> GraphNodeId {
        let id = GraphNodeId(self.next_node);
        self.next_node += 1;
        id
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

    pub fn compile(&mut self, registry: ExtensionRegistry) -> Result<(), ()> {
        todo!()
    }

    fn compile_expr(
        &mut self,
        rr: &RuleRegistry,
        expr: ExprId,
        start: GraphNodeId,
        end: GraphNodeId,
    ) -> Result<(), ()> {
        todo!()
    }
}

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
        rule: RuleId,
    },
    Return,
}
