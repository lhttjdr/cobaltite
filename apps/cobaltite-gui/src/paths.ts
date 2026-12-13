// File names. The backend gives absolute ones, in the form of the system.

export function basename(p: string): string {
  return p.split(/[\\/]/).pop() ?? p;
}

/** Equal for names of the same file. Windows does not tell cases apart. */
export function pathKey(p: string): string {
  return /^[a-z]:|^\\\\/i.test(p) ? p.replace(/\//g, "\\").toLowerCase() : p;
}

export const samePath = (a: string, b: string): boolean => a === b || pathKey(a) === pathKey(b);

/** Whether a copybook came with Cobaltite (see the crate `cobaltite-copybooks`). */
export const isBuiltIn = (p: string): boolean => /[\\/]cobaltite-builtin[\\/]/.test(p);

export function isBelow(root: string, p: string): boolean {
  const r = pathKey(root).replace(/[\\/]+$/, "");
  const k = pathKey(p);
  return k.startsWith(r) && /^[\\/]/.test(k.slice(r.length));
}

/** The full name of a file which can be given relative to a folder. */
export function resolve(folder: string, p: string): string {
  if (/^([a-z]:)?[\\/]/i.test(p)) return p;
  return `${folder.replace(/[\\/]+$/, "")}${folder.includes("\\") ? "\\" : "/"}${p}`;
}

/** As it would be written in the cobaltite.toml of `root`. */
export function relativeTo(root: string, p: string): string {
  const a = root.split(/[\\/]+/).filter(Boolean);
  const b = p.split(/[\\/]+/).filter(Boolean);
  let n = 0;
  while (n < a.length && n < b.length && samePath(`C:\\${a[n]}`, `C:\\${b[n]}`)) n++;
  // Not below the same drive or top folder.
  if (n === 0 || a.length - n > 3) return p.replace(/\\/g, "/");
  return [...a.slice(n).map(() => ".."), ...b.slice(n)].join("/") || ".";
}
