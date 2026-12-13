use super::{GatewayFuture, PathGateway, PathGatewayError};
use crate::business::entities::{project::Project, project_user::ProjectUser};
use crate::{
    business::{
        entities::{feature::feature_gateway::sqlx_feature_gateway::delete_features, path::Path},
        error::{FolderAlreadyExistsError, UnexpectedError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{PgConnection, Row, postgres::PgRow};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

impl From<sqlx::Error> for PathGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return FolderAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxPathGateway;

impl SqlxPathGateway {
    pub fn new() -> Self {
        Self
    }
}

impl PathGateway for SqlxPathGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Path>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let exists: Option<Uuid> = sqlx::query_scalar("SELECT id FROM path WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut **connection)
                .await?;

            match exists {
                Some(id) => Ok(find_by_ids(&mut connection, &[id]).await?.remove(&id)),
                None => Ok(None),
            }
        })
    }

    fn find_sub_folders<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Path>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let ids: Vec<Uuid> = sqlx::query_scalar(
                "SELECT id FROM path WHERE parent_id = $1 ORDER BY LOWER(path), id",
            )
            .bind(folder.id)
            .fetch_all(&mut **connection)
            .await?;
            let mut folders = find_by_ids(&mut connection, &ids).await?;

            Ok(ids.iter().filter_map(|id| folders.remove(id)).collect())
        })
    }

    fn find_all_of_project_of<'a>(
        &'a self,
        member: &'a ProjectUser,
    ) -> GatewayFuture<'a, Vec<Path>> {
        self.find_all_of_project(&member.project)
    }

    fn find_all_of_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Path>> {
        Box::pin(async move {
            let Some(root_id) = project.root_path.as_ref().map(|root| root.id) else {
                return Ok(Vec::new());
            };
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let ids = subtree_ids(&mut connection, root_id).await?;
            let mut folders = find_by_ids(&mut connection, &ids).await?;

            Ok(ids.iter().filter_map(|id| folders.remove(id)).collect())
        })
    }

    fn save<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            save_folder(&mut connection, folder).await
        })
    }

    fn delete<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let ids = subtree_ids(&mut connection, folder.id).await?;
            delete_folders(&mut connection, &ids).await
        })
    }
}

pub(crate) async fn save_folder(
    connection: &mut PgConnection,
    folder: &Path,
) -> Result<(), PathGatewayError> {
    sqlx::query(
        r#"
        INSERT INTO path (id, parent_id, path, slug, summary)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (id) DO UPDATE SET
            parent_id = EXCLUDED.parent_id,
            path = EXCLUDED.path,
            slug = EXCLUDED.slug
        "#,
    )
    .bind(folder.id)
    .bind(folder.parent.as_ref().map(|parent| parent.id))
    .bind(&folder.path)
    .bind(&folder.slug)
    .bind(&folder.summary)
    .execute(connection)
    .await?;

    Ok(())
}

pub(crate) async fn subtree_ids(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        WITH RECURSIVE subtree AS (
            SELECT id FROM path WHERE id = $1
            UNION
            SELECT path.id FROM path INNER JOIN subtree ON path.parent_id = subtree.id
        )
        SELECT id FROM subtree
        "#,
    )
    .bind(id)
    .fetch_all(connection)
    .await
}

pub(crate) async fn delete_folders(
    connection: &mut PgConnection,
    ids: &[Uuid],
) -> Result<(), PathGatewayError> {
    let feature_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM feature WHERE path_id = ANY($1)")
            .bind(ids)
            .fetch_all(&mut *connection)
            .await?;
    delete_features(&mut *connection, &feature_ids).await?;
    sqlx::query("DELETE FROM path WHERE id = ANY($1)")
        .bind(ids)
        .execute(&mut *connection)
        .await?;

    Ok(())
}

pub(crate) async fn find_by_ids(
    connection: &mut PgConnection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Path>, PathGatewayError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = sqlx::query(
        r#"
        WITH RECURSIVE ancestors AS (
            SELECT id, path, slug, summary, parent_id FROM path WHERE id = ANY($1)
            UNION
            SELECT parent.id, parent.path, parent.slug, parent.summary, parent.parent_id
            FROM path AS parent
            INNER JOIN ancestors ON ancestors.parent_id = parent.id
        )
        SELECT id, path, slug, summary, parent_id FROM ancestors
        "#,
    )
    .bind(ids)
    .fetch_all(connection)
    .await?;
    let rows_by_id = rows
        .iter()
        .map(|row| Ok((row.try_get::<Uuid, _>("id")?, row)))
        .collect::<Result<HashMap<_, _>, sqlx::Error>>()?;

    ids.iter()
        .map(|id| Ok((*id, path_from_rows(*id, &rows_by_id)?)))
        .collect()
}

fn path_from_rows(id: Uuid, rows: &HashMap<Uuid, &PgRow>) -> Result<Path, PathGatewayError> {
    let mut ancestry = Vec::new();
    let mut visited = HashSet::new();
    let mut next_id = Some(id);

    while let Some(id) = next_id {
        if !visited.insert(id) {
            return Err(UnexpectedError.into());
        }
        let row = rows.get(&id).ok_or(UnexpectedError)?;
        ancestry.push(*row);
        next_id = row.try_get("parent_id")?;
    }

    let mut path = None;
    for row in ancestry.into_iter().rev() {
        path = Some(Path {
            id: row.try_get("id")?,
            path: row.try_get("path")?,
            slug: row.try_get("slug")?,
            summary: row.try_get("summary")?,
            parent: path.map(Box::new),
        });
    }
    path.ok_or_else(|| UnexpectedError.into())
}
