/** What the AIs did with files, the newest first, and the way back. */
import { Ask, Button, Choice, Hint, Problem as Wrong } from "@noah/ui";
import { Undo2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, type Entry, type Refusal } from "./api";
import { changes, folderOf, nameOf, who } from "./hands";
import { refusalText, resultText, toolText, type Language, type T } from "./i18n";

const EVERY = 3_000;
const SHOWN = 60;

export function HistoryPanel({ language, t }: { language: Language; t: T }) {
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

  const undo = (id: string, force: boolean) => {
    setWorking(true);
    setProblem(null);
    void api.handsUndo(id, force).catch((why: Refusal) => setProblem({ id, why })).finally(() => { setWorking(false); load(); });
  };
  const shown = history && (all ? history : changes(history)).slice(0, SHOWN);
  const today = new Date().toDateString();
  const time = (at: number) => {
    const date = new Date(at);
    const clock = date.toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
    return date.toDateString() === today ? clock : `${date.toLocaleDateString(language, { day: "numeric", month: "short" })} ${clock}`;
  };

  return (
    <>
      <h2>{t("history.title")}</h2>
      <Choice label={t("history.show")} value={all ? "all" : "changes"} options={[["changes", t("history.changes")], ["all", t("history.all")]]} onPick={(value) => setAll(value === "all")} />
      {shown?.length === 0 && <Hint>{t("history.none")}</Hint>}
      <ul className="history">
        {shown?.map((entry) => (
          <li key={entry.id} data-refused={entry.result === "done" ? undefined : ""}>
            <p><strong>{who(entry.who, t)}</strong> {toolText(language, entry.tool)}<time dateTime={new Date(entry.at).toISOString()}>{time(entry.at)}</time></p>
            <p className="history-path" title={entry.path}>{nameOf(entry.path)}<small>{folderOf(entry.path)}</small></p>
            {entry.to && <p className="history-path" title={entry.to}>{t("history.to")} {nameOf(entry.to)}<small>{folderOf(entry.to)}</small></p>}
            {entry.result !== "done" && <p className="history-result">{resultText(language, entry.result)}</p>}
            {problem?.id === entry.id && (problem.why.code === "stale" ? (
              <Ask danger text={t("history.staleAsk")} close={{ name: t("cancel"), run: () => setProblem(null) }}>
                <Button kind="danger" onClick={() => undo(entry.id, true)}>{t("history.force")}</Button>
              </Ask>
            ) : <Wrong>{refusalText(language, problem.why)}</Wrong>)}
            {entry.can_undo && problem?.id !== entry.id && (
              <Button icon={Undo2} disabled={working} aria-label={`${t("history.undo")} ${entry.path}`} onClick={() => undo(entry.id, false)}>{t("history.undo")}</Button>
            )}
          </li>
        ))}
      </ul>
      <Hint>{t("history.hint")}</Hint>
    </>
  );
}
