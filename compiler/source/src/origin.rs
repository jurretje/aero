#[derive(Debug, Clone, Copy)]
pub enum Origin<T, S> {
    Fundamental(T),
    Derived(S),
}
