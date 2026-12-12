use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(
    regex = r#"^the project "(.+)" has the domain entity "([^"]+)"(?: with the properties "([^"]*)")?(?: (?:and|with) the associations "([^"]*)")?$"#
)]
async fn has_domain_entity(
    world: &mut AcceptanceWorld,
    project: String,
    name: String,
    properties: String,
    associations: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_domain_entity(&project, &name, &properties, &associations)
        .await
}

#[given(
    regex = r#"^the domain entity "(.+)" has the fixture "([^"]+)"(?: with the values "([^"]*)")?(?: and the links "([^"]*)")?$"#
)]
async fn has_fixture(
    world: &mut AcceptanceWorld,
    entity: String,
    name: String,
    values: String,
    links: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_fixture(&entity, &name, &values, &links)
        .await
}
