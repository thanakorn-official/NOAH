/** Cuts Markdown into pieces that mean the same on their own, so that a growing answer has only its last
    piece read again. A piece ends at a blank line, outside code and outside a list. */
export function blocks(text: string): string[] {
  // A definition at the end gives meaning to links anywhere before it.
  if (/^ {0,3}\[[^\]\n]+\]:/m.test(text)) return [text];
  const pieces: string[] = [];
  let piece = "";
  let fence = "";
  let blank = false;
  let list = false;
  for (const line of text.split(/(?<=\n)/)) {
    const item = /^ {0,3}(?:[-*+]|\d{1,9}[.)])(?:\s|$)/.test(line);
    if (!fence && blank && line.trim() && !(list && (item || /^\s/.test(line)))) {
      pieces.push(piece);
      piece = "";
    }
    if (!piece) list = item;
    piece += line;
    const mark = /^\s*(`{3,}|~{3,})(.*)/.exec(line);
    if (mark?.[1]) {
      if (!fence) fence = mark[1];
      else if (mark[1].startsWith(fence) && !mark[2]?.trim()) fence = "";
    }
    blank = !line.trim();
  }
  return piece ? [...pieces, piece] : pieces;
}
