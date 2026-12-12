#![cfg(test)]

use crate::business::entities::{domain_entity::DomainEntity, domain_fixture::DomainFixture};

use crate::business::entities::step::Step;
use crate::business::{
    entities::{
        feature::Feature,
        organization::Organization,
        path::{
            Path,
            path_gateway::in_memory_path_gateway::{
                delete_path_records, path_from_records, root_id_of, save_path_record, subtree_ids,
            },
        },
        project::{
            Project, ProjectVisibility,
            project_gateway::{GatewayFuture, ProjectGateway, ProjectGatewayError},
        },
        user::User,
    },
    error::{GatewayError, ProjectAlreadyExistsError, UnexpectedError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct ProjectRecord {
    title: String,
    slug: String,
    visibility: ProjectVisibility,
    pub(crate) root_path_id: Option<Uuid>,
    pub(crate) organization_id: Option<Uuid>,
    archived_at: Option<SystemTime>,
}

pub(crate) fn delete_project_records(
    database: &InMemoryDatabase,
    project_ids: &[Uuid],
) -> Result<(), GatewayError> {
    let projects = database.projects.rows()?;
    let paths = database.paths.rows()?;
    let folder_ids: Vec<Uuid> = project_ids
        .iter()
        .filter_map(|id| projects.get(id)?.root_path_id)
        .flat_map(|root_id| subtree_ids(root_id, &paths))
        .collect();

    database
        .project_users
        .lock()?
        .retain(|(project_id, _), _| !project_ids.contains(project_id));
    database
        .tags
        .lock()?
        .retain(|_, tag| !project_ids.contains(&tag.project_id));
    database
        .steps
        .lock()?
        .retain(|_, step| !project_ids.contains(&step.project_id));
    database
        .domain_fixtures
        .lock()?
        .retain(|_, fixture| !project_ids.contains(&fixture.project_id));
    database
        .domain_entities
        .lock()?
        .retain(|_, entity| !project_ids.contains(&entity.project_id));
    database
        .projects
        .lock()?
        .retain(|id, _| !project_ids.contains(id));
    delete_path_records(database, &folder_ids)
}

pub(crate) fn project_from_record(
    database: &InMemoryDatabase,
    id: Uuid,
) -> Result<Project, ProjectGatewayError> {
    let record = database
        .projects
        .rows()?
        .remove(&id)
        .ok_or(UnexpectedError)?;
    let paths = database.paths.rows()?;
    let organizations = database.organizations.rows()?;

    Ok(Project {
        id,
        title: record.title,
        slug: record.slug,
        visibility: record.visibility,
        root_path: record
            .root_path_id
            .map(|root_path_id| path_from_records(root_path_id, &paths))
            .transpose()?,
        organization: record
            .organization_id
            .map(|organization_id| {
                organizations
                    .get(&organization_id)
                    .cloned()
                    .ok_or(UnexpectedError)
            })
            .transpose()?,
        archived_at: record.archived_at,
    })
}

pub struct InMemoryProjectGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryProjectGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn projects(
        &self,
        matches: impl Fn(&Uuid, &ProjectRecord) -> bool,
    ) -> Result<Vec<Project>, ProjectGatewayError> {
        let mut projects = self
            .database
            .projects
            .rows()?
            .into_iter()
            .filter(|(id, record)| matches(id, record))
            .map(|(id, _)| project_from_record(&self.database, id))
            .collect::<Result<Vec<_>, _>>()?;
        projects.sort_by_key(|project| project.title.to_lowercase());

        Ok(projects)
    }

    fn project_with_root_folder(
        &self,
        folder_id: Uuid,
    ) -> Result<Option<Project>, ProjectGatewayError> {
        let paths = self.database.paths.rows()?;
        let Some(root_id) = root_id_of(folder_id, &paths) else {
            return Ok(None);
        };

        Ok(self
            .projects(|_, record| record.root_path_id == Some(root_id))?
            .into_iter()
            .next())
    }
}

impl ProjectGateway for InMemoryProjectGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Project>> {
        Box::pin(async move {
            Ok(self
                .projects(|project_id, _| *project_id == id)?
                .into_iter()
                .next())
        })
    }

    fn find_one_by_slugs<'a>(
        &'a self,
        project_slug: &'a str,
        organization_slug: Option<&'a str>,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let organization_id = match organization_slug {
                Some(organization_slug) => {
                    let organization = self
                        .database
                        .organizations
                        .rows()?
                        .into_values()
                        .find(|organization| organization.slug() == organization_slug);
                    match organization {
                        Some(organization) => Some(organization.id),
                        None => return Ok(None),
                    }
                }
                None => None,
            };

            Ok(self
                .projects(|_, record| {
                    record.slug == project_slug && record.organization_id == organization_id
                })?
                .into_iter()
                .next())
        })
    }

    fn find_one_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move { self.project_with_root_folder(folder.id) })
    }

    fn find_one_by_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            self.database
                .steps
                .rows()?
                .remove(&step.id)
                .map(|record| project_from_record(&self.database, record.project_id))
                .transpose()
        })
    }

    fn find_one_by_domain_entity<'a>(
        &'a self,
        entity: &'a DomainEntity,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            self.database
                .domain_entities
                .rows()?
                .remove(&entity.id)
                .map(|record| project_from_record(&self.database, record.project_id))
                .transpose()
        })
    }

    fn find_one_by_fixture<'a>(
        &'a self,
        fixture: &'a DomainFixture,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            self.database
                .domain_fixtures
                .rows()?
                .remove(&fixture.id)
                .map(|record| project_from_record(&self.database, record.project_id))
                .transpose()
        })
    }

    fn find_one_by_feature<'a>(
        &'a self,
        feature: &'a Feature,
    ) -> GatewayFuture<'a, Option<Project>> {
        Box::pin(async move {
            let folder_id = self
                .database
                .features
                .rows()?
                .remove(&feature.id)
                .map(|record| record.path_id);

            match folder_id {
                Some(folder_id) => self.project_with_root_folder(folder_id),
                None => Ok(None),
            }
        })
    }

    fn find_by_user_without_organization<'a>(
        &'a self,
        user: &'a User,
    ) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            let memberships = self.database.project_users.rows()?;

            self.projects(|id, record| {
                record.organization_id.is_none() && memberships.contains_key(&(*id, user.id))
            })
        })
    }

    fn find_by_member<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            let memberships = self.database.project_users.rows()?;

            self.projects(|id, _| memberships.contains_key(&(*id, user.id)))
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<Project>> {
        Box::pin(async move {
            self.projects(|_, record| record.organization_id == Some(organization.id))
        })
    }

    fn save<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let organization_id = project
                .organization
                .as_ref()
                .map(|organization| organization.id);
            if self.database.projects.rows()?.iter().any(|(id, record)| {
                *id != project.id
                    && record.organization_id == organization_id
                    && record.slug == project.slug
            }) {
                return Err(ProjectAlreadyExistsError.into());
            }

            if let Some(root_path) = &project.root_path {
                save_path_record(&self.database, root_path)?;
            }
            self.database.projects.lock()?.insert(
                project.id,
                ProjectRecord {
                    title: project.title.clone(),
                    slug: project.slug.clone(),
                    visibility: project.visibility,
                    root_path_id: project.root_path.as_ref().map(|root_path| root_path.id),
                    organization_id,
                    archived_at: project.archived_at,
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            delete_project_records(&self.database, &[project.id])?;

            Ok(())
        })
    }
}
