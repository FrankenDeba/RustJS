// Simple demo of RustJS features

console.log("=== RustJS Demo ===");

// Basic operations
console.log("2 + 2 =", 2 + 2);
console.log("Array:", [1, 2, 3]);

// File system test
const testFile = "/tmp/test.txt";
console.log("File exists?", fs.existsSync(testFile));

if (!fs.existsSync(testFile)) {
    fs.writeFileSync(testFile, "Hello from RustJS!");
}

const content = fs.readFileSync(testFile);
console.log("File content:", content);

console.log("=== Done ===");
"success";
