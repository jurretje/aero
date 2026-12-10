use std::collections::HashMap;

use crate::extensions::{GlobalRuleId, expression::Literal};

pub mod compiler;

#[derive(Debug, Default)]
pub struct GrammarGraph {
    pub transitions: HashMap<GraphNodeId, Vec<GraphTransition>>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct GraphNodeId(pub usize);

#[derive(Debug)]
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
