#![cfg(test)]

use crate::business::{
    entities::{
        project::{Project, project_gateway::in_memory_project_gateway::project_from_record},
        project_user::{
            ProjectPermission, ProjectUser,
            project_user_gateway::{GatewayFuture, ProjectUserGateway, ProjectUserGatewayError},
        },
        user::User,
    },
    error::{UnexpectedError, UserAlreadyPartOfProjectError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct ProjectUserRecord {
    permissions: Vec<ProjectPermission>,
    pull_token: String,
}

pub struct InMemoryProjectUserGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryProjectUserGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn memberships(
        &self,
        matches: impl Fn(Uuid, Uuid) -> bool,
    ) -> Result<Vec<ProjectUser>, ProjectUserGatewayError> {
        self.memberships_matching(|project_id, user_id, _| matches(project_id, user_id))
    }

    fn memberships_matching(
        &self,
        matches: impl Fn(Uuid, Uuid, &ProjectUserRecord) -> bool,
    ) -> Result<Vec<ProjectUser>, ProjectUserGatewayError> {
        let users = self.database.users.rows()?;
        let mut memberships = self
            .database
            .project_users
            .rows()?
            .into_iter()
            .filter(|((project_id, user_id), record)| matches(*project_id, *user_id, record))
            .map(|((project_id, user_id), record)| {
                Ok(ProjectUser {
                    project: project_from_record(&self.database, project_id)
                        .map_err(|_| UnexpectedError)?,
                    user: users.get(&user_id).cloned().ok_or(UnexpectedError)?,
                    permissions: record.permissions,
                    pull_token: record.pull_token,
                })
            })
            .collect::<Result<Vec<_>, ProjectUserGatewayError>>()?;
        memberships.sort_by(|left, right| left.user.username().cmp(right.user.username()));

        Ok(memberships)
    }

    fn record(project_user: &ProjectUser) -> ProjectUserRecord {
        ProjectUserRecord {
            permissions: project_user.permissions.clone(),
            pull_token: project_user.pull_token.clone(),
        }
    }
}

impl ProjectUserGateway for InMemoryProjectUserGateway {
    fn find_one_by_project_and_user<'a>(
        &'a self,
        project: &'a Project,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<ProjectUser>> {
        Box::pin(async move {
            Ok(self
                .memberships(|project_id, user_id| project_id == project.id && user_id == user.id)?
                .into_iter()
                .next())
        })
    }

    fn find_one_by_pull_token<'a>(
        &'a self,
        pull_token: &'a str,
    ) -> GatewayFuture<'a, Option<ProjectUser>> {
        Box::pin(async move {
            Ok(self
                .memberships_matching(|_, _, record| {
                    !record.pull_token.is_empty() && record.pull_token == pull_token
                })?
                .into_iter()
                .next())
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<ProjectUser>> {
        Box::pin(async move { self.memberships(|project_id, _| project_id == project.id) })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<ProjectUser>> {
        Box::pin(async move { self.memberships(|_, user_id| user_id == user.id) })
    }

    fn save<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut project_users = self.database.project_users.lock()?;
            let key = (project_user.project.id, project_user.user.id);

            if project_users.contains_key(&key) {
                return Err(UserAlreadyPartOfProjectError.into());
            }

            project_users.insert(key, Self::record(project_user));
            Ok(())
        })
    }

    fn update<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.project_users.lock()?.insert(
                (project_user.project.id, project_user.user.id),
                Self::record(project_user),
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .project_users
                .lock()?
                .remove(&(project_user.project.id, project_user.user.id));

            Ok(())
        })
    }
}
