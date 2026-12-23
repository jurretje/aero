use source::{SourceId, SourceMap};

use crate::extensions::{ConstructId, expression::ExprId};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CursorFrame {
    pub construct: ConstructId,
    pub expression: ExprId,
    pub sequence_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParsePosition {
    pub source: SourceId, // really necessary, maybe pass SourceMap?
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
