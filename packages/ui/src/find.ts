/** Something the finder can go to or do. */
export interface Findable {
  id: string;
  /** Those of one kind stand together, under its name. */
  kind: string;
  title: string;
  /** Said beside the title and searched too. */
  hint?: string;
}

const MOST = 8;

/** Every word has to be somewhere; titles that start with the first one come first. At most a few of each kind. */
export function find<T extends Findable>(items: readonly T[], query: string): T[] {
  const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const first = words[0] ?? "";
  const hits = items.filter((item) => {
    const text = `${item.title} ${item.hint ?? ""}`.toLowerCase();
    return words.every((word) => text.includes(word));
  });
  const place = (item: T) => {
    const at = item.title.toLowerCase().indexOf(first);
    return at < 0 ? 2 : at === 0 ? 0 : 1;
  };
  const kinds = [...new Set(items.map((item) => item.kind))];
  return kinds.flatMap((kind) => hits.filter((item) => item.kind === kind).sort((a, b) => place(a) - place(b)).slice(0, MOST));
}
