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
    List,
    Verify { name: Option<String> },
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
