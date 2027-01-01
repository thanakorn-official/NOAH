/** What the AIs did with files, the newest first, and the way back. */
import { Badge, Button, Bones, Choice, Dialog, Empty, Hint, Problem as Wrong, Section, moment, type Toast } from "@noah/ui";
import { Undo2 } from "@noah/ui/signs";
import { useCallback, useEffect, useState } from "react";
import { api, type Entry, type Refusal } from "../api";
import { refusalText, resultText, toolText, type Language, type T } from "../i18n";
import { changes, folderOf, nameOf, who } from "./hands";

const EVERY = 3_000;
const SHOWN = 60;

export function History({ language, say, t }: { language: Language; say: (toast: Omit<Toast, "id">) => void; t: T }) {
  const [history, setHistory] = useState<Entry[] | null>(null);
  const [all, setAll] = useState(false);
  const [problem, setProblem] = useState<{ id: string; why: Refusal } | null>(null);
  const [working, setWorking] = useState(false);
  const load = useCallback(() => { api.handsHistory().then(setHistory, () => undefined); }, []);
  useEffect(() => {
    load();
    // The AIs work whether or not this window is looked at.
    const timer = window.setInterval(() => { if (!document.hidden) load(); }, EVERY);
    return () => window.clearInterval(timer);
  }, [load]);

  const undo = ({ id, path }: Entry, force: boolean) => {
    setWorking(true);
    setProblem(null);
    void api.handsUndo(id, force).then(() => say({ text: t("history.undone", { name: nameOf(path) }) }), (why: Refusal) => setProblem({ id, why })).finally(() => { setWorking(false); load(); });
  };
  const shown = history && (all ? history : changes(history)).slice(0, SHOWN);
  const stale = problem?.why.code === "stale" ? history?.find(({ id }) => id === problem.id) : undefined;

  return (
    <Section title={t("history.title")} actions={<Choice bare label={t("history.show")} value={all ? "all" : "changes"} options={[["changes", t("history.changes")], ["all", t("history.all")]]} onPick={(value) => setAll(value === "all")} />}>
      {!shown ? <Bones label={t("checking")} /> : shown.length === 0 ? <Empty title={t("history.none")} text={t("history.noneHint")} /> : (
        <ul className="history">
          {shown.map((entry) => (
            <li key={entry.id}>
              <p><strong>{who(entry.who, t)}</strong> {toolText(language, entry.tool)}<time dateTime={new Date(entry.at).toISOString()}>{moment(entry.at, Date.now(), language)}</time></p>
              <p className="history-path" title={entry.path}>{nameOf(entry.path)}<small>{folderOf(entry.path)}</small></p>
              {entry.to && <p className="history-path" title={entry.to}>{t("history.to")} {nameOf(entry.to)}<small>{folderOf(entry.to)}</small></p>}
              {entry.result !== "done" && <Badge tone="warn">{resultText(language, entry.result)}</Badge>}
              {problem?.id === entry.id && !stale && <Wrong close={{ name: t("close"), run: () => setProblem(null) }}>{refusalText(language, problem.why)}</Wrong>}
              {entry.can_undo && <Button small icon={Undo2} disabled={working} aria-label={`${t("history.undo")} ${entry.path}`} onClick={() => undo(entry, false)}>{t("history.undo")}</Button>}
            </li>
          ))}
        </ul>
      )}
      <Hint>{t("history.hint")}</Hint>
      {stale && (
        <Dialog danger title={t("history.staleTitle", { name: nameOf(stale.path) })} text={t("history.staleAsk")} close={{ name: t("cancel"), run: () => setProblem(null) }}
          actions={<Button kind="danger" onClick={() => undo(stale, true)}>{t("history.force")}</Button>} />
      )}
    </Section>
  );
}
