use clap::{Parser, Subcommand};
use colored::*;
use std::fs;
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let exercises = loader::find_all_exercises()?;
    let mut progress_data = progress::load_progress();

    match cli.command {
        Some(Commands::List) => {
            println!("{:<30} {:<15} {:<10}", "NAME", "TOPIC", "STATUS");
            println!("{}", "-".repeat(55));
            for ex in &exercises {
                let status = if progress::is_solved(&progress_data, &ex.name) {
                    "✅ Solved".green()
                } else {
                    "❌ Pending".red()
                };
                println!("{:<30} {:<15} {:<10}", ex.name, ex.topic, status);
            }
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
                        println!("No rows returned.");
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
        None => {
            if let Some(next) = find_next_unsolved(&exercises, &progress_data) {
                println!("Next exercise to solve: {}", next.name.blue().bold());
                println!("Topic: {}", next.topic);
                println!("Path: {}", next.path.display());
            } else {
                println!("{}", "All exercises solved! 🎉".green().bold());
            }
        }
    }

    Ok(())
}

fn find_next_unsolved<'a>(exercises: &'a [models::Exercise], progress: &models::Progress) -> Option<&'a models::Exercise> {
    exercises.iter().find(|e| !progress::is_solved(progress, &e.name))
}
