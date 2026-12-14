#![cfg(test)]

use crate::business::{
    entities::{
        organization::Organization,
        user::{
            User,
            user_gateway::{GatewayFuture, UserGateway},
        },
    },
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct InMemoryUserGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryUserGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn find_one_matching(
        &self,
        matches: impl Fn(&User) -> bool + Send,
    ) -> GatewayFuture<'_, Option<User>> {
        let user = self
            .database
            .users
            .rows()
            .map(|users| users.into_values().find(|user| matches(user)));

        Box::pin(async move { Ok(user?) })
    }
}

fn sorted_by_username(mut users: Vec<User>) -> Vec<User> {
    users.sort_by(|left, right| left.username.cmp(&right.username));
    users
}

impl UserGateway for InMemoryUserGateway {
    fn save<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.users.lock()?.insert(user.id, user.clone());

            Ok(())
        })
    }

    fn delete<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .organization_users
                .lock()?
                .retain(|(_, user_id), _| *user_id != user.id);
            self.database
                .project_users
                .lock()?
                .retain(|(_, user_id), _| *user_id != user.id);
            self.database
                .access_tokens
                .lock()?
                .retain(|_, access_token| !access_token.belongs_to(user));
            self.database.users.lock()?.remove(&user.id);

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<User>> {
        self.find_one_matching(move |user| user.id == id)
    }

    fn find_one_by_username<'a>(&'a self, username: &'a str) -> GatewayFuture<'a, Option<User>> {
        let username = username.to_lowercase();

        self.find_one_matching(move |user| user.username.to_lowercase() == username)
    }

    fn find_one_by_email_or_username<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
    ) -> GatewayFuture<'a, Option<User>> {
        let email = email.to_lowercase();
        let username = username.to_lowercase();

        self.find_one_matching(move |user| {
            user.email.to_lowercase() == email || user.username.to_lowercase() == username
        })
    }

    fn find_one_by_email_or_username_excluding_user<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
        excluded_user: &'a User,
    ) -> GatewayFuture<'a, Option<User>> {
        let email = email.to_lowercase();
        let username = username.to_lowercase();
        let excluded_user_id = excluded_user.id;

        self.find_one_matching(move |user| {
            user.id != excluded_user_id
                && (user.email.to_lowercase() == email || user.username.to_lowercase() == username)
        })
    }

    fn find_one_by_reset_password_code<'a>(
        &'a self,
        reset_password_code: &'a str,
    ) -> GatewayFuture<'a, Option<User>> {
        self.find_one_matching(move |user| {
            user.reset_password_code.as_deref() == Some(reset_password_code)
        })
    }

    fn find_by_username_containing<'a>(&'a self, text: &'a str) -> GatewayFuture<'a, Vec<User>> {
        Box::pin(async move {
            let text = text.to_lowercase();
            let users = self
                .database
                .users
                .rows()?
                .into_values()
                .filter(|user| user.username.to_lowercase().contains(&text))
                .collect();

            Ok(sorted_by_username(users))
        })
    }

    fn find_members_of_organization_by_username_containing<'a>(
        &'a self,
        organization: &'a Organization,
        text: &'a str,
    ) -> GatewayFuture<'a, Vec<User>> {
        Box::pin(async move {
            let text = text.to_lowercase();
            let memberships = self.database.organization_users.rows()?;
            let users = self
                .database
                .users
                .rows()?
                .into_values()
                .filter(|user| memberships.contains_key(&(organization.id, user.id)))
                .filter(|user| user.username.to_lowercase().contains(&text))
                .collect();

            Ok(sorted_by_username(users))
        })
    }
}
