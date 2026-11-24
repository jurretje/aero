use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Hash, Default)]
pub struct Location {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Location {
    pub fn from(s: &str, offset: usize) -> Self {
        let prefix = &s[..offset];

        let line = prefix.bytes().filter(|b| *b == b'\n').count();

        let column = prefix
            .rsplit('\n')
            .next()
            .map_or(0, |line| line.chars().count());

        Self {
            offset,
            line,
            column,
        }
    }
}
