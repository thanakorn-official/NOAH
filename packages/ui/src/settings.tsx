/** What every program can be set to and how it keeps itself new: the same page, in the same words, in all of them. */
import type { ReactNode } from "react";
import { About } from "./About";
import { Button } from "./Button";
import { Choice, Switch } from "./controls";
import { Box, Columns, Item, Page, Section } from "./page";
import { Moai, Progress } from "./pictures";
import type { Statue } from "./statues/statue";

/** The newer version of a program itself, as noah-kit tells of it. */
export type SelfUpdate =
  | { step: "idle" | "checking" | "upToDate" }
  | { step: "available" | "ready"; version: string; notes: string }
  | { step: "downloading"; version: string; percent: number }
  | { step: "failed"; reason: "offline" | "signature" | "install" };

const WORDS = {
  th: {
    settings: "ตั้งค่า", close: "ปิดตั้งค่า", work: "การทำงาน", look: "หน้าตา", language: "ภาษา", updates: "อัปเดต", about: "เกี่ยวกับ {name}",
    start: "เปิดพร้อม Windows", startHint: "เปิดเงียบ ๆ ในแถบไอคอนข้างนาฬิกา",
    auto: "อัปเดต {name} อัตโนมัติ", autoHint: "โหลดไว้ให้ก่อน แล้วติดตั้งตอนที่คุณปิดหน้าต่าง", check: "ตรวจอัปเดต", update: "อัปเดตเป็น {version}",
    idle: "ยังไม่ได้ตรวจ", checking: "กำลังตรวจอัปเดต", upToDate: "เป็นเวอร์ชันล่าสุดแล้ว", available: "มีเวอร์ชัน {version}", ready: "เวอร์ชัน {version} พร้อมติดตั้ง", downloading: "กำลังโหลด {version} {percent}%",
    offline: "ตรวจไม่ได้ เช็กอินเทอร์เน็ตแล้วลองใหม่", signature: "ไม่ได้ติดตั้ง เพราะลายเซ็นของไฟล์ไม่ตรงกับของ NOAH", install: "เปิดตัวติดตั้งไม่ได้ ลองใหม่อีกครั้ง",
  },
  en: {
    settings: "Settings", close: "Close settings", work: "How it runs", look: "Look", language: "Language", updates: "Updates", about: "About {name}",
    start: "Start with Windows", startHint: "Starts quietly, next to the clock.",
    auto: "Update {name} automatically", autoHint: "It is downloaded ahead, and installed when you close the window.", check: "Check for updates", update: "Update to {version}",
    idle: "Not checked yet", checking: "Checking for updates", upToDate: "You have the latest version", available: "Version {version} is out", ready: "Version {version} is ready to install", downloading: "Downloading {version} {percent}%",
    offline: "Could not check. Check your internet connection and try again.", signature: "Not installed: the file is not signed by NOAH.", install: "The installer did not start. Try again.",
  },
} as const;
const fill = (text: string, values: Record<string, string | number>) => text.replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? ""));

interface Program { of: Statue; name: string; version: string; language: "th" | "en" }
interface Updating {
  update: SelfUpdate;
  /** Whether it goes on by itself. */
  auto: boolean; onAuto: (on: boolean) => void;
  onCheck: () => void; onInstall: () => void;
}

/** The version that is here and the one that is newer, in a box. */
export function Updates({ of, name, version, language, update, auto, onAuto, onCheck, onInstall }: Program & Updating) {
  const words = WORDS[language];
  const newer = update.step === "available" || update.step === "ready";
  const text = update.step === "failed" ? words[update.reason] : fill(words[update.step], { ...update });
  return (
    <Box plain>
      <Item plain picture={<Moai of={of} size={40} />} title={`${name} ${version}`} text={update.step === "downloading" ? undefined : <span role="status">{text}</span>}
        end={update.step === "downloading" ? <Progress text={text} percent={update.percent} />
          : newer ? <Button kind="primary" onClick={onInstall}>{fill(words.update, { version: update.version })}</Button>
            : <Button disabled={update.step === "checking"} onClick={onCheck}>{words.check}</Button>} />
      <Switch label={fill(words.auto, { name })} hint={words.autoHint} on={auto} onChange={onAuto} />
    </Box>
  );
}

/** The settings of a program on a page of their own. What only this program has comes first, as `Section`s in
 *  `children`; `work` is for more switches on how it runs, and `rest` for what is seldom needed. */
export function Settings({ of, name, version, language, onLanguage, start, work, rest, licence, parts, note, onClose, children, ...updating }: Program & Updating & {
  onLanguage: (language: "th" | "en") => void;
  /** Left out by a program that has nothing to do before it is opened. */
  start?: { on: boolean; onChange: (on: boolean) => void };
  work?: ReactNode; rest?: ReactNode;
  licence: string; parts: () => Promise<string>; note?: string;
  /** Left out where the settings are one of the places of a `Shell`. */
  onClose?: () => void; children?: ReactNode;
}) {
  const words = WORDS[language];
  const program = { of, name, version, language };
  return (
    <Page title={words.settings} {...(onClose ? { close: { name: words.close, run: onClose } } : {})}>
      <Columns>
      {children}
      <Section title={start ? words.work : words.look}>
        <Box plain>
          {work}
          {start && <Switch label={words.start} hint={words.startHint} on={start.on} onChange={start.onChange} />}
          <Choice row label={words.language} value={language} options={[["th", "ไทย"], ["en", "English"]]} onPick={onLanguage} />
        </Box>
      </Section>
      <Section title={words.updates}><Updates {...program} {...updating} /></Section>
      {rest}
      <Section wide title={fill(words.about, { name })}><About {...program} licence={licence} parts={parts} {...(note ? { note } : {})} /></Section>
      </Columns>
    </Page>
  );
}
