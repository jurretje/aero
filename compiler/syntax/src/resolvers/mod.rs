use crate::{
    attributes::Annotation,
    tree::{NodeKind, SyntaxNodeId, SyntaxTree},
};

pub mod module_path;

pub fn find_annotated_children(
    tree: &SyntaxTree,
    parent: SyntaxNodeId,
    annotation: Annotation,
) -> Result<impl Iterator<Item = SyntaxNodeId>, ()> {
    let node = tree.get(parent).ok_or_else(|| todo!())?;

    let NodeKind::Construct(construct) = &node.inner else {
        todo!()
    };

    Ok(construct.children.iter().copied().filter(move |&id| {
        let Some(child) = tree.get(id) else {
            return false;
        };

        matches!(&child.inner, NodeKind::Construct(c) if c.annotation == Some(annotation))
    }))
}
