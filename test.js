// Test file for RustJS runtime
// This demonstrates basic JavaScript execution

// Variables and arithmetic
let x = 10;
let y = 20;
let sum = x + y;

// Array operations
let numbers = [1, 2, 3, 4, 5];
let doubled = numbers.map(n => n * 2);
let total = numbers.reduce((a, b) => a + b, 0);

// String concatenation
let greeting = "Hello";
let message = greeting + " from RustJS!";

// Object creation
let person = {
    name: "RustJS",
    version: "0.1.0",
    fast: true
};

// Return value (last expression)
total;
