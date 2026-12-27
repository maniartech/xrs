// Replays Go's recorded math answers against the wasm32 build of xrs's
// port: node run.mjs <wasm> <dir of .bin files>. Exits 1 on any difference.
import { readFileSync, readdirSync } from "node:fs";
const [wasmPath, dir] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath));
const { call, call4 } = instance.exports;
// name, inputs, outputs — ids are the list positions, as in lib.rs.
const fns = [["exp",1,1],["log",1,1],["log10",1,1],["log1p",1,1],["expm1",1,1],["frexp",1,2],["modf",1,2],
  ["pow10",1,1],["pow",2,1],["mod",2,1],["max",2,1],["min",2,1],["hypot",2,1],["ldexp",2,1],
  ["sin",1,1],["cos",1,1],["tan",1,1],["sinh",1,1],["cosh",1,1],["tanh",1,1],["asin",1,1],["acos",1,1],
  ["atan",1,1],["asinh",1,1],["acosh",1,1],["atanh",1,1],["atan2",2,1],["erf",1,1],["erfc",1,1],
  ["erfinv",1,1],["erfcinv",1,1],["gamma",1,1],["lgamma",1,2],["j0",1,1],["j1",1,1],["y0",1,1],["y1",1,1],
  ["jn",2,1],["yn",2,1],
  ["csin",2,2],["ccos",2,2],["csinh",2,2],["ccosh",2,2],["ctan",2,2],["ccot",2,2],["clog",2,2],["clog10",2,2],
  ["cdiv",4,2],["cmul",4,2]];
const bits = new BigUint64Array(1), f = new Float64Array(bits.buffer);
const same = (x, y) => { if (Number.isNaN(x) && Number.isNaN(y)) return true;
  f[0] = x; const a = bits[0]; f[0] = y; return a === bits[0]; };
let total = 0, bad = 0;
const files = readdirSync(dir).filter(n => n.endsWith(".bin")).map(n => n.slice(0, -4));
for (const name of files) {
  const id = fns.findIndex(x => x[0] === name);
  if (id < 0) { console.log(`${name}: not in the table`); bad++; continue; }
  const [, nin, nout] = fns[id];
  const buf = readFileSync(`${dir}/${name}.bin`);
  const v = new Float64Array(buf.buffer, buf.byteOffset, buf.length / 8);
  let nbad = 0;
  for (let i = 0; i < v.length; i += nin + nout) {
    const a = v[i], b = nin > 1 ? v[i + 1] : 0;
    for (let k = 0; k < nout; k++) {
      const got = nin === 4 ? call4(id, a, b, v[i + 2], v[i + 3], k) : call(id, a, b, k);
      const want = v[i + nin + k];
      if (!same(got, want)) { if (nbad++ < 3) console.log(`${name}(${a}, ${b})[${k}]: go ${want}, wasm ${got}`); }
    }
    total++;
  }
  if (nbad) { console.log(`${name}: ${nbad} differ`); bad += nbad; }
}
console.log(`${files.length} functions, ${total} cases, ${bad} differ`);
process.exit(bad ? 1 : 0);
