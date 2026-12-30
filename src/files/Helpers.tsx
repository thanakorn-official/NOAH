/** Which AIs have NOAH's tools for files. */
import { Box, Button, Empty, Hint, Item, Logo, Problem as Wrong, Section, Switch, Tile } from "@noah/ui";
import { useState } from "react";
import { api, type Helper, type Problem } from "../api";
import { problemText, type Language, type T } from "../i18n";

export function Helpers({ helpers, off, language, t, onChanged, onAi }: { helpers: Helper[]; off: boolean; language: Language; t: T; onChanged: () => void; onAi: () => void }) {
  const [working, setWorking] = useState<string | null>(null);
  const [problem, setProblem] = useState<{ id: string; problem: Problem } | null>(null);
  const set = (id: string, on: boolean) => {
    setWorking(id);
    setProblem(null);
    void api.setHelper(id, on).catch((error: Problem) => setProblem({ id, problem: error })).finally(() => { setWorking(null); onChanged(); });
  };
  return (
    <Section title={t("hands.helpers")} hint={t("hands.helpersHint")}>
      {helpers.length === 0 ? <Empty title={t("hands.noHelpers")} text={t("hands.noHelpersHint")}><Button onClick={onAi}>{t("page.ai")}</Button></Empty> : (
        <Box label={t("hands.helpers")}>
          {helpers.map(({ id, name, has }) => (
            <Item key={id} picture={<Tile><Logo of={id} name={name} size={24} /></Tile>} title={name}
              text={<span role="status">{t(working === id ? "hands.working" : off && has !== "none" ? "hands.waits" : `hands.has.${has}`)}</span>}
              end={<Switch bare label={`${t("hands.helpers")}: ${name}`} on={has === "all" ? true : has === "none" ? false : null} disabled={working !== null} onChange={(on) => set(id, on)} />}>
              {problem?.id === id && <Wrong>{problemText(language, problem.problem)}</Wrong>}
            </Item>
          ))}
        </Box>
      )}
      <Hint>{t("hands.chat")}</Hint>
    </Section>
  );
}
