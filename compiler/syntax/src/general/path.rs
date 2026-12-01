use source::map::Region;

#[derive(Debug, Clone)]
pub struct MPath {
    pub segments: Vec<Region>,
}
