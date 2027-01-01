// The minimal Monaco entry (`editor.api.js`) has the same types as the package root; the side-effect feature imports have no types of their own.
declare module "monaco-editor/editor/editor.api" {
  export * from "monaco-editor";
}
declare module "monaco-editor/editor/contrib/*";
declare module "monaco-editor/editor/browser/*";
declare module "monaco-editor/base/*";
