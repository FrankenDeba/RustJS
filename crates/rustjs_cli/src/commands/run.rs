//! Run command - execute a JavaScript/TypeScript file

use anyhow::{Context, Result};
use rustjs_core::{Runtime, RuntimeOptions};
use std::time::Instant;
use tracing::info;

pub async fn execute(file: String, _args: Vec<String>) -> Result<()> {
    let start = Instant::now();
    
    // Read the file
    let source = tokio::fs::read_to_string(&file)
        .await
        .with_context(|| format!("Failed to read file: {}", file))?;
    
    info!("Loaded {} in {:?}", file, start.elapsed());
    
    // Create runtime
    let options = RuntimeOptions::default();
    let runtime = Runtime::new(options).await
        .context("Failed to create runtime")?;
    
    info!("Runtime created in {:?}", start.elapsed());
    
    // Execute the script
    let result = runtime.execute(&source).await
        .with_context(|| format!("Failed to execute script: {}", file))?;
    
    let elapsed = start.elapsed();
    info!("Script executed in {:?}", elapsed);
    
    // Print result if not undefined
    match result {
        rustjs_engine::JsValue::Undefined => {}
        rustjs_engine::JsValue::Null => {}
        _ => {
            println!("{}", result.to_json());
        }
    }
    
    // Show stats
    let stats = runtime.stats();
    info!("Scripts executed: {}", stats.scripts_executed);
    
    Ok(())
}
