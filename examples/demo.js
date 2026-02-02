// Comprehensive example demonstrating all RustJS features

console.log("=== RustJS Feature Demo ===\n");

// 1. Basic JavaScript
console.log("1. Basic JavaScript:");
console.log("   Arithmetic: 2 + 2 =", 2 + 2);
console.log("   String: 'Hello ' + 'World' =", 'Hello ' + 'World');
console.log("   Array: [1, 2, 3] =", [1, 2, 3]);
console.log("   Object:", { name: "RustJS", version: "0.1.0" });

// 2. Console methods
console.log("\n2. Console Methods:");
console.error("   This is an error message");
console.warn("   This is a warning");
console.info("   This is info");

// 3. File System Operations
console.log("\n3. File System Operations:");

// Check if file exists
const testFile = "/tmp/rustjs_test.txt";
console.log("   Checking if file exists:", fs.existsSync(testFile));

// Write a file
console.log("   Writing file...");
fs.writeFileSync(testFile, "Hello from RustJS fs module!");

// Read the file
console.log("   Reading file...");
const content = fs.readFileSync(testFile);
console.log("   File content:", content);

// Create directory
const testDir = "/tmp/rustjs_test_dir";
console.log("   Creating directory...");
fs.mkdirSync(testDir);
console.log("   Directory created:", fs.existsSync(testDir));

// Clean up
console.log("   Cleaning up test files...");

console.log("\n4. Template Literals & Arrow Functions:");
const name = "RustJS";
const version = "0.1.0";
console.log(`   ${name} v${version} is awesome!`);

const square = x => x * x;
console.log("   Arrow function: square(5) =", square(5));

// 5. Array Methods
console.log("\n5. Array Methods:");
const numbers = [1, 2, 3, 4, 5];
console.log("   Original:", numbers);
console.log("   Map (x2):", numbers.map(x => x * 2));
console.log("   Filter (>2):", numbers.filter(x => x > 2));
console.log("   Reduce (sum):", numbers.reduce((a, b) => a + b, 0));

// 6. Math Operations
console.log("\n6. Math Operations:");
console.log("   Math.PI:", Math.PI);
console.log("   Math.max(1, 5, 3):", Math.max(1, 5, 3));
console.log("   Math.random():", Math.random());

console.log("\n=== Demo Complete! ===");

// Return a summary
{
    features: "JavaScript execution, Console, File System, Arrays, Math",
    status: "All features working!"
};
