use super::FeatureFixture;

pub struct FeatureFixtureTable<'a> {
    pub(super) fixtures: Vec<&'a FeatureFixture>,
}

impl<'a> FeatureFixtureTable<'a> {
    pub(super) fn grouping(fixtures: &'a [FeatureFixture]) -> Vec<Self> {
        let mut tables: Vec<Self> = Vec::new();
        for fixture in fixtures {
            match tables
                .iter_mut()
                .find(|table| table.shows_entity_of(fixture))
            {
                Some(table) => table.fixtures.push(fixture),
                None => tables.push(Self {
                    fixtures: vec![fixture],
                }),
            }
        }

        tables
    }

    pub(super) fn sentence(&self) -> String {
        self.fixtures
            .first()
            .map(|fixture| fixture.sentence())
            .unwrap_or_default()
    }

    pub(super) fn rows(&self) -> Vec<Vec<String>> {
        let header = self.fixtures.first().map(|fixture| {
            std::iter::once(fixture.entity_name.clone())
                .chain(fixture.elements.iter().map(|element| element.name.clone()))
                .collect()
        });
        let rows = self.fixtures.iter().map(|fixture| {
            std::iter::once(fixture.name.clone())
                .chain(fixture.elements.iter().map(|element| element.value.clone()))
                .collect()
        });

        header.into_iter().chain(rows).collect()
    }

    fn shows_entity_of(&self, fixture: &FeatureFixture) -> bool {
        self.fixtures
            .first()
            .is_some_and(|shown| shown.entity_id == fixture.entity_id)
    }
}
