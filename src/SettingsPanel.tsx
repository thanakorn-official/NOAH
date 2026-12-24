import { useState } from "react";
import { api, type Overview, type SelfUpdate, type Settings } from "./api";
import { problemText, type Key, type T } from "./i18n";
import { Switch } from "./Switch";

function selfText(self: SelfUpdate, t: T): string {
  if (self.step === "failed") return t(`self.${self.reason}`);
  if (self.step === "downloading") return t("self.downloading", { version: self.version, percent: self.percent });
  if (self.step === "available" || self.step === "ready") return t(`self.${self.step}`, { version: self.version });
  return t(`self.${self.step}`);
}

function Choice<V extends string>({ label, value, options, onPick }: { label: string; value: V; options: Array<[V, string]>; onPick: (value: V) => void }) {
  return (
    <fieldset className="choice">
      <legend>{label}</legend>
      {options.map(([option, text]) => (
        <label key={option}>
          <input type="radio" name={label} checked={value === option} onChange={() => onPick(option)} />
          <span>{text}</span>
        </label>
      ))}
    </fieldset>
  );
}

export function SettingsPanel({ overview, self, t, onChanged }: { overview: Overview; self: SelfUpdate; t: T; onChanged: () => void }) {
  const { settings } = overview;
  const [failed, setFailed] = useState(false);
  const keep = (work: Promise<void>) => {
    void work.then(() => setFailed(false), () => setFailed(true)).finally(onChanged);
  };
  const change = (part: Partial<Settings>) => keep(api.saveSettings({ ...settings, ...part }));
  const themes = (["auto", "light", "dark"] as const).map((theme): [Settings["theme"], string] => [theme, t(`theme.${theme}` satisfies Key)]);

  return (
    <>
      <h2>{t("settings")}</h2>
      {failed && <p className="problem" role="alert">{problemText(settings.language, "disk")}</p>}
      <Choice label={t("language")} value={settings.language} options={[["th", "ไทย"], ["en", "English"]]} onPick={(language) => change({ language })} />
      <Choice label={t("theme")} value={settings.theme} options={themes} onPick={(theme) => change({ theme })} />
      <Switch label={t("startWithWindows")} hint={t("startHint")} on={overview.startWithWindows} onChange={(on) => keep(api.setStartWithWindows(on))} />
      <Switch label={t("keepRunning")} hint={t("keepHint")} on={settings.keepRunning} onChange={(keepRunning) => change({ keepRunning })} />
      <Switch label={t("updateNoah")} on={settings.updateNoah} onChange={(updateNoah) => change({ updateNoah })} />
      <section className="notes">
        <h3>{t("aboutNoah", { version: overview.version })}</h3>
        <p role="status">{selfText(self, t)}</p>
      </section>
    </>
  );
}
