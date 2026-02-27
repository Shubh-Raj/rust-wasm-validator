const fs = require("node:fs/promises");
const path = require("node:path");
const { pathToFileURL } = require("node:url");

async function main() {
    const schemaPath = path.resolve(__dirname, "example-schema.json");
    const dataPath = path.resolve(__dirname, "example-data.json");

    const schema = await fs.readFile(schemaPath, "utf8");
    const data = await fs.readFile(dataPath, "utf8");

    const wasmModulePath = pathToFileURL(
        path.resolve(__dirname, "../pkg/rust_wasm_validator.js")
    ).href;

    const wasm = await import(wasmModulePath);
    await wasm.default();

    const result = wasm.validate_json(schema, data);
    console.log(JSON.parse(result));
}

main().catch((error) => {
    console.error("JS demo failed:", error);
    process.exitCode = 1;
});
