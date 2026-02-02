use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

/// Helper to run rustjs with arguments and return output
fn run_rustjs(args: &[&str]) -> (String, String, bool) {
    // Get the workspace root by going up from the test file location
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let binary_path = workspace_root.join("target/release/rustjs");

    let output = Command::new(&binary_path)
        .args(args)
        .output()
        .expect(&format!(
            "Failed to run rustjs at {:?}. Make sure you've built with: cargo build --release",
            binary_path
        ));

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let success = output.status.success();

    (stdout, stderr, success)
}

#[test]
fn test_eval_simple_arithmetic() {
    let (stdout, _, success) = run_rustjs(&["-e", "2 + 2"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "4", "2 + 2 should equal 4");
}

#[test]
fn test_eval_string() {
    let (stdout, _, success) = run_rustjs(&["-e", "'Hello, World!'"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "Hello, World!");
}

#[test]
fn test_eval_undefined() {
    let (stdout, _, success) = run_rustjs(&["-e", "undefined"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "undefined");
}

#[test]
fn test_eval_null() {
    let (stdout, _, success) = run_rustjs(&["-e", "null"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "null");
}

#[test]
fn test_eval_boolean_true() {
    let (stdout, _, success) = run_rustjs(&["-e", "true"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "true");
}

#[test]
fn test_eval_boolean_false() {
    let (stdout, _, success) = run_rustjs(&["-e", "false"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "false");
}

#[test]
fn test_eval_number_zero() {
    let (stdout, _, success) = run_rustjs(&["-e", "0"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "0");
}

#[test]
fn test_eval_negative_number() {
    // Note: clap may interpret "-42" as a flag, so we need to use -- to stop argument parsing
    // Or use a different approach like wrapping in parentheses
    let (stdout, _, success) = run_rustjs(&["-e", "(-42)"]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "-42");
}

#[test]
fn test_eval_floating_point() {
    let (stdout, _, success) = run_rustjs(&["-e", "3.14159"]);
    assert!(success, "Command should succeed");
    assert!(
        stdout.trim().starts_with("3.14"),
        "Should be approximately pi"
    );
}

#[test]
fn test_eval_variables() {
    let code = "let x = 10; let y = 20; x + y";
    let (stdout, _, success) = run_rustjs(&["-e", code]);
    assert!(success, "Command should succeed");
    assert_eq!(
        stdout.trim(),
        "30",
        "Variable assignment and addition should work"
    );
}

#[test]
fn test_eval_array_literal() {
    let (stdout, _, success) = run_rustjs(&["-e", "[1, 2, 3]"]);
    assert!(success, "Command should succeed");
    // Array may show as "Array(...)" or the actual values depending on QuickJS
    assert!(
        !stdout.trim().is_empty(),
        "Should return something for array"
    );
}

#[test]
fn test_eval_object_literal() {
    let (stdout, _, success) = run_rustjs(&["-e", "({name: 'test'})"]);
    assert!(success, "Command should succeed");
    assert!(
        !stdout.trim().is_empty(),
        "Should return something for object"
    );
}

#[test]
fn test_eval_complex_expression() {
    let code = "let arr = [1, 2, 3, 4, 5]; arr.reduce((a, b) => a + b, 0)";
    let (stdout, _, success) = run_rustjs(&["-e", code]);
    assert!(success, "Command should succeed");
    assert_eq!(stdout.trim(), "15", "Array reduce should sum to 15");
}

#[test]
fn test_run_file_simple() {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "2 + 2").unwrap();
    let path = file.path().to_str().unwrap();

    let (stdout, _, success) = run_rustjs(&[path]);
    assert!(success, "Should execute file successfully");
    assert_eq!(stdout.trim(), "4");
}

#[test]
fn test_run_file_with_variables() {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "let x = 100;").unwrap();
    writeln!(file, "x * 2").unwrap();
    let path = file.path().to_str().unwrap();

    let (stdout, _, success) = run_rustjs(&[path]);
    assert!(success, "Should execute file successfully");
    assert_eq!(stdout.trim(), "200");
}

#[test]
fn test_run_nonexistent_file() {
    let (stdout, stderr, success) = run_rustjs(&["/nonexistent/file.js"]);
    assert!(!success, "Should fail for non-existent file");
    assert!(
        stderr.contains("Failed to read file") || !stdout.is_empty(),
        "Should show error"
    );
}

#[test]
fn test_syntax_error() {
    let (stdout, stderr, success) = run_rustjs(&["-e", "let x ="]);
    assert!(!success, "Should fail for syntax error");
    assert!(
        !stderr.is_empty() || !stdout.is_empty(),
        "Should show error message"
    );
}

#[test]
fn test_version_flag() {
    let (stdout, _, success) = run_rustjs(&["--version"]);
    assert!(success, "Should succeed");
    assert!(
        stdout.contains("0.1.0") || stdout.contains("rustjs"),
        "Should show version"
    );
}

#[test]
fn test_help_flag() {
    let (stdout, _, success) = run_rustjs(&["--help"]);
    assert!(success, "Should succeed");
    assert!(stdout.contains("rustjs"), "Should show help");
}
