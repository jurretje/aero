#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParseCost {
    pub structural: usize,
    pub edit: usize,
    pub ambiguity: usize,
}
