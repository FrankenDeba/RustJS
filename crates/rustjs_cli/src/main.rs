use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::process;

/// RustJS - Simple JavaScript runtime
#[derive(Parser)]
#[command(name = "rustjs")]
#[command(about = "Simple JavaScript runtime built in Rust")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Script file to run
    file: Option<String>,

    /// Evaluate code
    #[arg(short = 'e', long = "eval")]
    eval: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a JavaScript file
    Run { file: String },
    /// Start interactive REPL
    Repl,
    /// Evaluate code
    Eval { code: String },
}

fn main() {
    let cli = Cli::parse();

    // Create runtime
    let runtime = match rustjs_core::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Failed to create runtime: {}", e);
            process::exit(1);
        }
    };

    let result = match cli.command {
        Some(Commands::Run { file }) => run_file(&runtime, &file),
        Some(Commands::Repl) => start_repl(&runtime),
        Some(Commands::Eval { code }) => eval_code(&runtime, &code),
        None => {
            if let Some(code) = cli.eval {
                eval_code(&runtime, &code)
            } else if let Some(file) = cli.file {
                run_file(&runtime, &file)
            } else {
                start_repl(&runtime)
            }
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run_file(runtime: &rustjs_core::Runtime, path: &str) -> anyhow::Result<()> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read file '{}': {}", path, e))?;

    let result = runtime.execute(&source)?;
    if result != "undefined" {
        println!("{}", result);
    }
    Ok(())
}

fn eval_code(runtime: &rustjs_core::Runtime, code: &str) -> anyhow::Result<()> {
    let result = runtime.eval(code)?;
    println!("{}", result);
    Ok(())
}

fn start_repl(runtime: &rustjs_core::Runtime) -> anyhow::Result<()> {
    println!("RustJS REPL - Type .exit to quit");
    println!();

    let mut input = String::new();

    loop {
        print!("> ");
        io::stdout().flush()?;

        input.clear();
        io::stdin().read_line(&mut input)?;

        let line = input.trim();

        if line == ".exit" || line == ".quit" {
            break;
        }

        if line == ".help" {
            println!("Commands:");
            println!("  .help  Show this help");
            println!("  .exit  Exit REPL");
            continue;
        }

        if line.is_empty() {
            continue;
        }

        match runtime.eval(line) {
            Ok(result) => {
                if result != "undefined" {
                    println!("{}", result);
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        }
    }

    println!("Goodbye!");
    Ok(())
}
