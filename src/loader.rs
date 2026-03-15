use std::path::Path;
use glob::glob;
use anyhow::{Result, anyhow};
use crate::models::Exercise;

pub fn find_all_exercises() -> Result<Vec<Exercise>> {
    let mut exercises = Vec::new();
    let exercises_root = Path::new("exercises");

    // Pattern for exercises: exercises/<topic>/<name>.sql
    let pattern = exercises_root.join("**").join("*.sql");
    let pattern_str = pattern.to_str().ok_or_else(|| anyhow!("Invalid path pattern"))?;

    for entry in glob(pattern_str)? {
        let path = entry?;
        if !path.is_file() { continue; }

        let relative = path.strip_prefix(exercises_root)?;
        let components: Vec<_> = relative.components().collect();

        if components.len() != 2 {
            // We expect <topic>/<name>.sql
            continue;
        }

        let topic = components[0].as_os_str().to_str().unwrap().to_string();
        let name_with_ext = components[1].as_os_str().to_str().unwrap();
        let name = name_with_ext.strip_suffix(".sql").unwrap().to_string();

        let internal_path = Path::new("internal-exercises")
            .join(&topic)
            .join(&name);

        exercises.push(Exercise {
            name,
            topic,
            path: path.to_path_buf(),
            internal_path,
        });
    }

    // Sort to ensure a deterministic order (e.g., 01-..., 02-...)
    exercises.sort_by(|a, b| {
        a.topic.cmp(&b.topic).then(a.name.cmp(&b.name))
    });

    Ok(exercises)
}
