// For the entries of a project in the index, as a JSON array on standard input: for each call where the window goes to and what it lists, and for
// each program by which calls it is called.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const entry = new URL("../src/project.ts", import.meta.url);
const { outputFiles } = await build({ entryPoints: [fileURLToPath(entry)], bundle: true, format: "esm", write: false });
globalThis.document = { documentElement: {} };
globalThis.window = globalThis;
const { Project, programLabel } = await import("data:text/javascript;base64," + Buffer.from(outputFiles[0].contents).toString("base64"));
const project = new Project({ files: [] }, null);
const entries = JSON.parse(readFileSync(0, "utf8"));
for (const e of entries) project.index.set(e.row.file, e);
const at = (file, place) => `${file.split(/[\\/]/).pop()}:${place.line}`;
for (const e of entries) {
  for (const c of e.calls) {
    const to = project.definers(e.row.file, c).map((d) => `${programLabel(d.program)} ${at(d.file, d.place)}`);
    console.log(`${at(e.row.file, c.place)} -> ${to.join(", ")}`);
  }
}
for (const e of entries) {
  for (const p of e.programs) {
    const from = project.callers(e.row.file, p).map((c) => at(c.file, c.place));
    console.log(`${programLabel(p)} ${at(e.row.file, p.place)} <- ${from.join(", ")}`);
  }
}
