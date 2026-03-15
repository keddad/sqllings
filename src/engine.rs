use rusqlite::{Connection, Result as SqlResult, types::Value};
use serde_json::Value as JsonValue;
use std::fs;
use std::path::Path;
use anyhow::Result;
use crate::models::{Exercise, VerificationResult};

pub fn execute_exercise(exercise: &Exercise, sql_to_run: &Path) -> Result<Vec<JsonValue>> {
    let conn = Connection::open_in_memory()?;

    // 1. Run Topic-level setup.sql if exists
    let topic_setup = Path::new("internal-exercises")
        .join(&exercise.topic)
        .join("setup.sql");
    if topic_setup.exists() {
        let sql = fs::read_to_string(&topic_setup)?;
        conn.execute_batch(&sql)?;
    }

    // 2. Run Exercise-level setup.sql if exists
    let exercise_setup = exercise.internal_path.join("setup.sql");
    if exercise_setup.exists() {
        let sql = fs::read_to_string(&exercise_setup)?;
        conn.execute_batch(&sql)?;
    }

    // 3. Run the SQL file
    let user_sql = fs::read_to_string(sql_to_run)?;
    let mut stmt = conn.prepare(&user_sql)?;

    let column_count = stmt.column_count();
    let column_names: Vec<String> = stmt.column_names().into_iter().map(|s| s.to_string()).collect();

    let rows = stmt.query_map([], |row| {
        let mut map = serde_json::Map::new();
        for i in 0..column_count {
            let name = &column_names[i];
            let val: Value = row.get(i)?;
            let json_val = match val {
                Value::Null => JsonValue::Null,
                Value::Integer(i) => JsonValue::Number(i.into()),
                Value::Real(f) => JsonValue::Number(serde_json::Number::from_f64(f).unwrap()),
                Value::Text(t) => JsonValue::String(t),
                Value::Blob(b) => JsonValue::String(format!("BLOB({})", b.len())),
            };
            map.insert(name.clone(), json_val);
        }
        Ok(JsonValue::Object(map))
    })?;

    let results: Vec<JsonValue> = rows.collect::<SqlResult<Vec<_>>>()?;
    Ok(results)
}

