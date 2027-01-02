/** How NOAH looks and works, its own updates, and who made it all. */
import { About, Box, Choice, Columns, Item, Moai, Page, Section, Switch, Updates, type SelfUpdate, type Toast } from "@noah/ui";
import licence from "../../LICENSE?raw";
import { api, type Overview, type Settings } from "../api";
import { problemText, type Key, type T } from "../i18n";
import { statueOf } from "../programs/pictures";

const notices = () => import("../../THIRD_PARTY_NOTICES.txt?raw").then((file) => file.default);

export function SettingsPage({ overview, self, t, save, say, onChanged }: {
  overview: Overview; self: SelfUpdate; t: T; save: (part: Partial<Settings>) => void; say: (toast: Omit<Toast, "id">) => void; onChanged: () => void;
}) {
  const { settings, programs, version, startWithWindows } = overview;
  const { language } = settings;
  const themes = (["auto", "light", "dark"] as const).map((theme): [Settings["theme"], string] => [theme, t(`theme.${theme}` satisfies Key)]);
  const start = (on: boolean) => void api.setStartWithWindows(on).catch(() => say({ text: problemText(language, "disk"), tone: "danger" })).finally(onChanged);

  return (
    <Page title={t("settings")}>
      <Columns>
      <Section title={t("settings.look")}>
        <Box plain>
          <Choice row label={t("theme")} value={settings.theme} options={themes} onPick={(theme) => save({ theme })} />
          <Choice row label={t("language")} value={language} options={[["th", "ไทย"], ["en", "English"]]} onPick={(next) => save({ language: next })} />
        </Box>
      </Section>
      <Section title={t("settings.updates")}>
        <Updates of={statueOf("noah")} name="NOAH" version={version} language={language} update={self} auto={settings.updateNoah} onAuto={(updateNoah) => save({ updateNoah })} onCheck={() => void api.check()} onInstall={() => void api.installSelfUpdate()} />
      </Section>
      <Section title={t("settings.work")}>
        <Box plain>
          <Switch label={t("startWithWindows")} hint={t("startHint")} on={startWithWindows} onChange={start} />
          <Switch label={t("keepRunning")} hint={t("keepHint")} on={settings.keepRunning} onChange={(keepRunning) => save({ keepRunning })} />
          <Switch label={t("oneTray")} hint={t("oneTrayHint")} on={settings.oneTray} onChange={(oneTray) => save({ oneTray })} />
        </Box>
      </Section>
      <Section title={t("settings.about")}>
        <About of={statueOf("noah")} name="NOAH" version={version} language={language} licence={licence} parts={notices} note={t("about.trademarks")} />
      </Section>
      <Section wide title={t("about.programs")} hint={t("about.programsHint")}>
        <Box grid label={t("about.programs")}>
          {programs.map((program) => <Item key={program.id} picture={<Moai of={statueOf(program.id)} size={40} />} title={<>{program.name} <span className="versions">{program.installed ?? t("state.get")}</span></>} text={program.short[language]} />)}
        </Box>
      </Section>
      </Columns>
    </Page>
  );
}
