use source::map::Region;

#[derive(Debug, Clone)]
pub struct ModulePath {
    pub segments: Vec<Region>,
}
