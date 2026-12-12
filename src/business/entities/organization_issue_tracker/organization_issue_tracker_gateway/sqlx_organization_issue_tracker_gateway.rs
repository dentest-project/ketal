use crate::business::entities::{
    organization::{
        Organization, organization_gateway::sqlx_organization_gateway::organization_from_row,
    },
    organization_issue_tracker::{
        IssueTracker, OrganizationIssueTracker,
        organization_issue_tracker_gateway::{
            GatewayFuture, OrganizationIssueTrackerGateway, OrganizationIssueTrackerGatewayError,
        },
    },
};
use crate::{
    business::error::UnexpectedError,
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{Row, postgres::PgRow};

impl From<sqlx::Error> for OrganizationIssueTrackerGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_TRACKERS: &str = r#"
    SELECT tracker.id, tracker.issue_tracker, tracker.api_url, tracker.user_identifier,
           tracker.access_token,
           organization.id AS organization_id,
           organization.name AS organization_name,
           organization.slug AS organization_slug,
           organization.archived_at AS organization_archived_at
    FROM organization_issue_tracker_configuration AS tracker
    INNER JOIN organization ON organization.id = tracker.organization_id
"#;

#[derive(Clone, Default)]
pub struct SqlxOrganizationIssueTrackerGateway;

impl SqlxOrganizationIssueTrackerGateway {
    pub fn new() -> Self {
        Self
    }
}

impl OrganizationIssueTrackerGateway for SqlxOrganizationIssueTrackerGateway {
    fn find_one_by_organization_and_issue_tracker<'a>(
        &'a self,
        organization: &'a Organization,
        issue_tracker: IssueTracker,
    ) -> GatewayFuture<'a, Option<OrganizationIssueTracker>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(&format!(
                "{SELECT_TRACKERS} WHERE tracker.organization_id = $1 AND tracker.issue_tracker = $2"
            ))
            .bind(organization.id)
            .bind(issue_tracker_name(issue_tracker))
            .fetch_optional(&mut **connection)
            .await?;

            row.as_ref().map(tracker_from_row).transpose()
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<OrganizationIssueTracker>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_TRACKERS} WHERE tracker.organization_id = $1 ORDER BY tracker.issue_tracker"
            ))
            .bind(organization.id)
            .fetch_all(&mut **connection)
            .await?;

            rows.iter().map(tracker_from_row).collect()
        })
    }

    fn save<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO organization_issue_tracker_configuration
                    (id, organization_id, issue_tracker, api_url, user_identifier, access_token)
                VALUES ($1, $2, $3, $4, $5, $6)
                ON CONFLICT (id) DO UPDATE SET
                    api_url = EXCLUDED.api_url,
                    user_identifier = EXCLUDED.user_identifier,
                    access_token = EXCLUDED.access_token
                "#,
            )
            .bind(tracker.id)
            .bind(tracker.organization.id)
            .bind(issue_tracker_name(tracker.issue_tracker))
            .bind(&tracker.api_url)
            .bind(&tracker.user_identifier)
            .bind(&tracker.access_token)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query("DELETE FROM organization_issue_tracker_configuration WHERE id = $1")
                .bind(tracker.id)
                .execute(&mut **connection)
                .await?;

            Ok(())
        })
    }
}

fn issue_tracker_name(issue_tracker: IssueTracker) -> &'static str {
    match issue_tracker {
        IssueTracker::Jira => "jira",
    }
}

fn tracker_from_row(
    row: &PgRow,
) -> Result<OrganizationIssueTracker, OrganizationIssueTrackerGatewayError> {
    let issue_tracker = match row.try_get::<&str, _>("issue_tracker")? {
        "jira" => IssueTracker::Jira,
        _ => return Err(UnexpectedError.into()),
    };

    Ok(OrganizationIssueTracker {
        id: row.try_get("id")?,
        organization: organization_from_row(row, "organization_")?,
        issue_tracker,
        api_url: row.try_get("api_url")?,
        user_identifier: row.try_get("user_identifier")?,
        access_token: row.try_get("access_token")?,
    })
}
