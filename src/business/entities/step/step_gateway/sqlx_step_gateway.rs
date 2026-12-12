use crate::{
    business::{
        entities::{
            project::{Project, project_gateway::sqlx_project_gateway::find_projects_by_ids},
            step::{
                Step, StepPart,
                step_gateway::{GatewayFuture, StepGateway, StepGatewayError},
            },
            tag::{Tag, tag_gateway::sqlx_tag_gateway::tag_from_row},
        },
        error::UnexpectedError,
    },
    database::{choice_of, text_of},
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{PgConnection, Row, postgres::PgRow, types::Json};
use std::collections::HashMap;
use uuid::Uuid;

impl From<sqlx::Error> for StepGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_STEPS: &str = "SELECT id, project_id, type::text AS type, \
    extra_param_type::text AS extra_param_type, extra_param_template FROM step";

#[derive(Clone, Default)]
pub struct SqlxStepGateway;

impl SqlxStepGateway {
    pub fn new() -> Self {
        Self
    }
}

impl StepGateway for SqlxStepGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Step>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_STEPS} WHERE id = $1"))
                .bind(id)
                .fetch_all(&mut **connection)
                .await?;

            Ok(steps_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Step>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_STEPS} WHERE project_id = $1"))
                .bind(project.id)
                .fetch_all(&mut **connection)
                .await?;
            let mut steps = steps_from_rows(&mut connection, &rows).await?;
            steps.sort_by(Step::compare_for_listing);

            Ok(steps)
        })
    }

    fn find_parts_used_in_scenarios<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Uuid>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;

            Ok(sqlx::query_scalar(
                "SELECT DISTINCT inline_step_param.step_part_id FROM inline_step_param \
                 INNER JOIN step_part ON step_part.id = inline_step_param.step_part_id \
                 WHERE step_part.step_id = $1",
            )
            .bind(step.id)
            .fetch_all(&mut **connection)
            .await?)
        })
    }

    fn save<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                "INSERT INTO step (id, project_id, type, extra_param_type, extra_param_template) \
                 VALUES ($1, $2, $3::step_type, $4::step_extra_param_type, $5) \
                 ON CONFLICT (id) DO UPDATE SET extra_param_template = EXCLUDED.extra_param_template",
            )
            .bind(step.id)
            .bind(step.project.id)
            .bind(text_of(&step.kind)?)
            .bind(text_of(&step.extra_param_type)?)
            .bind(step.extra_param_template.as_ref().map(Json))
            .execute(&mut **connection)
            .await?;
            let part_ids: Vec<Uuid> = step.parts.iter().map(|part| part.id).collect();
            sqlx::query("DELETE FROM step_part WHERE step_id = $1 AND NOT (id = ANY($2))")
                .bind(step.id)
                .bind(&part_ids)
                .execute(&mut **connection)
                .await?;
            for (priority, part) in step.parts.iter().enumerate() {
                sqlx::query(
                    "INSERT INTO step_part \
                     (id, step_id, type, content, priority, strategy, choices, fake_data_type) \
                     VALUES ($1, $2, $3::step_part_type, $4, $5, $6::step_part_strategy, $7, $8) \
                     ON CONFLICT (id) DO UPDATE SET type = EXCLUDED.type, \
                     content = EXCLUDED.content, priority = EXCLUDED.priority, \
                     strategy = EXCLUDED.strategy, choices = EXCLUDED.choices, \
                     fake_data_type = EXCLUDED.fake_data_type",
                )
                .bind(part.id)
                .bind(step.id)
                .bind(text_of(&part.kind)?)
                .bind(&part.content)
                .bind(i32::try_from(priority).map_err(|_| UnexpectedError)?)
                .bind(part.strategy.as_ref().map(text_of).transpose()?)
                .bind(part.choices.as_ref().map(Json))
                .bind(part.fake_data_type.as_ref().map(text_of).transpose()?)
                .execute(&mut **connection)
                .await?;
            }
            sqlx::query("DELETE FROM step_tag WHERE step_id = $1")
                .bind(step.id)
                .execute(&mut **connection)
                .await?;
            for tag in &step.tags {
                sqlx::query("INSERT INTO step_tag (step_id, tag_id) VALUES ($1, $2)")
                    .bind(step.id)
                    .bind(tag.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }

    fn delete<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            const PARAMETERS: &str = "SELECT id FROM step_param WHERE step_id IN (SELECT id FROM scenario_step WHERE step_id = $1)";
            for statement in [
                format!("DELETE FROM inline_step_param WHERE id IN ({PARAMETERS})"),
                format!("DELETE FROM multiline_step_param WHERE id IN ({PARAMETERS})"),
                format!("DELETE FROM table_step_param WHERE id IN ({PARAMETERS})"),
                format!("DELETE FROM step_param WHERE id IN ({PARAMETERS})"),
                "DELETE FROM scenario_step WHERE step_id = $1".to_owned(),
                "DELETE FROM step_tag WHERE step_id = $1".to_owned(),
                "DELETE FROM step_part WHERE step_id = $1".to_owned(),
                "DELETE FROM step WHERE id = $1".to_owned(),
            ] {
                sqlx::query(&statement)
                    .bind(step.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }
}

async fn steps_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<Step>, StepGatewayError> {
    let ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let project_ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("project_id"))
        .collect::<Result<Vec<_>, _>>()?;
    let projects = find_projects_by_ids(connection, &project_ids)
        .await
        .map_err(|_| UnexpectedError)?;
    let mut parts = parts_of(connection, &ids).await?;
    let mut tags = tags_of(connection, &ids, &projects).await?;

    rows.iter()
        .map(|row| {
            let id: Uuid = row.try_get("id")?;
            let template: Option<Json<_>> = row.try_get("extra_param_template")?;

            Ok(Step {
                id,
                project: projects
                    .get(&row.try_get::<Uuid, _>("project_id")?)
                    .cloned()
                    .ok_or(UnexpectedError)?,
                kind: choice_of(row.try_get("type")?)?,
                extra_param_type: choice_of(row.try_get("extra_param_type")?)?,
                extra_param_template: template.map(|template| template.0),
                parts: parts.remove(&id).unwrap_or_default(),
                tags: tags.remove(&id).unwrap_or_default(),
            })
        })
        .collect()
}

