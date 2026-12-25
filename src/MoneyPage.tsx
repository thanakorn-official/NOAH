/** What KeepTang knows about the user's money, one month at a time, and a question to an AI about it. */
import { Actions, Ask, Button, Hint, IconButton, Problem as Wrong } from "@noah/ui";
import { ArrowLeft, ChevronDown, ChevronLeft, ChevronRight, FileInput, Play, Trash2 } from "lucide-react";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { api, onMoney, onProviders, type Problem, type Report, type Unanswered } from "./api";
import { problemText, type Language, type T } from "./i18n";
import { around, baht, compared, monthName, ticks } from "./money";

export interface Money { report: Report | null; loaded: boolean; choose: (month: string) => void }

export function useMoney(open: boolean): Money {
  const [report, setReport] = useState<Report | null>(null);
  const [loaded, setLoaded] = useState(false);
  const month = useRef<string | null>(null);
  const load = useCallback(() => {
    void api.moneyReport(month.current).then((next) => {
      // What comes after nothing starts at its newest month.
      if (!next) month.current = null;
      setReport(next);
      setLoaded(true);
    });
  }, []);
  useEffect(() => {
    if (!open) return;
    month.current = null;
    load();
    const stop = onMoney(load);
    return () => { void stop.then((off) => off()); };
  }, [open, load]);
  const choose = useCallback((next: string) => { month.current = next; load(); }, [load]);
  return { report, loaded, choose };
}

function Months({ report, language, t, onChoose }: { report: Report; language: Language; t: T; onChoose: (month: string) => void }) {
  const { months } = report;
  const lines = ticks(Math.max(...months.map((item) => Math.max(item.income, item.spent))) / 100);
  const top = lines.at(-1) || 1;
  const height = (satang: number) => `${(satang / 100 / top) * 100}%`;
  const short = (amount: number) => amount.toLocaleString(language, { notation: top >= 10_000 ? "compact" : "standard" });
  return (
    <section aria-labelledby="months">
      <header><h3 id="months">{t("money.year")}</h3><p className="legend"><span data-side="in">{t("money.income")}</span><span data-side="out">{t("money.spent")}</span></p></header>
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
    </section>
  );
}

function Categories({ report, language, t }: { report: Report; language: Language; t: T }) {
  const most = Math.max(...report.categories.map((item) => Math.max(item.spent, item.usual ?? 0)), 1);
  const usual = report.categories.some((item) => item.usual !== null);
  return (
    <section aria-labelledby="categories">
      <header><h3 id="categories">{t("money.categories")}</h3>{usual && <p className="legend"><span data-side="usual">{t("money.usual")}</span></p>}</header>
      {report.categories.length === 0 && <Hint>{t("money.nothing")}</Hint>}
      <ul className="categories">
        {report.categories.map(({ name, spent, usual }) => (
          <li key={name} title={usual === null ? undefined : `${t("money.usual")} ${baht(usual, language)}`}>
            <span>{name || t("money.noCategory")}</span>
            <span className="bar">
              <b style={{ width: `${(spent / most) * 100}%` }} />
              {usual !== null && usual > 0 && <i style={{ left: `${(usual / most) * 100}%` }}><span className="hidden">{t("money.usual")} {baht(usual, language)}</span></i>}
            </span>
            <strong>{baht(spent, language)}</strong>
          </li>
        ))}
      </ul>
      {usual && <Hint>{t("money.usualHint")}</Hint>}
    </section>
  );
}

function OpenFile({ first, again, language, t }: { first: boolean; again?: boolean; language: Language; t: T }) {
  const input = useRef<HTMLInputElement>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  const open = (file: File | undefined) => {
    if (file) void file.text().then(api.moneyImport).then(() => setProblem(null), (why: Problem) => setProblem(why));
    if (input.current) input.current.value = "";
  };
  return (
    <>
      <input ref={input} type="file" accept=".json,application/json" hidden onChange={(event) => open(event.target.files?.[0])} />
      <Button kind={first ? "primary" : "plain"} icon={FileInput} onClick={() => input.current?.click()}>{t(again ? "money.again" : "money.file")}</Button>
      {problem && <Wrong>{problemText(language, problem)}</Wrong>}
    </>
  );
}

