// For the entry of a file in the index, as JSON on standard input: how many problems the overview and the tree count, and how many messages its
// details show.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const entry = new URL("../src/project.ts", import.meta.url);
const { outputFiles } = await build({ entryPoints: [fileURLToPath(entry)], bundle: true, format: "esm", write: false });
globalThis.document = { documentElement: {} };
globalThis.window = globalThis;
const { messagesOf, problemsOf } = await import("data:text/javascript;base64," + Buffer.from(outputFiles[0].contents).toString("base64"));
const e = JSON.parse(readFileSync(0, "utf8"));
console.log(`${problemsOf(e).length} ${messagesOf(e).length}`);