async fn parts_of(
    connection: &mut PgConnection,
    step_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<StepPart>>, StepGatewayError> {
    let rows = sqlx::query(
        "SELECT id, step_id, type::text AS type, content, strategy::text AS strategy, \
         choices, fake_data_type FROM step_part WHERE step_id = ANY($1) ORDER BY priority, id",
    )
    .bind(step_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut parts: HashMap<Uuid, Vec<StepPart>> = HashMap::new();
    for row in &rows {
        let choices: Option<Json<Vec<String>>> = row.try_get("choices")?;
        parts
            .entry(row.try_get("step_id")?)
            .or_default()
            .push(StepPart {
                id: row.try_get("id")?,
                kind: choice_of(row.try_get("type")?)?,
                content: row.try_get("content")?,
                strategy: row
                    .try_get::<Option<String>, _>("strategy")?
                    .map(choice_of)
                    .transpose()?,
                choices: choices.map(|choices| choices.0),
                fake_data_type: row
                    .try_get::<Option<String>, _>("fake_data_type")?
                    .map(choice_of)
                    .transpose()?,
            });
    }

    Ok(parts)
}

async fn tags_of(
    connection: &mut PgConnection,
    step_ids: &[Uuid],
    projects: &HashMap<Uuid, Project>,
) -> Result<HashMap<Uuid, Vec<Tag>>, StepGatewayError> {
    let rows = sqlx::query(
        "SELECT tag.id, tag.project_id, tag.name, tag.color, step_tag.step_id FROM tag \
         INNER JOIN step_tag ON step_tag.tag_id = tag.id \
         WHERE step_tag.step_id = ANY($1) ORDER BY LOWER(tag.name), tag.id",
    )
    .bind(step_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut tags: HashMap<Uuid, Vec<Tag>> = HashMap::new();
    for row in &rows {
        let project = projects
            .get(&row.try_get::<Uuid, _>("project_id")?)
            .ok_or(UnexpectedError)?;
        tags.entry(row.try_get("step_id")?)
            .or_default()
            .push(tag_from_row(row, project)?);
    }

    Ok(tags)
}