pub fn verify_exercise(exercise: &Exercise, sql_to_run: &Path) -> Result<VerificationResult> {
    let conn = Connection::open_in_memory()?;

    // 1. Run Topic-level setup.sql if exists
    let topic_setup = Path::new("internal-exercises")
        .join(&exercise.topic)
        .join("setup.sql");
    if topic_setup.exists() {
        let sql = fs::read_to_string(&topic_setup)?;
        conn.execute_batch(&sql)?;
    }

    // 2. Run Exercise-level setup.sql if exists
    let exercise_setup = exercise.internal_path.join("setup.sql");
    if exercise_setup.exists() {
        let sql = fs::read_to_string(&exercise_setup)?;
        conn.execute_batch(&sql)?;
    }

    // 3. Run the SQL file (user's or answer.sql)
    let user_sql = fs::read_to_string(sql_to_run)?;
    
    // Check if the SQL is empty or just whitespace/comments
    if user_sql.trim().is_empty() {
        return Ok(VerificationResult::Failure("The SQL file is empty.".to_string()));
    }

    // We execute it and catch errors
    let mut stmt = match conn.prepare(&user_sql) {
        Ok(s) => s,
        Err(e) => {
            return Ok(VerificationResult::Failure(format!("SQL error: {}. Did you forget to write the query?", e)));
        }
    };

    let column_count = stmt.column_count();
    let column_names: Vec<String> = stmt.column_names().into_iter().map(|s| s.to_string()).collect();

    // Check if we have expected.json
    let expected_path = exercise.internal_path.join("expected.json");
    if expected_path.exists() {
        if column_count == 0 {
            return Ok(VerificationResult::Failure("The query did not return any columns. Did you write a SELECT statement?".to_string()));
        }

        let rows = stmt.query_map([], |row| {
            let mut map = serde_json::Map::new();
            for i in 0..column_count {
                let name = &column_names[i];
                let val: Value = row.get(i)?;
                let json_val = match val {
                    Value::Null => JsonValue::Null,
                    Value::Integer(i) => JsonValue::Number(i.into()),
                    Value::Real(f) => JsonValue::Number(serde_json::Number::from_f64(f).unwrap()),
                    Value::Text(t) => JsonValue::String(t),
                    Value::Blob(b) => JsonValue::String(format!("BLOB({})", b.len())),
                };
                map.insert(name.clone(), json_val);
            }
            Ok(JsonValue::Object(map))
        })?;

        let actual_json: Vec<JsonValue> = rows.collect::<SqlResult<Vec<_>>>()?;
        let expected_json_str = fs::read_to_string(&expected_path)?;
        let expected_json: Vec<JsonValue> = serde_json::from_str(&expected_json_str)?;

        if !json_equal(&actual_json, &expected_json) {
            return Ok(VerificationResult::Failure(format!(
                "Output mismatch.\nExpected: {}\nGot: {}",
                serde_json::to_string_pretty(&expected_json)?,
                serde_json::to_string_pretty(&actual_json)?
            )));
        }
    } else {
        // If no expected.json, just execute (maybe it's an INSERT/UPDATE)
        stmt.finalize()?; // We need to drop the statement to let other scripts run
        conn.execute_batch(&user_sql)?;
    }

    // 4. Verify DML changes with state_check.sql and expected_state.json
    let state_check_path = exercise.internal_path.join("state_check.sql");
    let expected_state_path = exercise.internal_path.join("expected_state.json");

    if state_check_path.exists() && expected_state_path.exists() {
        let state_sql = fs::read_to_string(&state_check_path)?;
        let mut state_stmt = conn.prepare(&state_sql)?;
        let state_column_count = state_stmt.column_count();
        let state_column_names: Vec<String> = state_stmt.column_names().into_iter().map(|s| s.to_string()).collect();

        let state_rows = state_stmt.query_map([], |row| {
            let mut map = serde_json::Map::new();
            for i in 0..state_column_count {
                let name = &state_column_names[i];
                let val: Value = row.get(i)?;
                let json_val = match val {
                    Value::Null => JsonValue::Null,
                    Value::Integer(i) => JsonValue::Number(i.into()),
                    Value::Real(f) => JsonValue::Number(serde_json::Number::from_f64(f).unwrap()),
                    Value::Text(t) => JsonValue::String(t),
                    Value::Blob(_) => JsonValue::String("BLOB".to_string()),
                };
                map.insert(name.clone(), json_val);
            }
            Ok(JsonValue::Object(map))
        })?;

        let actual_state_json: Vec<JsonValue> = state_rows.collect::<SqlResult<Vec<_>>>()?;
        let expected_state_json_str = fs::read_to_string(&expected_state_path)?;
        let expected_state_json: Vec<JsonValue> = serde_json::from_str(&expected_state_json_str)?;

        if !json_equal(&actual_state_json, &expected_state_json) {
            return Ok(VerificationResult::Failure(format!(
                "Database state mismatch after execution.\nExpected: {}\nGot: {}",
                serde_json::to_string_pretty(&expected_state_json)?,
                serde_json::to_string_pretty(&actual_state_json)?
            )));
        }
    }

    Ok(VerificationResult::Success)
}

fn json_equal(a: &impl serde::Serialize, b: &impl serde::Serialize) -> bool {
    let a_val = serde_json::to_value(a).unwrap();
    let b_val = serde_json::to_value(b).unwrap();
    fuzzy_cmp(&a_val, &b_val)
}

fn fuzzy_cmp(a: &JsonValue, b: &JsonValue) -> bool {
    match (a, b) {
        (JsonValue::Number(an), JsonValue::Number(bn)) => {
            if let (Some(af), Some(bf)) = (an.as_f64(), bn.as_f64()) {
                (af - bf).abs() < 1e-9
            } else {
                an == bn
            }
        }
        (JsonValue::Array(av), JsonValue::Array(bv)) => {
            av.len() == bv.len() && av.iter().zip(bv.iter()).all(|(ai, bi)| fuzzy_cmp(ai, bi))
        }
        (JsonValue::Object(am), JsonValue::Object(bm)) => {
            am.len() == bm.len() && am.iter().all(|(ak, av)| bm.get(ak).map_or(false, |bv| fuzzy_cmp(av, bv)))
        }
        _ => a == b,
    }
}
