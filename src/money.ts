/** Words and lengths for amounts in satang. */
import type { Report } from "./api";
import type { Key, Language } from "./i18n";

/** `฿1,250`; the satang only where there are some and the amount is small enough to care. */
export function baht(satang: number, language: Language): string {
  const amount = satang / 100;
  const digits = Math.abs(amount) < 1000 && !Number.isInteger(amount) ? 2 : 0;
  return `${amount < 0 ? "−" : ""}฿${Math.abs(amount).toLocaleString(language, { minimumFractionDigits: digits, maximumFractionDigits: digits })}`;
}

/** Clean lines for an axis from 0 to at least `most`: three or four of them. */
export function ticks(most: number): number[] {
  if (most <= 0) return [0];
  const rough = most / 3;
  const ten = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 2.5, 5, 10].map((n) => n * ten).find((n) => n >= rough) ?? 10 * ten;
  return Array.from({ length: Math.ceil(most / step) + 1 }, (_, i) => i * step);
}

/** How a sum compares with what is usual. */
export function compared(spent: number, usual: number | null): { key: Key; percent: number } | null {
  if (!usual) return null;
  const percent = Math.round((spent / usual - 1) * 100);
  return { key: Math.abs(percent) < 5 ? "money.same" : percent > 0 ? "money.more" : "money.less", percent: Math.abs(percent) };
}

export function monthName(month: string, language: Language, form: "long" | "short"): string {
  const date = new Date(`${month}-15T12:00:00`);
  return date.toLocaleDateString(language === "th" ? "th-TH" : "en-GB", form === "long" ? { month: "long", year: "numeric" } : { month: "short" });
}

/** The months next to the one shown, as far as there are any. */
export function around({ months, month }: Report): { previous: string | null; next: string | null } {
  const at = months.findIndex((item) => item.month === month);
  return { previous: months[at - 1]?.month ?? null, next: months[at + 1]?.month ?? null };
}
