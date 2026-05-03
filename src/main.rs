use clap::{Parser, Subcommand};
use colored::*;
use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebounceEventResult};
use std::fs;
use std::sync::mpsc;
use std::time::Duration;
use anyhow::{Result, anyhow};
use sqllings::models::VerificationResult;
use sqllings::{models, loader, engine, progress};

#[derive(Parser)]
#[command(name = "sqllings")]
#[command(about = "A tool to learn SQL through exercises", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List all exercises and their status
    List,
    /// Verify an exercise
    Verify { name: Option<String> },
    /// Run the exercise's SQL and show output
    Exec { name: Option<String> },
    /// Show a hint for an exercise
    Hint { name: Option<String> },
    /// Reset progress for an exercise or all
    Reset { name: Option<String> },
    /// Watch an exercise and auto-verify on file changes
    Watch { name: Option<String> },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let exercises = loader::find_all_exercises()?;
    let mut progress_data = progress::load_progress();

    match cli.command {
        Some(Commands::List) => {
            println!("{:<30} {:<25} {:<10}", "NAME", "TOPIC", "STATUS");
            println!("{}", "-".repeat(70));
            for ex in &exercises {
                let status = if progress::is_solved(&progress_data, &ex.name) {
                    "✅ Solved".green()
                } else {
                    "❌ Pending".red()
                };
                println!("{:<30} {:<25} {:<10}", ex.name, ex.topic, status);
            }
            print_summary(&exercises, &progress_data);
        }
        Some(Commands::Verify { name }) => {
            let target = match name {
                Some(n) => exercises.iter().find(|e| e.name == n).ok_or_else(|| anyhow!("Exercise not found: {}", n))?,
                None => find_next_unsolved(&exercises, &progress_data).ok_or_else(|| anyhow!("No pending exercises!"))?,
            };

            println!("Verifying {}...", target.name.blue());
            match engine::verify_exercise(target, &target.path)? {
                VerificationResult::Success => {
                    println!("{}", "Success! Exercise solved.".green().bold());
                    progress::mark_as_solved(&mut progress_data, &target.name);
                    progress::save_progress(&progress_data)?;
                }
                VerificationResult::Failure(msg) => {
                    println!("{} {}", "Failure:".red().bold(), msg);
                }
            }
        }
        Some(Commands::Exec { name }) => {
            let target = match name {
                Some(n) => exercises.iter().find(|e| e.name == n).ok_or_else(|| anyhow!("Exercise not found: {}", n))?,
                None => find_next_unsolved(&exercises, &progress_data).ok_or_else(|| anyhow!("No pending exercises!"))?,
            };

            println!("Executing {} against setup database...", target.name.blue());
            match engine::execute_exercise(target, &target.path) {
                Ok(results) => {
                    if results.is_empty() {
                        println!("No rows returned. (This is normal for DML like INSERT/UPDATE/DELETE)");
                    } else {
                        let first = results.first().unwrap().as_object().unwrap();
                        let headers: Vec<String> = first.keys().cloned().collect();
                        
                        for h in &headers {
                            print!("{:<20} ", h.bold().cyan());
                        }
                        println!();
                        println!("{}", "-".repeat(headers.len() * 21));

                        for row in results {
                            let obj = row.as_object().unwrap();
                            for h in &headers {
                                let val = obj.get(h).unwrap();
                                let formatted = match val {
                                    serde_json::Value::Null => "NULL".to_string(),
                                    serde_json::Value::Bool(b) => b.to_string(),
                                    serde_json::Value::Number(n) => n.to_string(),
                                    serde_json::Value::String(s) => s.clone(),
                                    _ => "...".to_string(),
                                };
                                print!("{:<20} ", formatted);
                            }
                            println!();
                        }
                    }
                }
                Err(e) => {
                    println!("{} {}", "SQL error:".red().bold(), e);
                }
            }
        }
        Some(Commands::Hint { name }) => {
            let target = match name {
                Some(n) => exercises.iter().find(|e| e.name == n).ok_or_else(|| anyhow!("Exercise not found: {}", n))?,
                None => find_next_unsolved(&exercises, &progress_data).ok_or_else(|| anyhow!("No pending exercises!"))?,
            };

            let hint_path = target.internal_path.join("hint.txt");
            if hint_path.exists() {
                let hint = fs::read_to_string(hint_path)?;
                println!("Hint for {}:\n{}", target.name.yellow(), hint);
            } else {
                println!("No hint available for this exercise.");
            }
        }
        Some(Commands::Reset { name }) => {
            match name {
                Some(n) => {
                    if progress_data.solved.contains(&n) {
                        progress_data.solved.retain(|x| x != &n);
                        println!("Reset progress for exercise: {}", n.yellow());
                        progress::save_progress(&progress_data)?;
                    } else {
                        println!("Exercise {} was not marked as solved.", n.red());
                    }
                }
                None => {
                    println!("{}", "Error: Please specify the name of the exercise to reset.".red());
                    println!("Usage: ./sqllings reset <NAME>");
                }
            }
        }
        Some(Commands::Watch { name }) => {
            let start_idx = match name {
                Some(n) => exercises.iter().position(|e| e.name == n)
                    .ok_or_else(|| anyhow!("Exercise not found: {}", n))?,
                None => find_next_unsolved_idx(&exercises, &progress_data, 0)
                    .ok_or_else(|| anyhow!("No pending exercises!"))?,
            };
            watch_exercises(&exercises, &mut progress_data, start_idx)?;
        }
        None => {
            print_summary(&exercises, &progress_data);
            if let Some(next) = find_next_unsolved(&exercises, &progress_data) {
                println!("\nNext exercise to solve: {}", next.name.blue().bold());
                println!("Topic: {}", next.topic);
                println!("Path: {}", next.path.display());
            } else {
                println!("\nAll exercises solved.");
            }
        }
    }

    Ok(())
}

