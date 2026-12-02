use std::collections::HashMap;

use crate::general::module::path::ModulePath;

#[derive(Debug, Clone)]
pub struct Annotation {
    pub path: ModulePath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnnotationId(pub usize);

pub struct AnnotationRegistry {
    pub definitions: HashMap<AnnotationId, Annotation>,
}
