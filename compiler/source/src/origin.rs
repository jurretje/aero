use crate::map::Region;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Trace<T, S> {
    Fundamental(T),
    Derived(S),
}

pub type Origin<S> = Trace<S, Region>;
