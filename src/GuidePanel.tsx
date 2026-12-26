/** Beside the island while nothing is chosen: how it works, in the order it is done. */
import { Button } from "@noah/ui";
import { Sparkles } from "lucide-react";
import type { Program } from "./api";
import type { Key, T } from "./i18n";

const STEPS: ReadonlyArray<readonly [title: Key, text: Key]> = [["step.pick", "step.pickHint"], ["step.install", "step.installHint"], ["step.open", "step.openHint"]];

export function GuidePanel({ programs, onAi, t }: { programs: Program[]; onAi: () => void; t: T }) {
  const count = programs.filter(({ installed }) => installed).length;
  return (
    <>
      <h2>{t(count > 0 ? "guide.back" : "guide.welcome")}</h2>
      <p className="summary">{count > 0 ? t("guide.count", { count, all: programs.length }) : t("guide.lead")}</p>
      <ol className="steps" aria-label={t("steps")}>
        {STEPS.map(([title, text], index) => (
          <li key={title}>
            <b aria-hidden="true">{index + 1}</b>
            <div><h3>{t(title)}</h3><p>{t(text)}</p></div>
          </li>
        ))}
      </ol>
      <section className="notes">
        <h3>{t("guide.ai")}</h3>
        <p>{t("guide.aiHint")}</p>
        <Button kind="quiet" icon={Sparkles} onClick={onAi}>{t("page.ai")}</Button>
      </section>
    </>
  );
}
