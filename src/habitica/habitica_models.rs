use reqwest::header;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug)]
pub struct HabiticaClientError {
    pub message: String,
}

impl fmt::Display for HabiticaClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HabiticaClientError: {}", self.message)
    }
}

impl From<reqwest::Error> for HabiticaClientError {
    fn from(err: reqwest::Error) -> Self {
        HabiticaClientError {
            message: err.to_string(),
        }
    }
}

impl From<header::InvalidHeaderValue> for HabiticaClientError {
    fn from(err: header::InvalidHeaderValue) -> Self {
        HabiticaClientError {
            message: err.to_string(),
        }
    }
}

impl From<serde_json::Error> for HabiticaClientError {
    fn from(err: serde_json::Error) -> Self {
        HabiticaClientError {
            message: err.to_string()
        }
    }
}

impl std::error::Error for HabiticaClientError {}

#[derive(Debug, Deserialize)]
pub struct HabiticaResponse<T> {
    pub success: bool,
    pub data: T,
}

#[derive(Debug, Deserialize)]
pub struct HabiticaUser {
    pub id: String,
    #[serde(rename = "auth")]
    pub auth: UserAuth,
    pub stats: UserStats,
}

#[derive(Debug, Deserialize)]
pub struct UserAuth {
    pub local: UserAuthLocal,
}

#[derive(Debug, Deserialize)]
pub struct UserAuthLocal {
    pub username: String,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct UserStats {
    pub hp: f64,
    pub mp: f64,
    pub exp: f64,
    pub gp: f64,
    pub lvl: u32,
    pub class: String,
}


// Tasks
// #[derive(Debug, Deserialize)]
// pub struct HabiticaTasksList {
//     tasks: Vec<HabiticaTask>
// }
// #[derive(Debug, Deserialize)]
// pub struct HabiticaTask {
//     pub text: String, 
//     #[serde(rename = "type")]
//     pub task_type: String
// }

#[derive(Debug, Clone)]
pub enum TaskType {
    Habits,
    Dailys,
    Todos,
    Rewards,
    CompletedTodos,
}

impl TaskType {
    pub fn as_str(&self) -> &str {
        match self {
            TaskType::Habits => "habits",
            TaskType::Dailys => "dailys",
            TaskType::Todos => "todos",
            TaskType::Rewards => "rewards",
            TaskType::CompletedTodos => "completedTodos",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum HabiticaTask {
    Habit { id: String, text: String, value: f64 },
    Daily { id: String, text: String, value: f64, streak: u32, completed: bool },
    Todo  { id: String, text: String, value: f64, completed: bool },
    Reward { id: String, text: String, value: f64 },
}


#[derive(Debug, Serialize, Deserialize)]
pub struct HabiticaTaskCreate {
    text: String,
    #[serde(rename = "type")]
    task_type: String,
    notes: Option<String>,
    priority: Option<f64>,
}

impl HabiticaTaskCreate {
    pub fn new(text: impl Into<String>, task_type: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            task_type: task_type.into(),
            notes: None,
            priority: None,
        }
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    pub fn priority(mut self, priority: f64) -> Self {
        self.priority = Some(priority);
        self
    }
}