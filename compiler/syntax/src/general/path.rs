use source::map::Region;

#[derive(Debug, Clone)]
pub struct MPath { // awe, that's so wholesome
    pub segments: Vec<Region>,
}
