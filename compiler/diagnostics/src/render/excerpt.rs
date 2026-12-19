use source::map::SourceId;

pub struct Excerpt {
    pub source: SourceId,
    pub start_line: usize,
    pub end_line: usize,
}

