// Makes the installers: `npm run bundle [-- options of "tauri build"]`.
//
// The application runs programs with the command line tool, so that comes with
// it. Tauri wants it under a name with the platform it is for. This is not in
// tauri.conf.json, as the application would not even compile without the file.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const gui = fileURLToPath(new URL("..", import.meta.url));
const options = process.argv.slice(2);
const at = options.findIndex((o) => o === "--target" || o === "-t");
const target = at < 0 ? null : options[at + 1];
const debug = options.includes("--debug") || options.includes("-d");
const run = (program, args) => execFileSync(program, args, { cwd: gui, stdio: "inherit" });
const ask = (program, args) => execFileSync(program, args, { cwd: gui, encoding: "utf8" }).trim();

run("cargo", ["build", "--locked", "-p", "cobaltite-cli", ...(debug ? [] : ["--release"]), ...(target ? ["--target", target] : [])]);
const { target_directory: built } = JSON.parse(ask("cargo", ["metadata", "--format-version", "1", "--no-deps"]));
const platform = target ?? ask("rustc", ["--print", "host-tuple"]);
const exe = platform.includes("windows") ? ".exe" : "";
const binaries = join(gui, "src-tauri", "binaries");
mkdirSync(binaries, { recursive: true });
copyFileSync(join(built, target ?? "", debug ? "debug" : "release", `cobaltite${exe}`), join(binaries, `cobaltite-${platform}${exe}`));
run(process.execPath, [join(gui, "node_modules", "@tauri-apps", "cli", "tauri.js"), "build", "--config", join("src-tauri", "tauri.bundle.conf.json"), ...options]);
