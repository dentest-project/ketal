use crate::business::entities::project_user::ProjectUser;
use crate::feature_changes::{CHANNEL, FeatureChange};
use crate::{
    business::{
        entities::{
            domain_entity::domain_entity_gateway::{DomainEntityGateway, SqlxDomainEntityGateway},
            domain_fixture::domain_fixture_gateway::{
                DomainFixtureGateway, SqlxDomainFixtureGateway,
            },
            feature::{
                Feature, FeatureEvent, FeatureProjectionBuilder, FeatureProjectionContext,
                FeatureStatus,
                events::FeatureEventPayload,
                feature_gateway::{FeatureGateway, FeatureGatewayError, GatewayFuture},
            },
            path::{
                Path,
                path_gateway::{PathGateway, SqlxPathGateway},
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, SqlxProjectGateway},
            },
            step::{
                Step,
                step_gateway::{SqlxStepGateway, StepGateway},
            },
            tag::tag_gateway::{SqlxTagGateway, TagGateway},
        },
        error::{FeatureAlreadyExistsError, UnexpectedError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use serde_json::{Map, Value};
use sqlx::{PgConnection, Row, postgres::PgRow};
use uuid::Uuid;

impl From<sqlx::Error> for FeatureGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return FeatureAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxFeatureGateway;

impl SqlxFeatureGateway {
    pub fn new() -> Self {
        Self
    }

    async fn project_context_of(
        &self,
        folder_id: Uuid,
    ) -> Result<FeatureProjectionContext, FeatureGatewayError> {
        let folder = SqlxPathGateway::new()
            .find_one_by_id(folder_id)
            .await?
            .ok_or(UnexpectedError)?;
        let project = SqlxProjectGateway::new()
            .find_one_by_folder(&folder)
            .await?
            .ok_or(UnexpectedError)?;

        self.context_of(&project).await
    }

    async fn context_of(
        &self,
        project: &Project,
    ) -> Result<FeatureProjectionContext, FeatureGatewayError> {
        Ok(FeatureProjectionContext::of_project(
            SqlxPathGateway::new().find_all_of_project(project).await?,
            SqlxStepGateway::new().find_by_project(project).await?,
            SqlxTagGateway::new().find_by_project(project).await?,
        )
        .with_domain_model(
            SqlxDomainEntityGateway::new()
                .find_by_project(project)
                .await?,
            SqlxDomainFixtureGateway::new()
                .find_by_project(project)
                .await?,
        ))
    }

    async fn projections(
        &self,
        folder_id: Uuid,
        feature_ids: &[Uuid],
    ) -> Result<Vec<Feature>, FeatureGatewayError> {
        if feature_ids.is_empty() {
            return Ok(Vec::new());
        }
        let context = self.project_context_of(folder_id).await?;

        self.replayed(&context, feature_ids).await
    }

    async fn replayed(
        &self,
        context: &FeatureProjectionContext,
        feature_ids: &[Uuid],
    ) -> Result<Vec<Feature>, FeatureGatewayError> {
        let events = {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            find_events(&mut connection, feature_ids).await?
        };

        feature_ids
            .iter()
            .map(|feature_id| {
                let stream: Vec<FeatureEvent> = events
                    .iter()
                    .filter(|event| event.feature_id == *feature_id)
                    .cloned()
                    .collect();

                Ok(FeatureProjectionBuilder::replaying(&stream, context).build()?)
            })
            .collect()
    }
}

impl FeatureGateway for SqlxFeatureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>> {
        Box::pin(async move {
            let folder_id: Option<Uuid> = {
                let connection = current_connection()?;
                let mut connection = connection.lock().await;
                sqlx::query_scalar(
                    "SELECT (payload->>'folderId')::UUID FROM feature_event \
                     WHERE feature_id = $1 ORDER BY id LIMIT 1",
                )
                .bind(id)
                .fetch_optional(&mut **connection)
                .await?
                .flatten()
            };

            match folder_id {
                Some(folder_id) => Ok(self.projections(folder_id, &[id]).await?.pop()),
                None => Ok(None),
            }
        })
    }

    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let feature_ids: Vec<Uuid> = {
                let connection = current_connection()?;
                let mut connection = connection.lock().await;
                sqlx::query_scalar(
                    "SELECT id FROM feature WHERE path_id = $1 ORDER BY LOWER(title), id",
                )
                .bind(folder.id)
                .fetch_all(&mut **connection)
                .await?
            };

            self.projections(folder.id, &feature_ids).await
        })
    }

    fn find_in_folder_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<Feature>> {
        self.find_by_folder(&feature.folder)
    }

    fn find_by_project_of<'a>(
        &'a self,
        member: &'a ProjectUser,
    ) -> GatewayFuture<'a, Vec<Feature>> {
        self.find_by_project(&member.project)
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let context = self.context_of(project).await?;
            let folder_ids = context.folder_ids();
            let feature_ids: Vec<Uuid> = {
                let connection = current_connection()?;
                let mut connection = connection.lock().await;
                sqlx::query_scalar(
                    "SELECT id FROM feature WHERE path_id = ANY($1) ORDER BY LOWER(title), id",
                )
                .bind(&folder_ids)
                .fetch_all(&mut **connection)
                .await?
            };

            self.replayed(&context, &feature_ids).await
        })
    }

    fn find_using_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let rows: Vec<(Uuid, Uuid)> = {
                let connection = current_connection()?;
                let mut connection = connection.lock().await;
                sqlx::query_as(
                    "SELECT feature.id, feature.path_id FROM feature \
                     WHERE feature.path_id IS NOT NULL AND EXISTS ( \
                         SELECT 1 FROM feature_event \
                         WHERE feature_event.feature_id = feature.id \
                         AND jsonb_path_exists( \
                             feature_event.payload, \
                             '$.** ? (@.stepId == $step)', \
                             jsonb_build_object('step', $1::TEXT) \
                         ) \
                     ) \
                     ORDER BY feature.path_id, feature.id",
                )
                .bind(step.id)
                .fetch_all(&mut **connection)
                .await?
            };
            let mut features = Vec::new();
            for folder_id in rows
                .iter()
                .map(|(_, folder_id)| *folder_id)
                .collect::<std::collections::BTreeSet<_>>()
            {
                let feature_ids: Vec<Uuid> = rows
                    .iter()
                    .filter(|(_, path_id)| *path_id == folder_id)
                    .map(|(id, _)| *id)
                    .collect();
                features.extend(self.projections(folder_id, &feature_ids).await?);
            }

            Ok(features)
        })
    }

    fn save<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO feature (id, path_id, title, slug, description, summary, status)
                VALUES ($1, $2, $3, $4, '', '', $5::feature_status)
                ON CONFLICT (id) DO UPDATE SET
                    path_id = EXCLUDED.path_id,
                    title = EXCLUDED.title,
                    slug = EXCLUDED.slug,
                    status = EXCLUDED.status
                "#,
            )
            .bind(feature.id)
            .bind(feature.folder.id)
            .bind(&feature.title)
            .bind(&feature.slug)
            .bind(status_name(feature.status))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn record<'a>(&'a self, event: &'a FeatureEvent) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let Value::Object(mut recorded) =
                serde_json::to_value(&event.payload).map_err(|_| UnexpectedError)?
            else {
                return Err(UnexpectedError.into());
            };
            let name = recorded.remove("event").ok_or(UnexpectedError)?;
            let payload = recorded.remove("payload").ok_or(UnexpectedError)?;
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO feature_event (id, feature_id, user_id, event, payload)
                VALUES ($1, $2, $3, $4, $5)
                "#,
            )
            .bind(event.id)
            .bind(event.feature_id)
            .bind(event.author_id)
            .bind(name.as_str().ok_or(UnexpectedError)?)
            .bind(payload)
            .execute(&mut **connection)
            .await?;
            announce_after_commit(
                &mut connection,
                &FeatureChange {
                    feature_id: event.feature_id,
                    event: event.name()?,
                    author_id: event.author_id,
                },
            )
            .await?;

            Ok(())
        })
    }

    fn find_history_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<FeatureEvent>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;

            find_events(&mut connection, &[feature.id]).await
        })
    }

    fn delete<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            delete_features(&mut connection, &[feature.id]).await?;

            Ok(())
        })
    }
}

