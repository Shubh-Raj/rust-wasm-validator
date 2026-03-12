const fs = require("node:fs/promises");
const path = require("node:path");
const { pathToFileURL } = require("node:url");

async function main() {
    const schemaArg = process.argv[2];
    const dataArg = process.argv[3];

    const schemaPath = schemaArg
        ? path.resolve(process.cwd(), schemaArg)
        : path.resolve(__dirname, "example-schema.json");
    const dataPath = dataArg
        ? path.resolve(process.cwd(), dataArg)
        : path.resolve(__dirname, "example-data.json");
    const wasmPath = path.resolve(__dirname, "../pkg/rust_wasm_validator_bg.wasm");

    const schema = await fs.readFile(schemaPath, "utf8");
    const data = await fs.readFile(dataPath, "utf8");
    const wasmBinary = await fs.readFile(wasmPath);

    const wasmModulePath = pathToFileURL(
        path.resolve(__dirname, "../pkg/rust_wasm_validator.js")
    ).href;

    const wasm = await import(wasmModulePath);
    await wasm.default({ module_or_path: wasmBinary });

    const result = wasm.validate_json(schema, data);
    console.log(JSON.parse(result));
}

main().catch((error) => {
    console.error("JS demo failed:", error);
    process.exitCode = 1;
});
