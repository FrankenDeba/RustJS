//! Simple benchmark for RustJS runtime
//!
//! Run with: cargo bench

use std::time::{Duration, Instant};

fn main() {
    println!("RustJS Performance Benchmarks");
    println!("==============================\n");

    // Test 1: Startup time
    println!("1. Startup Time Test");
    let start = Instant::now();
    let rt = rustjs_quickjs::QuickJsRuntime::new().unwrap();
    let startup_time = start.elapsed();
    println!("   Runtime creation: {:?}", startup_time);

    // Test 2: Simple execution
    println!("\n2. Simple Expression Execution");
    let iterations = 1000;
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = rt.execute("2 + 2").unwrap();
    }
    let duration = start.elapsed();
    let avg = duration / iterations;
    println!("   {} iterations in {:?}", iterations, duration);
    println!("   Average per execution: {:?}", avg);
    println!(
        "   Throughput: {:.0} ops/sec",
        iterations as f64 / duration.as_secs_f64()
    );

    // Test 3: Complex execution
    println!("\n3. Complex Expression Execution");
    let iterations = 100;
    let code = "let arr = [1, 2, 3, 4, 5]; arr.reduce((a, b) => a + b, 0)";
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = rt.execute(code).unwrap();
    }
    let duration = start.elapsed();
    let avg = duration / iterations;
    println!("   {} iterations in {:?}", iterations, duration);
    println!("   Average per execution: {:?}", avg);
    println!(
        "   Throughput: {:.0} ops/sec",
        iterations as f64 / duration.as_secs_f64()
    );

    // Test 4: Function calls
    println!("\n4. Function Call Performance");
    let iterations = 1000;
    let code = "function fib(n) { return n < 2 ? n : fib(n-1) + fib(n-2); } fib(10)";
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = rt.execute(code).unwrap();
    }
    let duration = start.elapsed();
    let avg = duration / iterations;
    println!("   {} iterations (fib(10)) in {:?}", iterations, duration);
    println!("   Average per execution: {:?}", avg);

    println!("\n==============================");
    println!("Benchmarks complete!");
}
