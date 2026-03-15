use std::fs;
use anyhow::Result;
use crate::models::Progress;

const PROGRESS_FILE: &str = "progress.json";

pub fn load_progress() -> Progress {
    if let Ok(content) = fs::read_to_string(PROGRESS_FILE) {
        if let Ok(progress) = serde_json::from_str(&content) {
            return progress;
        }
    }
    Progress::default()
}

pub fn save_progress(progress: &Progress) -> Result<()> {
    let content = serde_json::to_string_pretty(progress)?;
    fs::write(PROGRESS_FILE, content)?;
    Ok(())
}

pub fn is_solved(progress: &Progress, exercise_name: &str) -> bool {
    progress.solved.contains(&exercise_name.to_string())
}

pub fn mark_as_solved(progress: &mut Progress, exercise_name: &str) {
    if !is_solved(progress, exercise_name) {
        progress.solved.push(exercise_name.to_string());
    }
}
