use crate::business::entities::step::Step;
use crate::business::entities::{domain_entity::DomainEntity, domain_fixture::DomainFixture};
use crate::{
    business::{
        entities::{
            feature::Feature,
            organization::{
                Organization,
                organization_gateway::sqlx_organization_gateway::organization_from_row,
            },
            path::{
                Path,
                path_gateway::sqlx_path_gateway::{
                    delete_folders, find_by_ids, save_folder, subtree_ids,
                },
            },
            project::{
                Project, ProjectVisibility,
                project_gateway::{GatewayFuture, ProjectGateway, ProjectGatewayError},
            },
            user::User,
        },
        error::{ProjectAlreadyExistsError, UnexpectedError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{
    PgConnection, Row,
    postgres::PgRow,
    types::chrono::{DateTime, Utc},
};
use std::{collections::HashMap, time::SystemTime};
use uuid::Uuid;

impl From<sqlx::Error> for ProjectGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return ProjectAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_PROJECTS: &str = r#"
    SELECT project.id, project.title, project.slug, project.description,
           project.visibility::text AS visibility, project.root_path_id,
           project.organization_id, project.archived_at,
           organization.id AS related_organization_id,
           organization.name AS related_organization_name,
           organization.slug AS related_organization_slug,
           organization.archived_at AS related_organization_archived_at
    FROM project
    LEFT JOIN organization ON organization.id = project.organization_id
"#;

const ROOT_FOLDER_OF: &str = r#"
    WITH RECURSIVE ancestors AS (
        SELECT id, parent_id FROM path WHERE id = $1
        UNION
        SELECT path.id, path.parent_id FROM path
        INNER JOIN ancestors ON ancestors.parent_id = path.id
    )
"#;

#[derive(Clone, Default)]
pub struct SqlxProjectGateway;

impl SqlxProjectGateway {
    pub fn new() -> Self {
        Self
    }
}

impl ProjectGateway for SqlxProjectGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_PROJECTS} WHERE project.id = $1"))
                .bind(id)
                .fetch_all(&mut **connection)
                .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_slugs<'a>(
        &'a self,
        project_slug: &'a str,
        organization_slug: Option<&'a str>,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS}
                 WHERE project.slug = $1
                   AND (($2::text IS NULL AND project.organization_id IS NULL)
                        OR organization.slug = $2)
                 LIMIT 1"
            ))
            .bind(project_slug)
            .bind(organization_slug)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{ROOT_FOLDER_OF} {SELECT_PROJECTS}
                 WHERE project.root_path_id IN (SELECT id FROM ancestors WHERE parent_id IS NULL)"
            ))
            .bind(folder.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS} WHERE project.id = (SELECT project_id FROM step WHERE id = $1)"
            ))
            .bind(step.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_domain_entity<'a>(
        &'a self,
        entity: &'a DomainEntity,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS} WHERE project.id = (SELECT project_id FROM domain_entity WHERE id = $1)"
            ))
            .bind(entity.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_fixture<'a>(
        &'a self,
        fixture: &'a DomainFixture,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS} WHERE project.id = (SELECT project_id FROM domain_fixture WHERE id = $1)"
            ))
            .bind(fixture.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_feature<'a>(
        &'a self,
        feature: &'a Feature,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "WITH RECURSIVE ancestors AS (
                     SELECT path.id, path.parent_id FROM path
                     WHERE path.id = $1
                     UNION
                     SELECT path.id, path.parent_id FROM path
                     INNER JOIN ancestors ON ancestors.parent_id = path.id
                 )
                 {SELECT_PROJECTS}
                 WHERE project.root_path_id IN (SELECT id FROM ancestors WHERE parent_id IS NULL)"
            ))
            .bind(feature.folder.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(projects_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_user_without_organization<'a>(
        &'a self,
        user: &'a User,
    ) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS}
                 INNER JOIN project_user ON project_user.project_id = project.id
                 WHERE project_user.user_id = $1 AND project.organization_id IS NULL
                 ORDER BY LOWER(project.title), project.id"
            ))
            .bind(user.id)
            .fetch_all(&mut **connection)
            .await?;

            projects_from_rows(&mut connection, &rows).await
        })
    }

    fn find_by_member<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS}
                 INNER JOIN project_user ON project_user.project_id = project.id
                 WHERE project_user.user_id = $1
                 ORDER BY LOWER(project.title), project.id"
            ))
            .bind(user.id)
            .fetch_all(&mut **connection)
            .await?;

            projects_from_rows(&mut connection, &rows).await
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_PROJECTS}
                 WHERE project.organization_id = $1
                 ORDER BY LOWER(project.title), project.id"
            ))
            .bind(organization.id)
            .fetch_all(&mut **connection)
            .await?;

            projects_from_rows(&mut connection, &rows).await
        })
    }

    fn save<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            if let Some(root_path) = &project.root_path {
                save_folder(&mut connection, root_path).await?;
            }
            sqlx::query(
                r#"
                INSERT INTO project (
                    id, title, slug, visibility, root_path_id, organization_id, archived_at,
                    description
                )
                VALUES ($1, $2, $3, $4::project_visibility, $5, $6, $7, $8)
                ON CONFLICT (id) DO UPDATE SET
                    title = EXCLUDED.title,
                    slug = EXCLUDED.slug,
                    visibility = EXCLUDED.visibility,
                    archived_at = EXCLUDED.archived_at,
                    description = EXCLUDED.description
                "#,
            )
            .bind(project.id)
            .bind(&project.title)
            .bind(&project.slug)
            .bind(visibility_name(project.visibility))
            .bind(project.root_path.as_ref().map(|root_path| root_path.id))
            .bind(
                project
                    .organization
                    .as_ref()
                    .map(|organization| organization.id),
            )
            .bind(project.archived_at.map(DateTime::<Utc>::from))
            .bind(&project.description)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            delete_projects(&mut connection, &[project.id]).await
        })
    }
}

