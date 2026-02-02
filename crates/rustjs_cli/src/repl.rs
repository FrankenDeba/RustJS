//! Interactive REPL (Read-Eval-Print Loop)

use anyhow::{Context, Result};
use console::style;
use rustjs_core::{Runtime, RuntimeOptions};
use std::io::{self, Write};
use tracing::info;

pub async fn start() -> Result<()> {
    println!("{} {}", 
        style("RustJS").cyan().bold(),
        style("REPL").green()
    );
    println!("{}", style("Type '.help' for more information").dim());
    println!();
    
    // Create runtime
    let options = RuntimeOptions::default();
    let runtime = Runtime::new(options).await
        .context("Failed to create runtime")?;
    
    info!("REPL started");
    
    let mut input = String::new();
    let mut multiline = false;
    let mut buffer = String::new();
    
    loop {
        // Print prompt
        if multiline {
            print!("{} ", style("...").dim());
        } else {
            print!("{} ", style(">").green());
        }
        io::stdout().flush()?;
        
        // Read input
        input.clear();
        io::stdin().read_line(&mut input)?;
        let line = input.trim();
        
        // Handle special commands
        if !multiline && line.starts_with('.') {
            match handle_command(line) {
                CommandResult::Continue => continue,
                CommandResult::Exit => {
                    println!("{}", style("Goodbye!").dim());
                    break;
                }
            }
        }
        
        // Accumulate multiline input
        if multiline {
            buffer.push_str(line);
            if line.is_empty() || line.ends_with('}') || line.ends_with(')') {
                multiline = false;
            } else {
                buffer.push('\n');
                continue;
            }
        } else {
            buffer = line.to_string();
            // Check for incomplete input (basic heuristic)
            if line.ends_with('{') || line.ends_with('(') || line.ends_with('=') {
                multiline = true;
                buffer.push('\n');
                continue;
            }
        }
        
        // Execute the code
        match runtime.execute(&buffer).await {
            Ok(result) => {
                match result {
                    rustjs_engine::JsValue::Undefined => {}
                    rustjs_engine::JsValue::Null => {}
                    _ => {
                        println!("{}", style(result.to_json()).cyan());
                    }
                }
            }
            Err(e) => {
                eprintln!("{} {}", style("Error:").red().bold(), e);
            }
        }
        
        buffer.clear();
    }
    
    Ok(())
}

enum CommandResult {
    Continue,
    Exit,
}

fn handle_command(cmd: &str) -> CommandResult {
    match cmd {
        ".help" => {
            println!("{}", style("Commands:").bold());
            println!("  .help    Show this help message");
            println!("  .clear   Clear the screen");
            println!("  .exit    Exit the REPL");
            println!("  .stats   Show runtime statistics");
        }
        ".clear" => {
            // Clear screen (platform-specific)
            print!("\x1B[2J\x1B[1;1H");
        }
        ".exit" | ".quit" => {
            return CommandResult::Exit;
        }
        ".stats" => {
            println!("{}", style("Runtime statistics:").bold());
            println!("  Memory: (not yet implemented)");
        }
        _ => {
            eprintln!("{} Unknown command: {}", style("Error:").red(), cmd);
        }
    }
    
    CommandResult::Continue
}
