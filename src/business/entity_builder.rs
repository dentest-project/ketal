pub trait EntityBuilder<E>: Sized {
    fn init() -> Self;

    fn build(self) -> E;
}

pub trait RelationshipBuilder<E, L, R>: Sized {
    fn between(left: &L, right: &R) -> Self;

    fn build(self) -> E;
}

pub trait OwnedEntityBuilder<E, O>: Sized {
    fn within(owner: &O) -> Self;

    fn build(self) -> E;
}
