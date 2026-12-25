use source::{PathView, Region, SourceId, SourceMap, Span};

use crate::{
    attributes::Annotation,
    resolvers::find_annotated_children,
    tree::{SyntaxNodeId, SyntaxTree},
};

#[derive(Debug, Clone)]
pub struct ModulePath {
    source: SourceId,
    segments: Vec<Span>,
}

impl PathView for ModulePath {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.segments
            .iter()
            .map(|&s| sources.text(Region::new(self.source, s)))
    }
}

pub struct ModulePathResolver {
    source: SourceId,
}

impl ModulePathResolver {
    pub fn resolve(&self, tree: &SyntaxTree, node: SyntaxNodeId) -> Result<ModulePath, ()> {
        // CALLER VALIDATES

        let segments = find_annotated_children(tree, node, Annotation::Ident)?
            .filter_map(|id| tree.get(id))
            .map(|n| n.span)
            .collect();

        Ok(ModulePath {
            source: self.source,
            segments,
        })
    }
}
