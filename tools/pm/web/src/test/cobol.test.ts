import * as monaco from "monaco-editor/editor/editor.api";
import { beforeEach, expect, test } from "vitest";
import { registerCobol } from "../code/cobol-rules";
import { COBOL_EXTENSIONS, isCobol, languageOf } from "../code/language";

registerCobol(monaco);

const types = (line: string) =>
  monaco.editor
    .tokenize(line, "cobol")[0]!
    .map((token) => token.type.split(".")[0])
    .filter((type) => type !== "" && type !== "white");

test("keywords, identifiers, strings and numbers", () => {
  expect(types('       DISPLAY "HELLO"')).toContain("keyword");
  expect(types('       DISPLAY "HELLO"')).toContain("string");
  expect(types("       MOVE WS-COUNT TO RESULT")).toEqual(["keyword", "identifier", "keyword", "identifier"]);
  expect(types("       MOVE 42 TO X")).toContain("number");
});

test("comment from *> anywhere", () => {
  const line = "       MOVE 1 TO A *> a note";
  expect(types(line)).toContain("comment");
  expect(line).toContain("*> a note");
});

test("fixed-format comment at column 7 when columns 1 to 6 are digits or spaces", () => {
  for (const line of ["      * a fixed comment", "      / another", "000100* third", "123456/ fourth"]) {
    const tokens = types(line);
    expect(tokens).toEqual(["comment"]);
  }
  expect(types("     * not at column 7")).not.toEqual(["comment"]);
});

test("free-format * in an expression is an operator, not a comment", () => {
  const tokens = types("       COMPUTE X = A * B + 1");
  expect(tokens).toContain("operator");
  expect(tokens).not.toContain("comment");
});

test("strings with doubled quotes and both quote signs", () => {
  expect(types(`       DISPLAY "a ""b"" c"`)).toContain("string");
  expect(types("       DISPLAY 'a b'")).toContain("string");
});

test("the six extensions are cobol, case-insensitive; others are plaintext", () => {
  for (const extension of COBOL_EXTENSIONS) {
    expect(isCobol(`src/a.${extension}`)).toBe(true);
    expect(isCobol(`src/a.${extension.toUpperCase()}`)).toBe(true);
    expect(languageOf(`src/a.${extension}`)).toBe("cobol");
  }
  for (const path of ["a.rs", "a.md", "src/x.cbl.txt", "dir.cbl/a.rs"]) {
    expect(languageOf(path)).toBe("plaintext");
  }
});

beforeEach(() => {
  registerCobol(monaco);
});
