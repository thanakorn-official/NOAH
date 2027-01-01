/** An API that is connected: which model it uses, and whether programs get it when they do not ask for another. */
import { Badge, Button, Dialog, Field, Logo, Problem, Tile } from "@noah/ui";
import { Unplug } from "@noah/ui/signs";
import { useState } from "react";
import { api, type Api } from "../api";
import type { T } from "../i18n";

export function ApiCard({ item, first, alone, problem, t, run }: { item: Api; first: boolean; alone: boolean; problem: string | null; t: T; run: (work: Promise<void>) => void }) {
  const [model, setModel] = useState(item.model ?? "");
  const [asking, setAsking] = useState(false);
  const keep = (value: string) => {
    if (value.trim() !== (item.model ?? "")) run(api.chooseApiModel(item.id, value));
  };
  return (
    <li className="ai">
      <Tile><Logo of={item.id} name={item.name} size={28} /></Tile>
      <div className="ai-name">
        <h3>{item.name}</h3>
        <p className="address" title={item.url}>{item.url.replace(/^https?:\/\//, "")}</p>
        {first && !alone && <p>{t("api.first")}</p>}
        {item.model ? <Badge dot tone="good">{t("cli.ready")}</Badge> : <Badge dot tone="warn">{t("api.noModel")}</Badge>}
      </div>
      <div className="ai-use">
      {problem && <Problem>{problem}</Problem>}
      <Field label={t("api.model")} value={model} placeholder={t("api.chooseModel")} suggestions={item.models} hint={item.model ? undefined : t("api.modelHint")}
        onChange={(event) => { setModel(event.target.value); if (item.models.includes(event.target.value)) keep(event.target.value); }}
        onBlur={() => keep(model)} onKeyDown={(event) => { if (event.key === "Enter") keep(model); }} />
      </div>
      <div className="ai-do">
        {!first && <Button small onClick={() => run(api.preferApi(item.id))}>{t("api.prefer")}</Button>}
        <Button small kind="quiet" icon={Unplug} aria-label={`${t("api.remove")} ${item.name}`} onClick={() => setAsking(true)}>{t("api.remove")}</Button>
      </div>
      {asking && (
        <Dialog danger title={t("api.removeAsk", { name: item.name })} text={t("api.removeHint")} close={{ name: t("cancel"), run: () => setAsking(false) }}
          actions={<Button kind="danger" onClick={() => { setAsking(false); run(api.disconnectApi(item.id)); }}>{t("api.remove")}</Button>} />
      )}
    </li>
  );
}
