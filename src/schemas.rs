use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct AuthCredentials {
    pub username: String,
    pub password: String,
}

impl AuthCredentials {
    pub fn validate(&self) -> Result<(), String> {
        if self.username.len() < 4 || self.username.len() > 20 {
            return Err("username must be 4-20 characters".into());
        }
        if self.password.len() < 8 || self.password.len() > 32 {
            return Err("password must be 8-32 characters".into());
        }
        let re = Regex::new(r"((?=.*\d)|(?=.*\W+))(?![.\n])(?=.*[A-Z])(?=.*[a-z]).*").unwrap();
        if !re.is_match(&self.password) {
            return Err("password too weak".into());
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    #[serde(rename = "accessToken")]
    pub access_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTask {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskStatus {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct TaskFilter {
    pub status: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskResponse {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
}

impl From<crate::models::Task> for TaskResponse {
    fn from(t: crate::models::Task) -> Self {
        TaskResponse {
            id: t.id.to_string(),
            title: t.title,
            description: t.description,
            status: t.status,
        }
    }
}
