//! Version command - show version information

use console::style;

pub async fn execute() {
    println!("{} {}", 
        style("RustJS").cyan().bold(),
        style(env!("CARGO_PKG_VERSION")).green()
    );
    println!("  {}", style("High-performance JavaScript/TypeScript runtime built in Rust").dim());
    println!();
    println!("Engine: {}", style("QuickJS").yellow());
    println!("Version: {}", style("2024-01-13").yellow());
    println!();
    println!("Runtime options:");
    println!("  - TypeScript: {}", style("enabled").green());
    println!("  - ES Modules: {}", style("enabled").green());
    println!("  - Bytecode caching: {}", style("enabled").green());
    println!("  - JIT compilation: {}", style("disabled").dim());
}