pub(crate) async fn delete_projects(
    connection: &mut PgConnection,
    ids: &[Uuid],
) -> Result<(), ProjectGatewayError> {
    if ids.is_empty() {
        return Ok(());
    }

    let root_path_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT root_path_id FROM project WHERE id = ANY($1) AND root_path_id IS NOT NULL",
    )
    .bind(ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut folder_ids = Vec::new();
    for root_path_id in root_path_ids {
        folder_ids.extend(subtree_ids(&mut *connection, root_path_id).await?);
    }
    let feature_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM feature WHERE path_id = ANY($1)")
            .bind(&folder_ids)
            .fetch_all(&mut *connection)
            .await?;
    crate::business::entities::feature::feature_gateway::sqlx_feature_gateway::delete_features(
        &mut *connection,
        &feature_ids,
    )
    .await?;

    for statement in [
        "DELETE FROM inline_step_param WHERE step_part_id IN \
         (SELECT step_part.id FROM step_part INNER JOIN step ON step.id = step_part.step_id \
          WHERE step.project_id = ANY($1))",
        "DELETE FROM step_tag WHERE step_id IN (SELECT id FROM step WHERE project_id = ANY($1))",
        "DELETE FROM step_part WHERE step_id IN (SELECT id FROM step WHERE project_id = ANY($1))",
        "DELETE FROM step WHERE project_id = ANY($1)",
        "DELETE FROM feature_tag WHERE tag_id IN (SELECT id FROM tag WHERE project_id = ANY($1))",
        "DELETE FROM scenario_tag WHERE tag_id IN (SELECT id FROM tag WHERE project_id = ANY($1))",
        "DELETE FROM tag WHERE project_id = ANY($1)",
        "DELETE FROM domain_fixture WHERE project_id = ANY($1)",
        "DELETE FROM domain_entity WHERE project_id = ANY($1)",
        "DELETE FROM project_user WHERE project_id = ANY($1)",
        "DELETE FROM project WHERE id = ANY($1)",
    ] {
        sqlx::query(statement)
            .bind(ids)
            .execute(&mut *connection)
            .await?;
    }

    delete_folders(&mut *connection, &folder_ids).await?;

    Ok(())
}

fn visibility_name(visibility: ProjectVisibility) -> &'static str {
    match visibility {
        ProjectVisibility::Public => "public",
        ProjectVisibility::Internal => "internal",
        ProjectVisibility::Private => "private",
    }
}

async fn projects_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<Project>, ProjectGatewayError> {
    let root_path_ids = rows
        .iter()
        .map(|row| row.try_get::<Option<Uuid>, _>("root_path_id"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let paths = find_by_ids(connection, &root_path_ids).await?;

    rows.iter()
        .map(|row| project_from_row(row, &paths))
        .collect()
}

fn project_from_row(
    row: &PgRow,
    paths: &HashMap<Uuid, Path>,
) -> Result<Project, ProjectGatewayError> {
    let visibility = match row.try_get::<&str, _>("visibility")? {
        "public" => ProjectVisibility::Public,
        "internal" => ProjectVisibility::Internal,
        "private" => ProjectVisibility::Private,
        _ => return Err(UnexpectedError.into()),
    };
    let root_path = row
        .try_get::<Option<Uuid>, _>("root_path_id")?
        .map(|id| paths.get(&id).cloned().ok_or(UnexpectedError))
        .transpose()?;
    let organization = row
        .try_get::<Option<Uuid>, _>("organization_id")?
        .map(|_| organization_from_row(row, "related_organization_"))
        .transpose()?;

    Ok(Project {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        slug: row.try_get("slug")?,
        description: row.try_get("description")?,
        visibility,
        root_path,
        organization,
        archived_at: row
            .try_get::<Option<DateTime<Utc>>, _>("archived_at")?
            .map(SystemTime::from),
    })
}

pub(crate) async fn find_projects_by_ids(
    connection: &mut PgConnection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Project>, ProjectGatewayError> {
    let rows = sqlx::query(&format!("{SELECT_PROJECTS} WHERE project.id = ANY($1)"))
        .bind(ids)
        .fetch_all(&mut *connection)
        .await?;

    Ok(projects_from_rows(connection, &rows)
        .await?
        .into_iter()
        .map(|project| (project.id, project))
        .collect())
}
