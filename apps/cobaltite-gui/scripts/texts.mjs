// The messages of standard input, one a line, as the window shows them in the language of the first argument.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const entry = new URL("../src/i18n/index.ts", import.meta.url);
const { outputFiles } = await build({ entryPoints: [fileURLToPath(entry)], bundle: true, format: "esm", write: false });
globalThis.document = { documentElement: {} };
const { setLanguage, backendText } = await import("data:text/javascript;base64," + Buffer.from(outputFiles[0].contents).toString("base64"));
setLanguage(process.argv[2]);
for (const line of readFileSync(0, "utf8").trimEnd().split("\n")) console.log(backendText(line));
