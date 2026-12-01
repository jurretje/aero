use std::collections::HashMap;

use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Region {
    pub source: SourceId,
    pub span: Span,
}

pub enum FileName {
    Root(usize),
    Source(Region),
}

pub struct SourceFile {
    pub name: FileName,
    source: String,
}

#[derive(Default)]
pub struct SourceMap {
    root_names: Vec<String>,
    files: HashMap<SourceId, SourceFile>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_root(&mut self, name: String, source: String) -> SourceId {
        let index = self.root_names.len();
        self.root_names.push(name);

        let id = SourceId(self.files.len());
        self.files.insert(
            id,
            SourceFile {
                name: FileName::Root(index),
                source,
            },
        );

        id
    }

    pub fn insert_source(&mut self, parent: SourceId, span: Span, source: String) -> SourceId {
        let id = SourceId(self.files.len());

        self.files.insert(
            id,
            SourceFile {
                name: FileName::Source(Region {
                    source: parent,
                    span,
                }),
                source,
            },
        );

        id
    }

    pub fn source_location<T, E>(
        &self,
        id: SourceId,
        root: impl FnOnce(&str) -> Result<T, E>,
        source: impl FnOnce(T, &str, bool) -> Result<T, E>,
    ) -> Result<T, E> {
        match self.get_file_name(id) {
            FileName::Root(index) => root(self.get_root_name(*index)),
            FileName::Source(region) => {
                let parent = self.source_location(region.source, root, source)?;

                let is_root = matches!(self.get_file_name(region.source), FileName::Root(_));
                
                todo!()
            }
        }
    }

    fn get_root_name(&self, index: usize) -> &str {
        &self.root_names[index]
    }

    fn get_file_name(&self, id: SourceId) -> &FileName {
        &self.files[&id].name
    }

    pub fn get_source(&self, id: SourceId) -> &str {
        &self.files[&id].source
    }

    pub fn get_text(&self, region: Region) -> &str {
        region.span.text(self.get_source(region.source))
    }
}
