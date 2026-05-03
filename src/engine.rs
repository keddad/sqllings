use rusqlite::{Connection, Result as SqlResult, types::Value};
use serde_json::Value as JsonValue;
use std::fs;
use std::path::Path;
use anyhow::Result;
use crate::models::{Exercise, VerificationResult};
use comfy_table::Table;
use colored::*;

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
    
    let mut stmt = match conn.prepare(&user_sql) {
        Ok(s) => s,
        Err(_) => {
            conn.execute_batch(&user_sql)?;
            return Ok(vec![]);
        }
    };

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
    
    if user_sql.trim().is_empty() {
        return Ok(VerificationResult::Failure("The SQL file is empty.".to_string()));
    }

    let expected_path = exercise.internal_path.join("expected.json");
    if expected_path.exists() {
        let mut stmt = match conn.prepare(&user_sql) {
            Ok(s) => s,
            Err(e) => {
                return Ok(VerificationResult::Failure(format!("SQL error: {}.", e)));
            }
        };

        let column_count = stmt.column_count();
        let column_names: Vec<String> = stmt.column_names().into_iter().map(|s| s.to_string()).collect();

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
                "Output mismatch.\n\n{}\n{}\n\n{}\n{}",
                "Expected:".green().bold(),
                render_json_table(&expected_json),
                "Got:".red().bold(),
                render_json_table(&actual_json)
            )));
        }
    } else {
        if let Err(e) = conn.execute_batch(&user_sql) {
            return Ok(VerificationResult::Failure(format!("SQL error: {}.", e)));
        }
    }

    // 4. Verify DML changes with state_check.sql and expected_state.json
    let state_check_path = exercise.internal_path.join("state_check.sql");
    let expected_state_path = exercise.internal_path.join("expected_state.json");

    if state_check_path.exists() && expected_state_path.exists() {
        let state_sql_full = fs::read_to_string(&state_check_path)?;
        
        // Split state_sql by semicolon to support multiple statements
        // We'll run all but the last one as execute_batch, and the last one as a query.
        let mut statements: Vec<&str> = state_sql_full.trim().split(';').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        let last_stmt_str = statements.pop().ok_or_else(|| anyhow::anyhow!("Empty state_check.sql"))?;
        
        for stmt_str in statements {
            conn.execute_batch(stmt_str)?;
        }

        let mut state_stmt = conn.prepare(last_stmt_str)?;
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
                "Database state mismatch after execution.\n\n{}\n{}\n\n{}\n{}",
                "Expected State:".green().bold(),
                render_json_table(&expected_state_json),
                "Got State:".red().bold(),
                render_json_table(&actual_state_json)
            )));
        }
    }

    Ok(VerificationResult::Success)
}

fn render_json_table(results: &[JsonValue]) -> String {
    if results.is_empty() {
        return "No rows".to_string();
    }

    let mut table = Table::new();
    table.load_preset(comfy_table::presets::UTF8_FULL);

    let first_row = match results.first().and_then(|v| v.as_object()) {
        Some(obj) => obj,
        None => return "Error: Not an object".to_string(),
    };
    
    let headers: Vec<String> = first_row.keys().cloned().collect();
    table.set_header(&headers);

    for row in results {
        if let Some(obj) = row.as_object() {
            let mut cells = Vec::new();
            for h in &headers {
                let val = obj.get(h).unwrap_or(&JsonValue::Null);
                let formatted = match val {
                    JsonValue::Null => "NULL".to_string(),
                    JsonValue::Bool(b) => b.to_string(),
                    JsonValue::Number(n) => n.to_string(),
                    JsonValue::String(s) => s.clone(),
                    _ => "...".to_string(),
                };
                cells.push(formatted);
            }
            table.add_row(cells);
        }
    }

    table.to_string()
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
