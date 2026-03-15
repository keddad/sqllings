use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub name: String,
    pub topic: String,
    pub path: PathBuf,
    pub internal_path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Progress {
    pub solved: Vec<String>, // Stores exercise names or unique IDs
}

#[derive(Debug)]
pub enum VerificationResult {
    Success,
    Failure(String),
}
