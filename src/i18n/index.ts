import type { Language } from "./codes";
import { en } from "./en";
import { th, type Key } from "./th";

export * from "./codes";
export type { Key };
export type T = (key: Key, values?: Record<string, string | number>) => string;

export function translator(language: Language): T {
  const texts: Record<Key, string> = language === "th" ? th : en;
  return (key, values = {}) =>
    texts[key].replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole));
}
