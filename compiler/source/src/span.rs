use std::fmt::Debug;

use crate::location::Location;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: Location,
    pub end: Location,
}

impl Span {
    pub fn text<'s>(&self, s: &'s str) -> &'s str {
        &s[self.start.offset..self.end.offset]
    }

    pub fn from(s: &str, start: usize, end: usize) -> Self {
        Self {
            start: Location::from(s, start),
            end: Location::from(s, end),
        }
    }

    pub fn combine(first: Self, second: Self) -> Self {
        Self {
            start: first.start,
            end: second.end,
        }
    }

    pub fn intersects(&self, other: Span) -> bool {
        self.start.offset < other.end.offset && other.start.offset < self.end.offset
    }

    pub fn contains(&self, offset: usize) -> bool {
        self.start.offset <= offset && offset < self.end.offset
    }

    pub fn is_empty(&self) -> bool {
        self.start.offset == self.end.offset
    }

    pub fn len(&self) -> usize {
        self.end.offset - self.start.offset
    }
}

#[derive(Clone)]
pub struct Spanned<T> {
    pub span: Span,
    pub inner: T,
}

impl<T> Spanned<T> {
    pub fn new(span: Span, inner: T) -> Self {
        Self { span, inner }
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanned<U> {
        Spanned {
            inner: f(self.inner),
            span: self.span,
        }
    }
}

impl<T: Debug> Debug for Spanned<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "{:#?}", self.inner)
        } else {
            write!(f, "{:?}", self.inner)
        }
    }
}
