/// Creates a standalone entity: `UserBuilder::init().with_username(...).build()`.
pub trait EntityBuilder<E>: Sized {
    fn init() -> Self;

    fn build(self) -> E;
}

/// Creates an entity that only exists between two other entities:
/// `OrganizationUserBuilder::between(&organization, &user).build()`.
pub trait RelationshipBuilder<E, L, R>: Sized {
    fn between(left: &L, right: &R) -> Self;

    fn build(self) -> E;
}
