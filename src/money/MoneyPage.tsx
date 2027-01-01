/** What KeepTang knows about the user's money, one month at a time, and a question to an AI about it. */
import { Actions, Bones, Box, Button, Dialog, Empty, Hint, IconButton, Item, Moai, Page, Problem as Wrong, Section, Stats, clock, day, monthName, type Toast } from "@noah/ui";
import { ChevronLeft, ChevronRight, FileInput, Play, Trash2 } from "@noah/ui/signs";
import { useRef, useState } from "react";
import { api, type Problem, type Program, type Report } from "../api";
import { problemText, type Language, type T } from "../i18n";
import { statueOf } from "../programs/pictures";
import type { Orders } from "../programs/usePrograms";
import { AskAi } from "./AskAi";
import { Categories, Months } from "./Charts";
import { around, baht, compared } from "./money";
import { useMoney } from "./useMoney";

type Say = (toast: Omit<Toast, "id">) => void;

function OpenFile({ first, again, language, say, t }: { first: boolean; again?: boolean; language: Language; say: Say; t: T }) {
  const input = useRef<HTMLInputElement>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  const open = (file: File | undefined) => {
    if (file) void file.text().then(api.moneyImport).then(() => { setProblem(null); say({ text: t("money.opened") }); }, (why: Problem) => setProblem(why));
    if (input.current) input.current.value = "";
  };
  return (
    <>
      <input ref={input} type="file" accept=".json,application/json" hidden onChange={(event) => {
        open(event.target.files?.[0]);
        // KeepTang writes the same name each time, and a file that was chosen before is no change.
        event.target.value = "";
      }} />
      <Button kind={first ? "primary" : "plain"} icon={FileInput} onClick={() => input.current?.click()}>{t(again ? "money.again" : "money.file")}</Button>
      {problem && <Wrong close={{ name: t("close"), run: () => setProblem(null) }}>{problemText(language, problem)}</Wrong>}
    </>
  );
}

function Lists({ report, language, t }: { report: Report; language: Language; t: T }) {
  const amount = (satang: number) => <strong className="amount">{baht(satang, language)}</strong>;
  return (
    <div className="two">
      {report.large.length > 0 && (
        <Section title={t("money.large")}>
          <Box label={t("money.large")}>{report.large.map((item, at) => <Item key={at} title={item.title || item.category} text={[t("money.day", { day: Number(item.date.slice(8)) }), item.title && item.category].filter(Boolean).join(", ")} end={amount(item.amount)} />)}</Box>
        </Section>
      )}
      {report.regular.length > 0 && (
        <Section title={t("money.regular")} hint={t("money.regularSum", { sum: baht(report.regularSum, language) })}>
          <Box label={t("money.regular")}>{report.regular.map((item) => <Item key={item.title} title={item.title} text={t("money.day", { day: item.day })} end={amount(item.amount)} />)}</Box>
        </Section>
      )}
    </div>
  );
}

export function MoneyPage({ programs, orders, language, say, t, onAi }: { programs: Program[]; orders: Orders; language: Language; say: Say; t: T; onAi: () => void }) {
  const { report, loaded, choose } = useMoney();
  const [asking, setAsking] = useState(false);
  const keepTang = programs.find(({ id }) => id === "keeptang");

  if (!report) {
    const open = keepTang?.installed ? keepTang : null;
    return (
      <Page title={t("page.money")} narrow>
        {!loaded ? <Bones label={t("checking")} /> : (
          <Empty picture={<Moai of={statueOf("keeptang")} size={140} />} title={t("money.empty")} text={<>{keepTang?.android === false && <>{t("money.sync")}<br /><br /></>}{t("money.how")}</>}>
            {open && <Button kind="primary" icon={Play} onClick={() => orders.run(open, api.open(open.id))}>{t("openIt", { name: open.name })}</Button>}
            <OpenFile first={!open} language={language} say={say} t={t} />
          </Empty>
        )}
        {loaded && <Hint>{t("money.private")}</Hint>}
      </Page>
    );
  }
  const total = report.months.find((item) => item.month === report.month) ?? { income: 0, spent: 0 };
  const left = total.income - total.spent;
  const against = compared(total.spent, report.usualSpent);
  const { previous, next } = around(report);
  return (
    <Page title={t("page.money")} lead={t("money.at", { time: `${day(report.at, language)} ${clock(report.at, language)}` })} actions={(
      <div className="month" role="group" aria-label={t("money.month")}>
        <IconButton kind="quiet" icon={ChevronLeft} name={t("money.previous")} disabled={!previous} onClick={() => previous && choose(previous)} />
        <strong aria-live="polite">{monthName(report.month, language, "long")}</strong>
        <IconButton kind="quiet" icon={ChevronRight} name={t("money.next")} disabled={!next} onClick={() => next && choose(next)} />
      </div>
    )}>
      <div className="money">
        <div className="money-main">
          <Stats items={[
            { name: t("money.spent"), value: baht(total.spent, language), note: report.unfinished ? t("money.unfinished") : against ? t(against.key, { percent: against.percent }) : undefined },
            { name: t("money.income"), value: baht(total.income, language) },
            { name: t(left < 0 ? "money.over" : "money.left"), value: baht(Math.abs(left), language) },
          ]} />
          <Months report={report} language={language} t={t} onChoose={choose} />
          <Categories report={report} language={language} t={t} />
          <Lists report={report} language={language} t={t} />
        </div>
        <AskAi month={report.month} t={t} onAi={onAi} />
      </div>
      <footer className="page-foot">
        <Hint>{t("money.private")} {t("money.leftOut")}</Hint>
        <Actions><OpenFile first={false} again language={language} say={say} t={t} /><Button kind="quiet" tone="danger" icon={Trash2} onClick={() => setAsking(true)}>{t("money.forget")}</Button></Actions>
      </footer>
      {asking && (
        <Dialog danger title={t("money.forgetTitle")} text={t("money.forgetAsk")} close={{ name: t("cancel"), run: () => setAsking(false) }}
          actions={<Button kind="danger" onClick={() => { setAsking(false); void api.moneyForget().then(() => say({ text: t("money.forgotten") }), (why: Problem) => say({ text: problemText(language, why), tone: "danger" })); }}>{t("money.forgetYes")}</Button>} />
      )}
    </Page>
  );
}