pub(crate) async fn delete_features(
    connection: &mut PgConnection,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }

    const PARAMETERS: &str = r#"
        SELECT step_param.id FROM step_param
        INNER JOIN scenario_step ON scenario_step.id = step_param.step_id
        INNER JOIN scenario ON scenario.id = scenario_step.scenario_id
        WHERE scenario.feature_id = ANY($1)
    "#;
    let statements = [
        format!("DELETE FROM inline_step_param WHERE id IN ({PARAMETERS})"),
        format!("DELETE FROM multiline_step_param WHERE id IN ({PARAMETERS})"),
        format!("DELETE FROM table_step_param WHERE id IN ({PARAMETERS})"),
        format!("DELETE FROM step_param WHERE id IN ({PARAMETERS})"),
        "DELETE FROM scenario_step WHERE scenario_id IN \
         (SELECT id FROM scenario WHERE feature_id = ANY($1))"
            .to_owned(),
        "DELETE FROM scenario_tag WHERE scenario_id IN \
         (SELECT id FROM scenario WHERE feature_id = ANY($1))"
            .to_owned(),
        "DELETE FROM scenario WHERE feature_id = ANY($1)".to_owned(),
        "DELETE FROM feature_tag WHERE feature_id = ANY($1)".to_owned(),
        "DELETE FROM issue WHERE feature_id = ANY($1)".to_owned(),
        "DELETE FROM feature_event WHERE feature_id = ANY($1)".to_owned(),
        "DELETE FROM feature WHERE id = ANY($1)".to_owned(),
    ];

    for statement in statements {
        sqlx::query(&statement)
            .bind(ids)
            .execute(&mut *connection)
            .await?;
    }
    for id in ids {
        announce_after_commit(
            connection,
            &FeatureChange {
                feature_id: *id,
                event: FeatureChange::DELETION.to_owned(),
                author_id: None,
            },
        )
        .await?;
    }

    Ok(())
}

