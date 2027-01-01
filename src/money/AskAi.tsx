/** A question to an AI about the money. Nothing is sent before the button is pressed, and it says what will be. */
import { Actions, Button, Form, Hint, Problem as Wrong, Progress, Section, Select, TextArea } from "@noah/ui";
import { Send } from "@noah/ui/signs";
import { useEffect, useRef, useState } from "react";
import { api, onProviders, type Unanswered } from "../api";
import type { T } from "../i18n";

export function AskAi({ month, t, onAi }: { month: string; t: T; onAi: () => void }) {
  const [advisers, setAdvisers] = useState<Array<[string, string]> | null>(null);
  const [adviser, setAdviser] = useState("");
  const [question, setQuestion] = useState("");
  const [asking, setAsking] = useState(false);
  const [answer, setAnswer] = useState<string | null>(null);
  const [why, setWhy] = useState<Unanswered | null>(null);
  const asked = useRef(0);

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

  return (
    <div className="ask">
      <Section title={t("ask.title")}>
        {advisers?.length === 0 ? <><p>{t("ask.none")}</p><Actions fill><Button kind="primary" onClick={onAi}>{t("page.ai")}</Button></Actions></> : (
          <Form onSend={() => void ask()}>
            <Select label={t("ask.who")} value={adviser} options={advisers ?? []} disabled={!advisers} onPick={setAdviser} />
            <TextArea label={t("ask.question")} rows={3} maxLength={1000} placeholder={t("ask.example")} value={question} onChange={(event) => setQuestion(event.target.value)} />
            <Actions>{(["ask.save", "ask.trend"] as const).map((key) => <Button key={key} small onClick={() => setQuestion(t(key))}>{t(key)}</Button>)}</Actions>
            <Actions fill><Button type="submit" kind="primary" icon={Send} disabled={asking || !adviser}>{t("ask.go")}</Button></Actions>
            {asking && <Progress text={t("ask.working")} />}
            <div role="status">{answer && <><p className="answer">{answer}</p><Hint>{t("ask.careful")}</Hint></>}</div>
            {why && <Wrong>{why.kind === "noProvider" ? t("ask.noProvider") : why.text ? t("ask.said", { text: why.text }) : t("ask.failed")}</Wrong>}
            <Hint>{t("ask.sends")}</Hint>
          </Form>
        )}
      </Section>
    </div>
  );
}
