//! Eval command - evaluate code from command line

use anyhow::{Context, Result};
use rustjs_core::{Runtime, RuntimeOptions};
use tracing::info;

pub async fn execute(code: String) -> Result<()> {
    info!("Evaluating code: {}", code);
    
    // Create runtime
    let options = RuntimeOptions::default();
    let runtime = Runtime::new(options).await
        .context("Failed to create runtime")?;
    
    // Execute the code
    let result = runtime.execute(&code).await
        .context("Failed to evaluate code")?;
    
    // Print result
    match result {
        rustjs_engine::JsValue::Undefined => {}
        rustjs_engine::JsValue::Null => {}
        _ => {
            println!("{}", result.to_json());
        }
    }
    
    Ok(())
}
