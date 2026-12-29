// Release notes from GitHub, turned into something Svelte can draw. They're someone else's text, so they're never put in
// the page as HTML: what isn't known here stays the plain text it was.

export interface Words {
  text: string;
  bold?: boolean;
  code?: boolean;
  /** Always http or https. */
  href?: string;
}
export type Block =
  | { kind: "heading"; words: Words[] }
  | { kind: "text"; words: Words[] }
  | { kind: "list"; ordered: boolean; items: Words[][] }
  | { kind: "code"; text: string };

// `code`, **bold**, or [a link](https://…), which is also what's left of a picture
const MARKED = /`([^`]+)`|\*\*(.+?)\*\*|!?\[([^\]]*)\]\((https?:\/\/[^\s)]+)\)/g;

export function wordsOf(line: string, bold = false): Words[] {
  const words: Words[] = [];
  const add = (text: string, more: Omit<Words, "text"> = {}) =>
    text && words.push({ text, ...(bold && { bold }), ...more });
  let from = 0;
  for (const found of line.matchAll(MARKED)) {
    const [all, code, strong, label, href] = found;
    add(line.slice(from, found.index));
    if (code) add(code, { code: true });
    else if (strong) words.push(...wordsOf(strong, true));
    else add(label.replace(/[`*]/g, "") || "Picture", { href });
    from = found.index + all.length;
  }
  add(line.slice(from));
  return words;
}

export function readNotes(markdown: string): Block[] {
  const blocks: Block[] = [];
  let lines: string[] = []; // of the paragraph or list item being read
  let item: { ordered: boolean } | null = null;

  const finish = () => {
    const words = wordsOf(lines.join(" "));
    const last = blocks.at(-1);
    if (!words.length) {
      // Nothing to add
    } else if (!item) blocks.push({ kind: "text", words });
    else if (last?.kind === "list" && last.ordered === item.ordered) last.items.push(words);
    else blocks.push({ kind: "list", ordered: item.ordered, items: [words] });
    lines = [];
    item = null;
  };

  let code: string[] | null = null;
  for (const line of markdown.split(/\r?\n/)) {
    if (/^\s*```/.test(line)) {
      if (code) blocks.push({ kind: "code", text: code.join("\n") });
      else finish();
      code = code ? null : [];
      continue;
    }
    if (code) {
      code.push(line);
      continue;
    }
    const heading = /^#{1,6}\s+(.+)/.exec(line);
    const bullet = /^\s*(?:[-*+]|(\d+)[.)])\s+(.*)/.exec(line);
    if (heading) {
      finish();
      blocks.push({ kind: "heading", words: wordsOf(heading[1]) });
    } else if (bullet) {
      finish();
      item = { ordered: !!bullet[1] };
      lines = [bullet[2]];
    } else if (line.trim()) lines.push(line.trim());
    else finish();
  }
  if (code) blocks.push({ kind: "code", text: code.join("\n") }); // it was never closed
  finish();
  return blocks;
}
