/** What the AIs may do with the files of this PC: how much, which AIs, and which other PCs; and what they did. */
import { Bones, Choice, Page, type Toast } from "@noah/ui";
import { useCallback, useEffect, useState } from "react";
import { api, onHands, type Hands } from "../api";
import type { Language, T } from "../i18n";
import { Access } from "./Access";
import { Helpers } from "./Helpers";
import { History } from "./History";
import { Pairs } from "./Pairs";

export function FilesPage({ language, say, t, onAi }: { language: Language; say: (toast: Omit<Toast, "id">) => void; t: T; onAi: () => void }) {
  const [hands, setHands] = useState<Hands | null>(null);
  /** Where there is no room for both beside each other. */
  const [pane, setPane] = useState<"rights" | "history">("rights");
  const load = useCallback(() => { api.hands().then(setHands, () => undefined); }, []);
  useEffect(() => {
    load();
    // Which AIs are on this PC is known once it was looked through.
    void api.lookForProviders(false).then(load, () => undefined);
    const stop = onHands(load);
    return () => { void stop.then((off) => off()); };
  }, [load]);

  return (
    <Page title={t("page.files")} lead={t("hands.lead")}>
      <div className="panes" data-pane={pane}>
        <div className="panes-switch"><Choice bare label={t("page.files")} value={pane} options={[["rights", t("hands.rights")], ["history", t("history.title")]]} onPick={setPane} /></div>
        <div className="pane" data-of-pane="rights">
          {hands ? (
            <>
              <Access rights={hands.rights} language={language} t={t} onChanged={load} />
              <Helpers helpers={hands.helpers} off={hands.rights.level === "off"} language={language} t={t} onChanged={load} onAi={onAi} />
              <Pairs hands={hands} language={language} say={say} t={t} onChanged={load} />
            </>
          ) : <Bones label={t("checking")} />}
        </div>
        <div className="pane" data-of-pane="history"><History language={language} say={say} t={t} /></div>
      </div>
    </Page>
  );
}
