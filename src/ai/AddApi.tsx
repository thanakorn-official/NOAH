/** Connecting an API: a known one asks for its key only, the user's own for its address too. */
import { Button, Dialog, Field, Form, Hint, Problem as Wrong } from "@noah/ui";
import { ExternalLink } from "@noah/ui/signs";
import { useId, useState } from "react";
import { api, type Problem, type Providers } from "../api";
import { problemText, type Language, type T } from "../i18n";

export function AddApi({ preset, language, t, onDone, onClose }: {
  preset: Providers["presets"][number] | undefined; language: Language; t: T; onDone: (name: string) => void; onClose: () => void;
}) {
  const [problem, setProblem] = useState<Problem | null>(null);
  const [trying, setTrying] = useState(false);
  const form = useId();
  const local = preset !== undefined && preset.keyPage === null;

  const connect = (data: FormData) => {
    const text = (name: string) => String(data.get(name) ?? "");
    setTrying(true);
    setProblem(null);
    api.connectApi({ preset: preset?.id ?? null, name: text("name"), url: text("url"), key: text("key") })
      .then(() => onDone(preset?.name ?? (text("name") || text("url"))), (why: Problem) => { setProblem(why); setTrying(false); });
  };

  return (
    <Dialog title={preset ? t("api.connectTo", { name: preset.name }) : t("api.own")} text={preset && <span className="address">{preset.url}</span>} close={{ name: t("close"), run: onClose }}
      actions={<>
        {preset && !local && <Button icon={ExternalLink} onClick={() => void api.openKeyPage(preset.id)}>{t("api.getKey")}</Button>}
        <Button type="submit" form={form} kind="primary" disabled={trying}>{t(trying ? "api.trying" : "api.connect")}</Button>
      </>}>
      <Form id={form} onSend={connect}>
        {!preset && (
          <>
            <Field label={t("api.name")} name="name" maxLength={40} />
            <Field label={t("api.url")} name="url" needed={t("api.urlNeeded")} placeholder="https://example.com/v1" hint={t("api.urlHint")} />
          </>
        )}
        {local ? <Hint>{t("api.localHint", { name: preset.name })}</Hint>
          : <Field label={t(preset ? "api.key" : "api.keyMaybe")} name="key" type="password" needed={preset && t("api.keyNeeded")} hint={t("api.keyHint")} />}
        {problem && <Wrong>{problemText(language, problem)}</Wrong>}
      </Form>
    </Dialog>
  );
}
