use clap::{Parser, Subcommand};
use colored::*;
use std::fs;
use anyhow::{Result, anyhow};
use sqllings::models::VerificationResult;
use sqllings::{models, loader, engine, progress};
use comfy_table::Table;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
    execute,
};
use std::io::stdout;
use std::time::Duration;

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
    /// Continuously watch for file changes and verify
    Watch,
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
                        println!("{}", render_results(&results));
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
        Some(Commands::Watch) => {
            watch_mode(&exercises, progress_data)?;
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

fn render_results(results: &[serde_json::Value]) -> String {
    if results.is_empty() {
        return "No results".to_string();
    }

    let mut table = Table::new();
    table.load_preset(comfy_table::presets::UTF8_FULL);

    let first_row = match results.first().and_then(|v| v.as_object()) {
        Some(obj) => obj,
        None => return "No results (not an object)".to_string(),
    };
    
    let headers: Vec<String> = first_row.keys().cloned().collect();
    table.set_header(&headers);

    for row in results {
        if let Some(obj) = row.as_object() {
            let mut cells = Vec::new();
            for h in &headers {
                let val = obj.get(h).unwrap_or(&serde_json::Value::Null);
                let formatted = match val {
                    serde_json::Value::Null => "NULL".italic().to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::String(s) => s.clone(),
                    _ => "...".to_string(),
                };
                cells.push(formatted);
            }
            table.add_row(cells);
        }
    }

    table.to_string()
}

struct RawModeGuard;
impl RawModeGuard {
    fn new() -> Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}
impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn watch_mode(exercises: &[models::Exercise], mut progress_data: models::Progress) -> Result<()> {
    use notify_debouncer_mini::{new_debouncer, notify::RecursiveMode};
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel();
    let mut debouncer = new_debouncer(Duration::from_millis(500), tx)?;
    debouncer.watcher().watch(std::path::Path::new("exercises"), RecursiveMode::Recursive)?;

    let _guard = RawModeGuard::new()?;
    let mut stdout = stdout();

    let mut first_run = true;

    loop {
        let current = match find_next_unsolved(exercises, &progress_data) {
            Some(ex) => ex,
            None => {
                execute!(stdout, Clear(ClearType::All), crossterm::cursor::MoveTo(0, 0))?;
                println!("{}", "🎉 All exercises solved! Congratulations!".green().bold());
                return Ok(());
            }
        };

        if first_run {
            render_watch_screen(current, None)?;
            first_run = false;
        }

        // Poll for events
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char('h') => {
                            let hint_path = current.internal_path.join("hint.txt");
                            let hint = if hint_path.exists() {
                                fs::read_to_string(hint_path)?
                            } else {
                                "No hint available.".to_string()
                            };
                            render_watch_screen(current, Some(format!("{}\n{}", "Hint:".yellow().bold(), hint)))?;
                        }
                        KeyCode::Char('e') => {
                            match engine::execute_exercise(current, &current.path) {
                                Ok(results) => {
                                    render_watch_screen(current, Some(format!("{}\n{}", "Execution Results:".blue().bold(), render_results(&results))))?;
                                }
                                Err(e) => {
                                    render_watch_screen(current, Some(format!("{} {}", "SQL error:".red().bold(), e)))?;
                                }
                            }
                        }
                        KeyCode::Char('l') => {
                            let mut list = String::new();
                            for ex in exercises {
                                let status = if progress::is_solved(&progress_data, &ex.name) { "✅" } else { "❌" };
                                list.push_str(&format!("{} {:<20} ({})\n", status, ex.name, ex.topic));
                            }
                            render_watch_screen(current, Some(format!("{}\n{}", "Exercises:".magenta().bold(), list)))?;
                        }
                        _ => {}
                    }
                }
            }
        }

        // Check for file changes
        if let Ok(Ok(events)) = rx.try_recv() {
            let mut relevant = false;
            for event in events {
                if event.path.extension().map_or(false, |ext| ext == "sql") {
                    relevant = true;
                    break;
                }
            }

            if relevant {
                execute!(stdout, Clear(ClearType::All), crossterm::cursor::MoveTo(0, 0))?;
                print!("Verifying {}...\r\n", current.name.blue());
                use std::io::Write;
                let _ = stdout.flush();
                
                match engine::verify_exercise(current, &current.path)? {
                    VerificationResult::Success => {
                        print!("{}\r\n", "Success! Exercise solved.".green().bold());
                        let _ = stdout.flush();
                        progress::mark_as_solved(&mut progress_data, &target_name_to_string(&current.name));
                        progress::save_progress(&progress_data)?;
                        std::thread::sleep(Duration::from_secs(1));
                        render_watch_screen(find_next_unsolved(exercises, &progress_data).unwrap_or(current), None)?;
                    }
                    VerificationResult::Failure(msg) => {
                        // Replace \n with \r\n in the failure message
                        let fixed_msg = msg.replace('\n', "\r\n");
                        let feedback = format!("{} {}", "Failure:".red().bold(), fixed_msg);
                        render_watch_screen(current, Some(feedback))?;
                    }
                }
            }
        }
    }
}

fn target_name_to_string(name: &str) -> String {
    name.to_string()
}

fn render_watch_screen(current: &models::Exercise, output: Option<String>) -> Result<()> {
    let mut stdout = stdout();
    execute!(stdout, Clear(ClearType::All), crossterm::cursor::MoveTo(0, 0))?;
    
    print!("{} {}\r\n", "Watching:".blue().bold(), current.name.yellow().bold());
    print!("Topic:    {}\r\n", current.topic);
    print!("File:     {}\r\n", current.path.display());
    print!("{}\r\n", "-".repeat(50));
    print!("{} | {} | {} | {}\r\n", "h: hint".cyan(), "e: exec".blue(), "l: list".magenta(), "q: quit".red());
    print!("{}\r\n", "-".repeat(50));

    if let Some(out) = output {
        // Replace all \n with \r\n in the output to fix formatting in raw mode
        let fixed_out = out.replace('\n', "\r\n");
        print!("\r\n{}\r\n", fixed_out);
    }

    use std::io::Write;
    stdout.flush()?;

    Ok(())
}
