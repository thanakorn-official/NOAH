/** Income beside spending for each month, and where the money of one month went against what is usual. */
import { Hint, Section, monthName } from "@noah/ui";
import type { Report } from "../api";
import { type Language, type T } from "../i18n";
import { baht, ticks } from "./money";

export function Months({ report, language, t, onChoose }: { report: Report; language: Language; t: T; onChoose: (month: string) => void }) {
  const { months } = report;
  const lines = ticks(Math.max(...months.map((item) => Math.max(item.income, item.spent))) / 100);
  const top = lines.at(-1) || 1;
  const height = (satang: number) => `${(satang / 100 / top) * 100}%`;
  const short = (amount: number) => amount.toLocaleString(language, { notation: top >= 10_000 ? "compact" : "standard" });
  return (
    <Section title={t("money.year")} actions={<p className="legend"><span data-side="in">{t("money.income")}</span><span data-side="out">{t("money.spent")}</span></p>}>
      <div className="months">
        <div className="axis" aria-hidden="true">{lines.map((line) => <span key={line} style={{ bottom: `${(line / top) * 100}%` }}>{short(line)}</span>)}</div>
        <div className="columns">
          {lines.map((line) => <i key={line} style={{ bottom: `${(line / top) * 100}%` }} />)}
          {months.map(({ month, income, spent }) => {
            const words = `${t("money.income")} ${baht(income, language)}, ${t("money.spent")} ${baht(spent, language)}`;
            return (
              <button key={month} type="button" aria-pressed={month === report.month} aria-label={`${monthName(month, language, "long")}: ${words}`} onClick={() => onChoose(month)}>
                <span className="pair"><b data-side="in" style={{ height: height(income) }} /><b data-side="out" style={{ height: height(spent) }} /></span>
                <span className="tip" aria-hidden="true"><strong>{monthName(month, language, "long")}</strong><span data-side="in">{t("money.income")}<em>{baht(income, language)}</em></span><span data-side="out">{t("money.spent")}<em>{baht(spent, language)}</em></span></span>
              </button>
            );
          })}
        </div>
        <div className="under" aria-hidden="true">{months.map(({ month }) => <span key={month} data-chosen={month === report.month ? "" : undefined}>{monthName(month, language, "short")}</span>)}</div>
      </div>
    </Section>
  );
}

export function Categories({ report, language, t }: { report: Report; language: Language; t: T }) {
  const most = Math.max(...report.categories.map((item) => Math.max(item.spent, item.usual ?? 0)), 1);
  const usual = report.categories.some((item) => item.usual !== null);
  return (
    <Section title={t("money.categories")} hint={usual ? t("money.usualHint") : undefined} actions={usual && <p className="legend"><span data-side="usual">{t("money.usual")}</span></p>}>
      {report.categories.length === 0 && <Hint>{t("money.nothing")}</Hint>}
      <ul className="categories">
        {report.categories.map(({ name, spent, usual }) => (
          <li key={name} title={usual === null ? undefined : `${t("money.usual")} ${baht(usual, language)}`}>
            <span>{name || t("money.noCategory")}</span>
            <span className="bar">
              <b style={{ width: `${(spent / most) * 100}%` }} />
              {usual !== null && usual > 0 && <i style={{ left: `${(usual / most) * 100}%` }}><span className="ui-hidden">{t("money.usual")} {baht(usual, language)}</span></i>}
            </span>
            <strong>{baht(spent, language)}</strong>
          </li>
        ))}
      </ul>
    </Section>
  );
}
