// The few Node file functions the bundle test reads; the repository has no @types/node.
declare module "node:fs" {
  export function readdirSync(path: string): string[];
  export function readFileSync(path: string, encoding: string): string;
  export function statSync(path: string): { size: number };
}
