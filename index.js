import init, { greet } from "./pkg/your_project_name.js";

async function run() {
    // Initialize the WebAssembly module
    await init();

    // Call a function exported from Rust
    const message = greet("World");

    // Update the HTML element using its ID
    const el = document.getElementById("output");
    if (el) {
        el.textContent = message;
    }
}

run();