async fn announce_after_commit(
    connection: &mut PgConnection,
    change: &FeatureChange,
) -> Result<(), sqlx::Error> {
    let change =
        serde_json::to_string(change).map_err(|error| sqlx::Error::Encode(error.into()))?;
    sqlx::query("SELECT pg_notify($1, $2)")
        .bind(CHANNEL)
        .bind(change)
        .execute(connection)
        .await?;

    Ok(())
}

async fn find_events(
    connection: &mut PgConnection,
    feature_ids: &[Uuid],
) -> Result<Vec<FeatureEvent>, FeatureGatewayError> {
    let rows = sqlx::query(
        "SELECT id, feature_id, user_id, event, payload FROM feature_event \
         WHERE feature_id = ANY($1) ORDER BY id",
    )
    .bind(feature_ids)
    .fetch_all(connection)
    .await?;

    rows.iter().map(event_from_row).collect()
}

fn event_from_row(row: &PgRow) -> Result<FeatureEvent, FeatureGatewayError> {
    let mut recorded = Map::new();
    recorded.insert(
        "event".to_owned(),
        Value::String(row.try_get::<String, _>("event")?),
    );
    recorded.insert("payload".to_owned(), row.try_get::<Value, _>("payload")?);
    let payload: FeatureEventPayload =
        serde_json::from_value(Value::Object(recorded)).map_err(|_| UnexpectedError)?;

    Ok(FeatureEvent {
        id: row.try_get("id")?,
        feature_id: row.try_get("feature_id")?,
        author_id: row.try_get("user_id")?,
        payload,
    })
}

fn status_name(status: FeatureStatus) -> &'static str {
    match status {
        FeatureStatus::Draft => "draft",
        FeatureStatus::ReadyToDev => "ready_to_dev",
        FeatureStatus::Live => "live",
    }
}
