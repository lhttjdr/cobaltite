/** The six COBOL extensions, as `apps/cobaltite-vscode/package.json` declares them, and the language configuration. */

export const COBOL_EXTENSIONS = ["cbl", "cob", "cobol", "pco", "cpy", "copy"] as const;

export const COBOL_CONFIG: { comments: { lineComment: string }; brackets: [string, string][]; wordPattern: RegExp } = {
  comments: { lineComment: "*>" },
  brackets: [["(", ")"]],
  wordPattern: /[\p{L}\p{N}_-]+/u,
};

export function isCobol(path: string): boolean {
  const name = path.slice(path.lastIndexOf("/") + 1);
  const at = name.lastIndexOf(".");
  if (at < 0) return false;
  const extension = name.slice(at + 1).toLowerCase();
  return (COBOL_EXTENSIONS as readonly string[]).includes(extension);
}

export function languageOf(path: string): "cobol" | "plaintext" {
  return isCobol(path) ? "cobol" : "plaintext";
}
