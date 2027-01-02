/** How much of this PC the AIs may touch. */
import { Box, Button, Check, Dialog, Hint, IconButton, Item, Options, Problem as Wrong, Section, Switch, Tile } from "@noah/ui";
import { EyeOff, Folder, FolderCheck, FolderPlus, HardDrive, X } from "@noah/ui/signs";
import { useState } from "react";
import { api, type Level, type Refusal, type Rights } from "../api";
import { refusalText, type Language, type T } from "../i18n";
import { folderOf, nameOf } from "./hands";

export function Access({ rights, language, t, onChanged }: { rights: Rights; language: Language; t: T; onChanged: () => void }) {
  const [asking, setAsking] = useState<"full" | "commands" | null>(null);
  const [problem, setProblem] = useState<Refusal | null>(null);
  const { level, folders, commands } = rights;
  const change = (part: Partial<Rights>) => {
    setAsking(null);
    setProblem(null);
    void api.handsAllow({ ...rights, ...part }).catch(setProblem).finally(onChanged);
  };
  const pick = (next: Level) => {
    if (next === "full" && level !== "full") setAsking("full");
    else change({ level: next });
  };
  const add = () => void api.handsPick().then((path) => {
    if (path) change({ folders: [...folders.filter((folder) => folder.path !== path), { path, edit: false }] });
  });
  const close = { name: t("cancel"), run: () => setAsking(null) };

  return (
    <>
    <Section title={t("hands.access")}>
      <Options label={t("hands.access")} value={level} onPick={pick} options={[
        { value: "off", name: t("hands.off"), text: t("hands.offHint"), icon: EyeOff },
        { value: "folders", name: t("hands.folders"), text: t("hands.foldersHint"), icon: FolderCheck },
        { value: "full", name: t("hands.full"), text: t("hands.fullHint"), icon: HardDrive },
      ]} />
      {problem && <Wrong close={{ name: t("close"), run: () => setProblem(null) }}>{refusalText(language, problem)}</Wrong>}
    </Section>
      {level === "folders" && (
        <Section title={t("hands.folderList")} hint={t("hands.folderListHint")} actions={<Button kind={folders.length === 0 ? "primary" : "plain"} icon={FolderPlus} onClick={add}>{t("hands.addFolder")}</Button>}>
          {folders.length > 0 && (
            <Box label={t("hands.folders")}>
              {folders.map((folder) => (
                <Item key={folder.path} picture={<Tile icon={Folder} />} title={nameOf(folder.path)} text={folderOf(folder.path)}
                  end={<>
                    <Check checked={folder.edit} onChange={(event) => change({ folders: folders.map((one) => (one === folder ? { ...one, edit: event.target.checked } : one)) })}>{t("hands.edit")}</Check>
                    <IconButton small kind="quiet" icon={X} name={`${t("hands.dropFolder")} ${folder.path}`} onClick={() => change({ folders: folders.filter((one) => one !== folder) })} />
                  </>} />
              ))}
            </Box>
          )}
        </Section>
      )}
      <Section title={t("hands.care")}>
      {level !== "off" && (
        <Box plain><Switch label={t("hands.commands")} hint={t("hands.commandsHint")} on={commands} onChange={(on) => (on ? setAsking("commands") : change({ commands: false }))} /></Box>
      )}
      <Hint>{t("hands.sent")} {t("hands.closed")}</Hint>
      {asking === "full" && (
        <Dialog danger title={t("hands.fullTitle")} text={t("hands.fullAsk")} close={close} actions={<Button kind="danger" onClick={() => change({ level: "full" })}>{t("hands.fullYes")}</Button>} />
      )}
      {asking === "commands" && (
        <Dialog danger title={t("hands.commandsTitle")} text={t("hands.commandsAsk")} close={close} actions={<Button kind="danger" onClick={() => change({ commands: true })}>{t("hands.commandsYes")}</Button>} />
      )}
      </Section>
    </>
  );
}
