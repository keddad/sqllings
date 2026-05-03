use clap::{Parser, Subcommand};
use colored::*;
use std::fs;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use anyhow::{Result, anyhow};
use notify::{RecommendedWatcher, RecursiveMode, Watcher, Config as NotifyConfig, Event};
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
    /// Watch an exercise file and auto-verify on save
    Watch { name: Option<String> },
    /// Reset progress for an exercise or all
    Reset { name: Option<String> },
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
        Some(Commands::Watch { name }) => {
            let exercises = loader::find_all_exercises()?;
            let target = match name {
                Some(n) => exercises.iter().find(|e| e.name == n).ok_or_else(|| anyhow!("Exercise not found: {}", n))?.clone(),
                None => find_next_unsolved(&exercises, &progress_data).ok_or_else(|| anyhow!("No pending exercises!"))?.clone(),
            };
            watch_exercise(target, &exercises)?;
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

fn watch_exercise(start_exercise: models::Exercise, all_exercises: &[models::Exercise]) -> Result<()> {
    let (tx, rx) = mpsc::channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let _ = tx.send(event);
            }
        },
        NotifyConfig::default().with_poll_interval(Duration::from_millis(200)),
    )?;

    let mut current = start_exercise;
    let mut progress_data = progress::load_progress();

    loop {
        let watch_dir = current.path.parent().unwrap_or_else(|| std::path::Path::new("."));
        watcher.watch(watch_dir, RecursiveMode::NonRecursive)?;

        println!("\n{} Watching {}", "⟳".cyan(), current.name.blue().bold());
        println!("  Topic: {}", current.topic);
        println!("  Path:  {}", current.path.display());
        println!("\n  Save the file to verify. Press Ctrl+C to exit.");

        let file_name = current.path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        let mut last_fire = Instant::now();

        loop {
            let event = rx.recv_timeout(Duration::from_secs(1));

            match event {
                Ok(ev) => {
                    let is_our_file = ev.paths.iter().any(|p| {
                        p.file_name().map(|f| f.to_string_lossy() == file_name).unwrap_or(false)
                    });

                    if !is_our_file {
                        continue;
                    }

                    if last_fire.elapsed() < Duration::from_millis(300) {
                        continue;
                    }
                    last_fire = Instant::now();

                    print!("\x1B[2J\x1B[H");
                    println!("{} Verifying {}...", "⟳".cyan(), current.name.blue());

                    match engine::verify_exercise(&current, &current.path)? {
                        VerificationResult::Success => {
                            println!("{}", "✓ Success! Exercise solved.".green().bold());
                            progress::mark_as_solved(&mut progress_data, &current.name);
                            progress::save_progress(&progress_data)?;

                            if let Some(next) = find_next_unsolved(all_exercises, &progress_data) {
                                println!("\n{} Advancing to next exercise: {}", "→".cyan(), next.name.blue().bold());
                                let _ = watcher.unwatch(watch_dir);
                                current = next.clone();
                                break;
                            } else {
                                println!("\n{} All exercises solved!", "★".green().bold());
                                return Ok(());
                            }
                        }
                        VerificationResult::Failure(msg) => {
                            println!("{} {}\n", "✗ Failure:".red().bold(), msg);
                            println!("  {} Watching {} — save to retry.", "⟳".cyan(), current.name.blue());
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(anyhow!("File watcher disconnected")),
            }
        }
    }
}
