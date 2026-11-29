use std::collections::HashMap;

use crate::general::path::MPath;

#[derive(Debug, Clone)]
pub struct Annotation {
    pub path: MPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnnotationId(pub usize);

pub struct AnnotationRegistry {
    pub definitions: HashMap<AnnotationId, Annotation>,
}
