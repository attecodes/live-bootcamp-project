use std::collections::HashMap;

use crate::domain::User;

#[derive(Debug, PartialEq)]
pub enum UserStoreError {
    UserAlreadyExists,
    UserNotFound,
    InvalidCredentials,
    UnexpectedError,
}

// Create a new struct called `HashmapUserStore` containing a `users` field
// which stores a `HashMap`` of email `String`s mapped to `User` objects.
// Derive the `Default` trait for `HashmapUserStore`.
#[derive(Default)]
pub struct HashmapUserStore {
    users: HashMap<String, User>,
}

impl HashmapUserStore {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }
    pub fn add_user(&mut self, user: User) -> Result<(), UserStoreError> {
        // Return `UserStoreError::UserAlreadyExists` if the user already exists,
        // otherwise insert the user into the hashmap and return `Ok(())`.
        if self.users.contains_key(user.email()) {
            return Err(UserStoreError::UserAlreadyExists);
        }
        self.users.insert(user.email().to_string(), user);
        Ok(())
    }

    pub fn get_user(&self, email: &str) -> Result<User, UserStoreError> {
        match self.users.get(email) {
            Some(user) => Ok(user.clone()),
            None => Err(UserStoreError::UserNotFound),
        }
    }

    pub fn validate_user(&self, email: String, password: String) -> Result<(), UserStoreError> {
        match self.users.get(&email) {
            Some(user) => {
                if user.password() == password {
                    Ok(())
                } else {
                    Err(UserStoreError::InvalidCredentials)
                }
            }
            None => Err(UserStoreError::UserNotFound),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_add_user() {
        let mut user_store = HashmapUserStore::new();
        let user = User::new(
            "test@example.com".to_string(),
            "password".to_string(),
            false,
        );
        assert!(user_store.add_user(user).is_ok());
        let duplicate_user = User::new(
            "test@example.com".to_string(),
            "password".to_string(),
            false,
        );
        assert!(user_store.add_user(duplicate_user).is_err());
        let another_user = User::new(
            "another@example.com".to_string(),
            "password".to_string(),
            false,
        );
        assert!(user_store.add_user(another_user).is_ok());
    }

    #[tokio::test]
    async fn test_get_user() {
        let mut user_store = HashmapUserStore::new();
        let user = User::new(
            "test@example.com".to_string(),
            "password".to_string(),
            false,
        );
        assert!(user_store.add_user(user).is_ok());
        let retrieved_user = user_store.get_user("test@example.com");
        assert!(retrieved_user.is_ok());
        assert_eq!(retrieved_user.unwrap().email(), "test@example.com");
        let non_existent_user = user_store.get_user("non-existent@example.com");
        assert!(non_existent_user.is_err());
    }

    #[tokio::test]
    async fn test_validate_user() {
        let mut user_store = HashmapUserStore::new();
        let user = User::new(
            "test@example.com".to_string(),
            "password".to_string(),
            false,
        );
        assert!(user_store.add_user(user).is_ok());
        assert!(user_store
            .validate_user("test@example.com".to_string(), "password".to_string())
            .is_ok());
        assert!(user_store
            .validate_user("test@example.com".to_string(), "wrong".to_string())
            .is_err());
        assert!(user_store
            .validate_user(
                "non-existent@example.com".to_string(),
                "password".to_string()
            )
            .is_err());
    }
}
