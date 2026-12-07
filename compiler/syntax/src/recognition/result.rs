use crate::parsing::parser::ParseCost;

pub struct RecognitionResult {
    pub cost: ParseCost,
    pub end: usize,
}

pub struct RecognitionSet {
    pub results: Vec<RecognitionResult>,
}
