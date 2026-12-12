use crate::{
    business::entities::{
        project::Project,
        tag::{
            Tag,
            tag_gateway::{GatewayFuture, TagGateway, TagGatewayError},
        },
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{Row, postgres::PgRow};

impl From<sqlx::Error> for TagGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxTagGateway;

impl SqlxTagGateway {
    pub fn new() -> Self {
        Self
    }
}

impl TagGateway for SqlxTagGateway {
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Tag>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(
                "SELECT id, name, color FROM tag WHERE project_id = $1 ORDER BY LOWER(name), id",
            )
            .bind(project.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows
                .iter()
                .map(|row| tag_from_row(row, project))
                .collect::<Result<Vec<_>, sqlx::Error>>()?)
        })
    }

    fn save<'a>(&'a self, tag: &'a Tag) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO tag (id, project_id, name, color) VALUES ($1, $2, $3, $4)
                ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, color = EXCLUDED.color
                "#,
            )
            .bind(tag.id)
            .bind(tag.project.id)
            .bind(&tag.name)
            .bind(&tag.color)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }
}

pub(crate) fn tag_from_row(row: &PgRow, project: &Project) -> Result<Tag, sqlx::Error> {
    Ok(Tag {
        id: row.try_get("id")?,
        project: project.clone(),
        name: row.try_get("name")?,
        color: row.try_get("color")?,
    })
}
