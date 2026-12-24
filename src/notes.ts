/** Release notes as people write them on GitHub, cut down to headings, lists and paragraphs of plain text. */
export type Block = { kind: "heading"; text: string } | { kind: "text"; text: string } | { kind: "list"; items: string[] };

const plain = (line: string) =>
  line.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/\*\*|__|`/g, "").trim();

export function blocks(notes: string): Block[] {
  const list: Block[] = [];
  let open = false;
  for (const line of notes.split(/\r?\n/)) {
    const text = plain(line.replace(/^\s*(#+|[-*]|\d+\.)\s+/, ""));
    const last = list.at(-1);
    if (text === "") {
      open = false;
    } else if (/^\s*#+\s/.test(line)) {
      list.push({ kind: "heading", text });
      open = false;
    } else if (/^\s*([-*]|\d+\.)\s/.test(line)) {
      if (last?.kind === "list") last.items.push(text);
      else list.push({ kind: "list", items: [text] });
      open = false;
    } else if (open && last?.kind === "text") {
      last.text += `\n${text}`;
    } else {
      list.push({ kind: "text", text });
      open = true;
    }
  }
  return list;
}