export function MoneyPage({ money, language, syncs, t, onBack, onKeepTang }: { money: Money; language: Language; syncs: boolean; t: T; onBack: () => void; onKeepTang: (() => void) | null }) {
  const { report, loaded, choose } = money;
  const [asking, setAsking] = useState(false);
  if (!loaded) return null;
  if (!report) {
    return (
      <div className="money" data-empty="">
        <Button kind="quiet" icon={ArrowLeft} onClick={onBack}>{t("money.back")}</Button>
        <h2>{t("money.empty")}</h2>
        {syncs && <p>{t("money.sync")}</p>}
        <p>{t("money.how")}</p>
        <Actions>
          {onKeepTang && <Button kind="primary" icon={Play} onClick={onKeepTang}>{t("money.openKeepTang")}</Button>}
          <OpenFile first={!onKeepTang} language={language} t={t} />
        </Actions>
        <Hint>{t("money.private")}</Hint>
      </div>
    );
  }
  const total = report.months.find((item) => item.month === report.month) ?? { income: 0, spent: 0 };
  const left = total.income - total.spent;
  const against = compared(total.spent, report.usualSpent);
  const { previous, next } = around(report);
  const at = new Date(report.at).toLocaleString(language === "th" ? "th-TH" : "en-GB", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
  return (
    <div className="money">
      <header className="money-top">
        <IconButton kind="quiet" icon={ArrowLeft} name={t("money.back")} onClick={onBack} />
        <h2>{monthName(report.month, language, "long")}</h2>
        <IconButton icon={ChevronLeft} name={t("money.previous")} disabled={!previous} onClick={() => previous && choose(previous)} />
        <IconButton icon={ChevronRight} name={t("money.next")} disabled={!next} onClick={() => next && choose(next)} />
      </header>
      <dl className="sums">
        <div><dt>{t("money.spent")}</dt><dd>{baht(total.spent, language)}</dd>{report.unfinished ? <Hint>{t("money.unfinished")}</Hint> : against && <Hint>{t(against.key, { percent: against.percent })}</Hint>}</div>
        <div><dt>{t("money.income")}</dt><dd>{baht(total.income, language)}</dd></div>
        <div><dt>{t(left < 0 ? "money.over" : "money.left")}</dt><dd>{baht(Math.abs(left), language)}</dd></div>
      </dl>
      <Months report={report} language={language} t={t} onChoose={choose} />
      <Categories report={report} language={language} t={t} />
      <div className="two">
        {report.regular.length > 0 && (
          <section><h3>{t("money.regular", { sum: baht(report.regularSum, language) })}</h3>
            <ul className="lines">{report.regular.map((item) => <li key={item.title}><span>{item.title}<small>{t("money.day", { day: item.day })}</small></span><strong>{baht(item.amount, language)}</strong></li>)}</ul>
          </section>
        )}
        {report.large.length > 0 && (
          <section><h3>{t("money.large")}</h3>
            <ul className="lines">{report.large.map((item, at) => <li key={at}><span>{item.title || item.category}<small>{[t("money.day", { day: Number(item.date.slice(8)) }), item.title && item.category].filter(Boolean).join(", ")}</small></span><strong>{baht(item.amount, language)}</strong></li>)}</ul>
          </section>
        )}
      </div>
      <footer>
        <Hint>{t("money.at", { time: at })} {t("money.private")} {t("money.leftOut")}</Hint>
        {asking ? (
          <Ask danger text={t("money.forgetAsk")} close={{ name: t("cancel"), run: () => setAsking(false) }}>
            <Button kind="danger" onClick={() => { setAsking(false); void api.moneyForget(); }}>{t("money.forgetYes")}</Button>
          </Ask>
        ) : <Actions><OpenFile first={false} again language={language} t={t} /><Button kind="quiet" icon={Trash2} onClick={() => setAsking(true)}>{t("money.forget")}</Button></Actions>}
      </footer>
    </div>
  );
}

/** Nothing is sent before the button is pressed, and the panel says what will be. */
export function AskPanel({ money, t, onConnect }: { money: Money; t: T; onConnect: () => void }) {
  const [advisers, setAdvisers] = useState<Array<[string, string]> | null>(null);
  const [adviser, setAdviser] = useState("");
  const [question, setQuestion] = useState("");
  const [asking, setAsking] = useState(false);
  const [answer, setAnswer] = useState<string | null>(null);
  const [why, setWhy] = useState<Unanswered | null>(null);
  const [who, what] = [useId(), useId()];
  const asked = useRef(0);
  const month = money.report?.month;

  useEffect(() => {
    const load = () => void api.moneyAdvisers().then((all) => {
      setAdvisers(all);
      setAdviser((now) => (all.some(([id]) => id === now) ? now : all[0]?.[0] ?? ""));
    }, () => setAdvisers([]));
    load();
    // Looking at the providers tells of every one of them.
    let soon = 0;
    const stop = onProviders(() => { window.clearTimeout(soon); soon = window.setTimeout(load, 500); });
    return () => { window.clearTimeout(soon); void stop.then((off) => off()); };
  }, []);
  // An answer belongs to the month it was asked about.
  useEffect(() => { asked.current += 1; setAnswer(null); setWhy(null); setAsking(false); }, [month]);
  if (!month) return null;

  const ask = async () => {
    const mine = ++asked.current;
    setAsking(true);
    setAnswer(null);
    setWhy(null);
    try {
      const words = await api.moneyAsk(month, question, adviser);
      if (asked.current === mine) setAnswer(words);
    } catch (error) {
      if (asked.current === mine) setWhy(error as Unanswered);
    }
    if (asked.current === mine) setAsking(false);
  };
  if (advisers?.length === 0) {
    return <><h2>{t("ask.title")}</h2><p className="summary">{t("ask.none")}</p><Actions fill><Button kind="primary" onClick={onConnect}>{t("ask.connect")}</Button></Actions></>;
  }
  return (
    <form className="ask" onSubmit={(event) => { event.preventDefault(); void ask(); }}>
      <h2>{t("ask.title")}</h2>
      <div className="ui-field">
        <label htmlFor={who}>{t("ask.who")}</label>
        <span className="select"><select id={who} value={adviser} disabled={!advisers} onChange={(event) => setAdviser(event.target.value)}>{advisers?.map(([id, name]) => <option key={id} value={id}>{name}</option>)}</select><ChevronDown size={16} aria-hidden="true" /></span>
      </div>
      <div className="ui-field">
        <label htmlFor={what}>{t("ask.question")}</label>
        <textarea id={what} rows={3} maxLength={1000} placeholder={t("ask.example")} value={question} onChange={(event) => setQuestion(event.target.value)} />
      </div>
      <div className="presets">{(["ask.save", "ask.trend"] as const).map((key) => <Button key={key} onClick={() => setQuestion(t(key))}>{t(key)}</Button>)}</div>
      <Hint>{t("ask.sends")}</Hint>
      <Actions fill><Button type="submit" kind="primary" disabled={asking || !adviser}>{t("ask.go")}</Button></Actions>
      <div role="status">
        {asking && <Hint>{t("ask.working")}</Hint>}
        {answer && <><p className="answer">{answer}</p><Hint>{t("ask.careful")}</Hint></>}
      </div>
      {why && <Wrong>{why.kind === "noProvider" ? t("ask.noProvider") : why.text ? t("ask.said", { text: why.text }) : t("ask.failed")}</Wrong>}
    </form>
  );
}
