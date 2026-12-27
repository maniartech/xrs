// Replays Go's recorded calls against the wasm32 build of xrs:
// node run.mjs <wasm> <vectors.jsonl>. Exits 1 on any difference.
import { readFileSync } from "node:fs";
const [wasmPath, vectorsPath] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath));
const { memory, alloc, replay, report_ptr, report_len } = instance.exports;
const input = readFileSync(vectorsPath);
// alloc can grow the memory, so take the buffer after it.
const at = alloc(input.length);
new Uint8Array(memory.buffer, at, input.length).set(input);
const bad = replay();
const report = new Uint8Array(memory.buffer, report_ptr(), report_len());
process.stdout.write(new TextDecoder().decode(report));
process.exit(bad ? 1 : 0);
