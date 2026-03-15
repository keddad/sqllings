use sqllings::{loader, engine, models::VerificationResult};

#[test]
fn test_all_exercises_solvable() {
    let exercises = loader::find_all_exercises().expect("Failed to load exercises");
    
    for exercise in exercises {
        let answer_path = exercise.internal_path.join("answer.sql");
        assert!(answer_path.exists(), "Missing answer.sql for exercise: {}", exercise.name);
        
        match engine::verify_exercise(&exercise, &answer_path) {
            Ok(VerificationResult::Success) => {
                // Success!
            }
            Ok(VerificationResult::Failure(msg)) => {
                panic!("Exercise '{}' failed to be solved by its answer.sql:\n{}", exercise.name, msg);
            }
            Err(e) => {
                panic!("Engine error while verifying exercise '{}':\n{}", exercise.name, e);
            }
        }
    }
}
