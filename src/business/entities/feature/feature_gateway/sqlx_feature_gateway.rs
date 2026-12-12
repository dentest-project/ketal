use crate::{
    business::{
        entities::{
            feature::{
                Feature, FeatureStatus,
                feature_gateway::{FeatureGateway, FeatureGatewayError, GatewayFuture},
            },
            path::{Path, path_gateway::sqlx_path_gateway::find_by_ids},
        },
        error::{FeatureAlreadyExistsError, UnexpectedError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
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

const SELECT_FEATURES: &str = r#"
    SELECT id, path_id, title, slug, description, summary, status::text AS status FROM feature
"#;

#[derive(Clone, Default)]
pub struct SqlxFeatureGateway;

impl SqlxFeatureGateway {
    pub fn new() -> Self {
        Self
    }
}

impl FeatureGateway for SqlxFeatureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_FEATURES} WHERE id = $1"))
                .bind(id)
                .fetch_all(&mut **connection)
                .await?;

            Ok(features_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_FEATURES} WHERE path_id = $1 ORDER BY LOWER(title), id"
            ))
            .bind(folder.id)
            .fetch_all(&mut **connection)
            .await?;

            features_from_rows(&mut connection, &rows).await
        })
    }

    fn save<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO feature (id, path_id, title, slug, description, summary, status)
                VALUES ($1, $2, $3, $4, $5, $6, $7::feature_status)
                "#,
            )
            .bind(feature.id)
            .bind(feature.folder.id)
            .bind(&feature.title)
            .bind(&feature.slug)
            .bind(&feature.description)
            .bind(&feature.summary)
            .bind(status_name(feature.status))
            .execute(&mut **connection)
            .await?;

            Ok(())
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
        "DELETE FROM feature WHERE id = ANY($1)".to_owned(),
    ];

    for statement in statements {
        sqlx::query(&statement)
            .bind(ids)
            .execute(&mut *connection)
            .await?;
    }

    Ok(())
}

fn status_name(status: FeatureStatus) -> &'static str {
    match status {
        FeatureStatus::Draft => "draft",
        FeatureStatus::ReadyToDev => "ready_to_dev",
        FeatureStatus::Live => "live",
    }
}

async fn features_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<Feature>, FeatureGatewayError> {
    let folder_ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("path_id"))
        .collect::<Result<Vec<_>, _>>()?;
    let folders = find_by_ids(connection, &folder_ids)
        .await
        .map_err(|_| UnexpectedError)?;

    rows.iter()
        .map(|row| {
            let status = match row.try_get::<&str, _>("status")? {
                "draft" => FeatureStatus::Draft,
                "ready_to_dev" => FeatureStatus::ReadyToDev,
                "live" => FeatureStatus::Live,
                _ => return Err(UnexpectedError.into()),
            };
            let folder = folders
                .get(&row.try_get::<Uuid, _>("path_id")?)
                .cloned()
                .ok_or(UnexpectedError)?;

            Ok(Feature {
                id: row.try_get("id")?,
                folder,
                title: row.try_get("title")?,
                slug: row.try_get("slug")?,
                description: row.try_get("description")?,
                summary: row.try_get("summary")?,
                status,
            })
        })
        .collect()
}
