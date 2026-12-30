/** Days and times, written one way everywhere: the day before the month, and 24 hours. */
type Language = "th" | "en";
const PLACE: Record<Language, string> = { th: "th-TH", en: "en-GB" };

/** `16:05` */
export const clock = (at: number, language: Language) => new Date(at).toLocaleTimeString(PLACE[language], { hour: "2-digit", minute: "2-digit", hourCycle: "h23" });

/** `30 Dec` */
export const day = (at: number, language: Language) => new Date(at).toLocaleDateString(PLACE[language], { day: "numeric", month: "short" });

/** The time alone when it is today, else the day as well. */
export const moment = (at: number, now: number, language: Language) =>
  new Date(at).toDateString() === new Date(now).toDateString() ? clock(at, language) : `${day(at, language)} ${clock(at, language)}`;

/** `December 2026`, or `Dec`, of a month written `2026-12`. */
export const monthName = (month: string, language: Language, form: "long" | "short") =>
  new Date(`${month}-15T12:00:00`).toLocaleDateString(PLACE[language], form === "long" ? { month: "long", year: "numeric" } : { month: "short" });
