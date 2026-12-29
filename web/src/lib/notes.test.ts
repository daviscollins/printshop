import { expect, test } from "vitest";
import { readNotes, wordsOf } from "./notes";

/** Part of the notes of a real release. */
const REAL = `printshop now shows **the pieces a project is made of**, and works with the **H3C**, in beta.

## New

- **Mark the one to print.** When a piece has several files, choose "Mark to print".
- **Several printers.** Add more in Settings.

## Updating

Run \`git pull\`, then \`./setup.sh\`. There's nothing to redo.

**Everything that changed:** [v1.4.1...v1.5.0](https://github.com/daviscollins/printshop/compare/v1.4.1...v1.5.0)
`;

test("real notes: headings, lists, bold, code and links", () => {
  const blocks = readNotes(REAL);
  expect(blocks.map(b => b.kind)).toEqual(["text", "heading", "list", "heading", "text", "text"]);
  expect(blocks[2]).toMatchObject({ ordered: false, items: { length: 2 } });
  expect(blocks[4]).toMatchObject({
    words: [{ text: "Run " }, { text: "git pull", code: true }, {}, { code: true }, {}],
  });
  expect(blocks[5]).toEqual({
    kind: "text",
    words: [
      { text: "Everything that changed:", bold: true },
      { text: " " },
      { text: "v1.4.1...v1.5.0", href: "https://github.com/daviscollins/printshop/compare/v1.4.1...v1.5.0" },
    ],
  });
});

test("code blocks keep their lines, even one that's never closed", () => {
  expect(readNotes("Run:\n```sh\ngit pull\n\n- not a list\n```\nDone")).toEqual([
    { kind: "text", words: [{ text: "Run:" }] },
    { kind: "code", text: "git pull\n\n- not a list" },
    { kind: "text", words: [{ text: "Done" }] },
  ]);
  expect(readNotes("```\nopen")).toEqual([{ kind: "code", text: "open" }]);
});

test("lines that belong together are joined", () => {
  expect(readNotes("one\ntwo\n\n1. first\n   more\n2. second")).toEqual([
    { kind: "text", words: [{ text: "one two" }] },
    { kind: "list", ordered: true, items: [[{ text: "first more" }], [{ text: "second" }]] },
  ]);
});

test("a picture is a link to it", () => {
  expect(wordsOf("![The desk](https://example.test/a.png)")).toEqual([
    { text: "The desk", href: "https://example.test/a.png" },
  ]);
  expect(wordsOf("![](https://example.test/a.png)")).toMatchObject([{ text: "Picture" }]);
});

test("HTML and other kinds of links stay plain text", () => {
  for (const text of ["<img src=x onerror=alert(1)>", "[click](javascript:alert(1))", "[here](/api/state)"]) {
    expect(wordsOf(text)).toEqual([{ text }]);
  }
});

test("bold with a link in it", () => {
  expect(wordsOf("**see [this](https://example.test)**")).toEqual([
    { text: "see ", bold: true },
    { text: "this", bold: true, href: "https://example.test" },
  ]);
});

test("no notes", () => {
  expect(readNotes("")).toEqual([]);
  expect(readNotes(" \n\n")).toEqual([]);
});
