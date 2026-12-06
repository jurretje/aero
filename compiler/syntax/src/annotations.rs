use std::collections::HashMap;

use source::module::path::ModulePath;

#[derive(Debug, Clone)]
pub enum Annotation {
    Builtin(BuiltinAnnotation),
    User(ModulePath),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnnotationId(pub usize);

pub struct AnnotationRegistry {
    pub definitions: HashMap<AnnotationId, Annotation>,
}

#[derive(Debug, Clone)]
pub enum BuiltinAnnotation {}
