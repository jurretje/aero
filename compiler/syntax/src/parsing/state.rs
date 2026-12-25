use source::SourceId;

use crate::{
    extensions::{ExtensionId, expression::ExprId},
    parsing::{
        edit::Edit,
        parser::ExtensionScope,
        position::{CursorFrame, ParsePosition},
    },
    tree::TreeBuilder,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseState {
    pub position: ParsePosition,
    pub scope: ExtensionScope,
    pub edits: Vec<Edit>,
    pub builder: TreeBuilder,
}

impl ParseState {
    pub fn new(source: SourceId, bootstrap: ExtensionId) -> Self {
        Self {
            position: ParsePosition::new(source),
            scope: ExtensionScope::bootstrap(bootstrap),
            edits: Vec::new(),
            builder: TreeBuilder::new()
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
