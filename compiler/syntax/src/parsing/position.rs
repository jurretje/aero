use source::{SourceId, SourceMap};

use crate::extensions::{ConstructId, expression::ExprId};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CursorFrame {
    pub construct: ConstructId,
    pub expression: ExprId,
    pub index: usize,
}

impl CursorFrame {
    pub fn new(construct: ConstructId, expression: ExprId) -> Self {
        Self {
            construct,
            expression,
            index: 0,
        }
    }

    pub fn child(&self, expression: ExprId) -> Self {
        Self::new(self.construct, expression)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParsePosition {
    source: SourceId, // really necessary, maybe pass SourceMap?
    pub offset: usize,
    pub frames: Vec<CursorFrame>,
}

impl ParsePosition {
    pub fn new(source: SourceId) -> Self {
        Self {
            source,
            offset: 0,
            frames: Vec::new(),
        }
    }

    pub fn at_eof(&self, sources: &SourceMap) -> bool {
        self.offset >= sources.source(self.source).len()
    }
}