fn find_next_unsolved<'a>(exercises: &'a [models::Exercise], progress: &models::Progress) -> Option<&'a models::Exercise> {
    exercises.iter().find(|e| !progress::is_solved(progress, &e.name))
}

fn print_summary(exercises: &[models::Exercise], progress: &models::Progress) {
    let total = exercises.len();
    let solved = progress.solved.len();
    let percentage = if total > 0 { (solved as f32 / total as f32) * 100.0 } else { 0.0 };
    
    println!("\nProgress: {} / {} exercises solved ({:.1}%)", solved, total, percentage);
}

fn find_next_unsolved_idx(exercises: &[models::Exercise], progress: &models::Progress, start: usize) -> Option<usize> {
    exercises[start..]
        .iter()
        .position(|e| !progress::is_solved(progress, &e.name))
        .map(|offset| start + offset)
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn watch_exercises(exercises: &[models::Exercise], progress: &mut models::Progress, start_idx: usize) -> Result<()> {
    let mut current_idx = start_idx;

    loop {
        let exercise = &exercises[current_idx];
        clear_screen();
        println!("{}", "Watching file changes... (Ctrl+C to stop)".blue().bold());
        println!("Exercise: {} ({})", exercise.name.blue().bold(), exercise.topic);
        println!("Path: {}", exercise.path.display());

        let (tx, rx) = mpsc::channel::<DebounceEventResult>();
        let mut debouncer = new_debouncer(Duration::from_millis(500), tx)?;
        debouncer.watcher().watch(&exercise.path, RecursiveMode::NonRecursive)?;

        for result in &rx {
            let events = match result {
                Ok(events) => events,
                Err(e) => {
                    eprintln!("Watch error: {:?}", e);
                    continue;
                }
            };

            if events.is_empty() {
                continue;
            }

            match engine::verify_exercise(exercise, &exercise.path)? {
                VerificationResult::Success => {
                    clear_screen();
                    println!("{}", "✓ Success! Exercise solved.".green().bold());
                    progress::mark_as_solved(progress, &exercise.name);
                    progress::save_progress(progress)?;

                    if let Some(next_idx) = find_next_unsolved_idx(exercises, progress, current_idx + 1) {
                        current_idx = next_idx;
                        break;
                    } else {
                        println!("{}", "All exercises solved!".green().bold());
                        return Ok(());
                    }
                }
                VerificationResult::Failure(msg) => {
                    clear_screen();
                    println!("{} {}", "✗ Failure:".red().bold(), msg);
                    println!("\n{}", "Watching file changes... (Ctrl+C to stop)".blue().bold());
                    println!("Exercise: {} ({})", exercise.name.blue().bold(), exercise.topic);
                    println!("Path: {}", exercise.path.display());
                }
            }
        }
    }
}
