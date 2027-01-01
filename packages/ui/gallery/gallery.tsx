/** Every component on one page, to look at while changing them: `pnpm gallery`. */
import "../ui.css";
import "./gallery.css";
import { ArrowDown, Boxes, Check as Tick, Copy, Download, Ellipsis, FolderOpen, Info, Pencil, RefreshCw, Search, Settings as Gear, ShieldCheck, SlidersHorizontal, Trash2, TriangleAlert, Wallet, X } from "../src/signs";
import { useState, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import {
  About, Actions, Ask, Badge, Bones, Box, Bubble, Button, Card, Check, Choice, CopyButton, Dialog, Empty, Field, Finder, Form, Frame, Hint, IconButton, Item, Keys, Latest, Ledge, Logo, LOGOS, Menu, Meters, Moai, Note,
  Options, Page, Panel, Popover, Problem, Progress, QrCode, SearchField, Section, Select, Settings, Several, Shelf, Shell, Side, Stand, Stats, Switch, TextArea, Thinking, Tile, Toasts, useFollow, useToasts,
} from "../src";
import { Markdown } from "../src/markdown";
import * as signs from "../src/signs";
import * as statues from "../src/statues";

type Theme = "auto" | "light" | "dark";
const COLOURS = ["sunken", "ground", "surface", "raised", "line", "line-2", "edge", "ink", "ink-2", "ink-3", "accent", "accent-soft", "good", "good-soft", "warn", "warn-soft", "danger", "danger-soft", "live", "cut", "ledge", "ledge-front"];
const SIZES = [["xs", 12.5], ["sm", 13.5], ["md", 15], ["lg", 18], ["xl", 22], ["2xl", 30], ["3xl", 44]] as const;
const DISTANCES = [4, 8, 12, 16, 20, 24, 32, 48];
const nothing = () => undefined;
const ALL = Object.entries(statues);
const COPY = { name: "คัดลอก", done: "คัดลอกแล้ว", icon: Copy, doneIcon: Tick };
const ANSWER = "ฟอร์มส่งไปที่ `/contact` แล้วไฟล์ **contact.js** ส่งต่อเข้าอีเมลของร้าน\n\n1. อ่านค่าจากฟอร์ม\n2. ส่งเข้าอีเมล\n\n```js\nawait mail.send({ to, text });\n```\n\n| หน้า | สถานะ |\n|---|---|\n| เมนู | เสร็จ |\n| ติดต่อ | [กำลังทำ](https://example.com) |";

function Part({ name, wide, children }: { name: string; wide?: boolean; children: ReactNode }) {
  return <section data-wide={wide ? "" : undefined}><h2>{name}</h2>{children}</section>;
}

/** A conversation that rolls: it follows its end, and has a way back once the reader went far from it. */
function Talk() {
  const [asked, setAsked] = useState(1);
  const { talk, far, toEnd } = useFollow<HTMLDivElement>(asked, []);
  return (
    <>
      <div className="talk" ref={talk} role="log" tabIndex={0} aria-label="บทสนทนา">
        {Array.from({ length: asked }, (_, at) => <div key={at}><Bubble>ฟอร์มติดต่อส่งข้อความไปที่ไหน</Bubble><Markdown text={ANSWER} copy={COPY} onLink={nothing} /></div>)}
        <Thinking>กำลังคิด</Thinking>
        {far && <Latest icon={ArrowDown} name="ไปที่ข้อความล่าสุด" run={toEnd} />}
      </div>
      <Button onClick={() => setAsked(asked + 1)}>ถามอีกครั้ง</Button>
    </>
  );
}

function Gallery() {
  const [theme, setTheme] = useState<Theme>("auto");
  const [on, setOn] = useState(true);
  const [level, setLevel] = useState<"look" | "edit" | null>("edit");
  const [place, setPlace] = useState<"programs" | "money" | "settings">("programs");
  const [side, setSide] = useState(true);
  const [open, setOpen] = useState<"question" | "danger" | "form" | "find" | null>(null);
  const [words, setWords] = useState("");
  const [language, setLanguage] = useState<"th" | "en">("th");
  const [set, setSet] = useState(false);
  const { toasts, say, drop } = useToasts();
  document.documentElement.dataset.theme = theme;
  const close = { name: "ปิด", run: () => setOpen(null) };
  return (
    <main>
      <Part name="Choice">
        <Choice label="ธีม" value={theme} options={[["auto", "ตาม Windows"], ["light", "สว่าง"], ["dark", "มืด"]]} onPick={setTheme} />
        <Choice row label="ธีม" hint="ใช้กับ NOAH เท่านั้น" value={theme} options={[["auto", "ตาม Windows"], ["light", "สว่าง"], ["dark", "มืด"]]} onPick={setTheme} />
      </Part>
      <Part name="Button, CopyButton">
        <Actions>
          <Button kind="primary" icon={Download}>ติดตั้ง</Button>
          <Button kind="soft" icon={Download}>อัปเดต</Button>
          <Button icon={RefreshCw} turning>กำลังตรวจ</Button>
          <Button disabled>กดไม่ได้</Button>
          <Button aria-pressed>เลือกอยู่</Button>
          <Button kind="danger">ถอนการติดตั้ง</Button>
          <IconButton name="ตั้งค่า" icon={Gear} />
          <IconButton kind="quiet" name="ตั้งค่า" icon={Gear} />
        </Actions>
        <Actions><Button small kind="primary">เปิด</Button><Button small>รายละเอียด</Button><CopyButton small icon={Copy} doneIcon={Tick} text="NOAH" name="คัดลอก" done="คัดลอกแล้ว" /></Actions>
        <Button kind="quiet" flush icon={FolderOpen}>เปิดโฟลเดอร์</Button>
        <Button kind="quiet" flush tone="danger" icon={Trash2}>ถอนการติดตั้ง</Button>
      </Part>
      <Part name="Menu, Popover, Several">
        <Actions>
          <Menu bare name="ทำอะไรกับโปรเจกต์นี้ได้" kind="quiet" icon={Ellipsis} items={[
            { name: "เปิดโฟลเดอร์", icon: FolderOpen, run: nothing }, { name: "เปลี่ยนชื่อ", icon: Pencil, run: nothing }, null,
            { name: "ย้ายไปถังขยะ", hint: "กู้คืนได้จากถังขยะของ Windows", icon: Trash2, tone: "danger", run: nothing },
          ]} />
          <Popover name="ตัวเลือก" icon={SlidersHorizontal}>
            <Choice label="สถานะ" value="all" options={[["all", "ทั้งหมด"], ["on", "เปิด"], ["off", "ปิด"]]} onPick={nothing} />
          </Popover>
        </Actions>
        <Several text="เลือก 3 โปรเจกต์" close={{ name: "เลิกเลือก", run: nothing }} closeIcon={X}><Button small icon={FolderOpen}>เปิด</Button><Button small kind="quiet" tone="danger" icon={Trash2}>เอาออก</Button></Several>
      </Part>
      <Part name="Dialog, Toasts, Finder">
        <Actions>
          <Button onClick={() => setOpen("question")}>คำถาม</Button><Button onClick={() => setOpen("danger")}>คำเตือน</Button><Button onClick={() => setOpen("form")}>ฟอร์ม</Button><Button icon={Search} onClick={() => setOpen("find")}>ค้นหา</Button>
          <Button onClick={() => say({ text: "อัปเดต Chat แล้ว", action: { name: "เปิด", run: nothing } })}>ข้อความ</Button><Button onClick={() => say({ text: "คัดลอกไม่สำเร็จ", tone: "danger" })}>ข้อความผิดพลาด</Button>
        </Actions>
        {open === "question" && <Dialog title="อัปเดต 3 โปรแกรม" text="Chat, Deck และ Battery จะปิดเองแล้วเปิดใหม่" close={close} actions={<Button kind="primary">อัปเดต</Button>} />}
        {open === "danger" && <Dialog danger title="ถอน Cast ออกจากเครื่องนี้?" text="การตั้งค่าของ Cast จะหายไป" close={close} actions={<Button kind="danger">ถอนการติดตั้ง</Button>} />}
        {open === "form" && <Dialog title="เพิ่มเซิร์ฟเวอร์ของตัวเอง" close={close} actions={<Button type="submit" form="server" kind="primary">บันทึก</Button>}>
          <Form id="server" onSend={() => { setOpen(null); say({ text: "เพิ่มเซิร์ฟเวอร์แล้ว" }); }}><Field label="ชื่อ" needed="ใส่ชื่อที่จะเห็นในรายการ" /><Field label="ที่อยู่" placeholder="http://localhost:11434/v1" needed="ใส่ที่อยู่ของเซิร์ฟเวอร์" /></Form>
        </Dialog>}
        {open === "find" && <Finder label="ค้นหาโปรแกรมหรือคำสั่ง" nothing="ไม่พบ" onClose={() => setOpen(null)} items={ALL.map(([name, statue]) => ({ id: name, kind: "โปรแกรม", title: name, hint: "เปิด", picture: <Moai of={statue} size={30} />, run: nothing }))} />}
        <Toasts toasts={toasts} closeName="ปิด" onDrop={drop} />
      </Part>
      <Part name="Switch, Check"><Switch label="เปิดพร้อม Windows" hint="เปิดเงียบ ๆ ในแถบไอคอนข้างนาฬิกา" on={on} onChange={setOn} /><Switch label="หลายอย่างที่ตั้งไว้ไม่เหมือนกัน" on={null} onChange={setOn} /><Check checked={on} onChange={(event) => setOn(event.target.checked)}>จำไว้ในเครื่องนี้</Check></Part>
      <Part name="Options"><Options label="ระดับ" value={level} onPick={setLevel} options={[{ value: "look", name: "อ่านอย่างเดียว", text: "เปิดดูไฟล์ในโฟลเดอร์ที่เลือก", icon: Info }, { value: "edit", name: "อ่านและแก้ไข", text: "แก้และสร้างไฟล์ในโฟลเดอร์ที่เลือก", icon: ShieldCheck }]} /></Part>
      <Part name="Form, Field, Select, TextArea, SearchField">
        <SearchField label="ค้นหาพอร์ตหรือโปรแกรม" value={words} onChange={setWords} />
        <Field label="โมเดล" placeholder="เลือกหรือพิมพ์ชื่อโมเดล" suggestions={["small", "big"]} hint="เลือกโมเดลก่อน โปรแกรมอื่นจึงจะใช้ได้" />
        <Select label="ถาม" value="claude" options={[["claude", "Claude Code"], ["codex", "Codex"]]} onPick={nothing} />
        <TextArea label="คำถาม" placeholder="เดือนนี้ใช้เยอะกว่าปกติตรงไหน" />
      </Part>
      <Part name="Hint, Problem, Badge">
        <Hint>คำอธิบายสั้น ๆ ข้างสิ่งที่มันอธิบาย</Hint>
        <Problem>ต่อ GitHub ไม่ได้ เช็กอินเทอร์เน็ตแล้วลองใหม่</Problem>
        <Actions><Badge>ทั่วไป</Badge><Badge tone="accent">มีรุ่นใหม่</Badge><Badge tone="good">เสร็จแล้ว</Badge><Badge tone="warn">ใกล้เต็ม</Badge><Badge tone="danger">ใช้ไม่ได้</Badge><Badge dot tone="good">เชื่อมแล้ว</Badge><Badge dot>ยังไม่เชื่อม</Badge></Actions>
      </Part>
      <Part name="Note">
        <Note tone="accent" icon={Download} title="มีรุ่นใหม่ 3 โปรแกรม" text="Chat, Deck และ Battery"><Button kind="primary">อัปเดตทั้งหมด</Button></Note>
        <Note tone="warn" icon={TriangleAlert} title="เครื่องนี้ออฟไลน์" text="ยังเปิดโปรแกรมได้ตามปกติ" close={close} />
        <Note icon={Info} title="ข้อมูลอยู่ในเครื่องนี้" text="ไม่มีอะไรถูกส่งออกไป" />
      </Part>
      <Part name="Ask">
        <Ask title="รุ่นเดิมยังอยู่ในเครื่อง" text="ถอนออกเพื่อไม่ให้สองโปรแกรมแย่งปุ่มลัดกัน"><Button>ถอนรุ่นเดิม</Button></Ask>
        <Ask danger text="ถอน Cast ออกจากเครื่องนี้?" close={close}><Button kind="danger">ถอนการติดตั้ง</Button></Ask>
      </Part>
      <Part name="Box, Item, Tile">
        <Box label="AI">
          <Item picture={<Tile><Logo of="claude" size={22} /></Tile>} title="Claude Code" text="รุ่น 2.1" end={<Badge dot tone="good">เชื่อมแล้ว</Badge>} />
          <Item picture={<Tile off><Logo of="gemini" size={22} /></Tile>} title="Gemini CLI" text="ยังไม่มีในเครื่อง" end={<Button small>ติดตั้ง</Button>} />
        </Box>
        <Box plain><Switch label="อัปเดตเอง" on={on} onChange={setOn} /><Switch label="แจ้งเตือน" on={!on} onChange={(next) => setOn(!next)} /></Box>
      </Part>
      <Part name="Stats, Meters">
        <Stats items={[{ name: "รายรับ", value: "42,000" }, { name: "รายจ่าย", value: "31,250", note: "น้อยกว่าเดือนก่อน 8%" }]} />
        <Meters items={[{ name: "5 ชั่วโมง", percent: 47, note: "รีเซ็ต 01:50" }, { name: "30 วัน", percent: 100, note: "รีเซ็ต 12 ม.ค." }, { name: "7 วัน", percent: 82 }]} />
      </Part>
      <Part name="Bubble, Thinking, Latest, Markdown"><Talk /></Part>
      <Part name="Progress"><Progress text="กำลังโหลด 62%" percent={62} /><Progress text="กำลังติดตั้ง" /></Part>
      <Part name="Bones, Empty">
        <Bones count={2} label="กำลังโหลด" />
        <Empty picture={<Moai of={statues.noah} size={132} />} title="ยังไม่มีประวัติ" text="เมื่อ AI อ่านหรือแก้ไฟล์ รายการจะขึ้นที่นี่"><Button>เปิดดูวิธีใช้</Button></Empty>
      </Part>
      <Part name="Card">
        <div style={{ width: 340 }}>
          <Card of={statues.battery} title="เฉลี่ย 52%" text="4 อุปกรณ์" onFit={nothing} onClose={nothing}>
            <ul className="ui-rows"><li><span>MX Master 3S<small>ใกล้หมด</small></span><b>12%</b></li><li><span>Keychron K3</span><b>55%</b></li></ul>
          </Card>
        </div>
      </Part>
      <Part name="Panel"><Panel title="ตั้งค่า" close={{ name: "ปิดตั้งค่า", run: nothing }}><p>พื้นที่วางการตั้งค่า</p></Panel></Part>
      <Part name="Shell, Page, Section, Side" wide>
        <div className="window">
          <Shell brand={<><Moai of={statues.noah} size={38} /><span>NOAH</span></>} search={{ name: "ค้นหา", keys: "Ctrl K", icon: Search, run: () => setOpen("find") }} label="เมนูหลัก" skip="ข้ามไปที่เนื้อหา" at={place} onGo={setPlace}
            places={[{ id: "programs", name: "โปรแกรม", icon: Boxes, count: 3, counted: "มีรุ่นใหม่ 3" }, { id: "money", name: "การเงิน", icon: Wallet }]} foot={[{ id: "settings", name: "ตั้งค่า", icon: Gear }]}>
            <Page title="โปรแกรม" lead="เปิด ติดตั้ง และอัปเดตโปรแกรมทั้งหมดจากที่นี่" actions={<Button short icon={RefreshCw}>ตรวจอัปเดต</Button>}>
              <Section title="โปรแกรมหลัก" also="Extensions" hint="ใช้ AI ที่เชื่อมไว้ใน NOAH"><Actions><Button onClick={() => setSide(true)}>รายละเอียด</Button></Actions></Section>
            </Page>
            {side && <Side of="chat" title="Chat" close={{ name: "ปิดรายละเอียด", run: () => setSide(false) }}><Hint>เพิ่มเติมเกี่ยวกับสิ่งที่เลือก</Hint><Button kind="primary">เปิด</Button></Side>}
          </Shell>
        </div>
      </Part>
      <Part name="Frame, Settings" wide>
        <div className="window">
          <Frame of={statues.battery} name="Battery" at={String(set)} top={<><SearchField label="ค้นหา" value={words} onChange={setWords} /><IconButton icon={Gear} name="ตั้งค่า" aria-pressed={set} onClick={() => setSet(!set)} /></>}
            beside={{ label: "ข้าง ๆ", content: <Page title="ข้าง ๆ"><Hint>แผ่นที่สองของหน้าต่าง</Hint></Page> }}>
            {set ? (
              <Settings of={statues.battery} name="Battery" version="1.5.0" language={language} onLanguage={setLanguage} start={{ on, onChange: setOn }} work={<Switch label="ปิดหน้าต่างแล้วยังเตือนอยู่" on={on} onChange={setOn} />}
                update={{ step: "ready", version: "1.6.0", notes: "" }} auto={on} onAuto={setOn} onCheck={nothing} onInstall={nothing} licence="MIT License" parts={() => Promise.resolve("react 19 (MIT)")} onClose={() => setSet(false)} />
            ) : <Page title="แบตพอทุกตัว" lead="เฉลี่ย 68% จาก 4 อุปกรณ์"><Hint>หน้าเดียวของโปรแกรมเล็ก</Hint></Page>}
          </Frame>
        </div>
      </Part>
      <Part name="Shelf, Stand" wide>
        <Shelf label="โปรแกรม" place={170}>
          <Stand picture={<Moai of={statues.workspace} unit={62} />} text={<><b>AI Workspace</b><small>สั่งทีม AI ให้ทำงานแทน</small></>} onPick={nothing}><Button small>เปิด</Button></Stand>
          <Stand picture={<Moai of={statues.chat} unit={62} />} text={<><b>Chat</b><Badge tone="accent">มีอัปเดต</Badge></>} onPick={nothing}><Button small>เปิด</Button></Stand>
          <Stand picture={<Moai of={statues.deck} unit={62} filled={55} />} text={<><b>Deck</b></>}><Progress text="กำลังโหลด 55%" percent={55} /></Stand>
          <Stand picture={<Moai of={statues.keeptang} unit={62} state="ghost" />} text={<><b>KeepTang</b><small>กำลังทำ</small></>} />
          <Stand picture={<Moai of={statues.batteryFull} empty={statues.batteryEmpty} filled={40} unit={62} />} text={<><b>40%</b><small>Keychron K3</small></>} />
        </Shelf>
      </Part>
      <Part name="Moai, Ledge" wide>
        <div className="stones">{ALL.map(([name, statue]) => <Moai key={name} of={statue} unit={44} />)}</div>
        <div className="stones">{ALL.map(([name, statue]) => <Moai key={name} of={statue} size={40} />)}</div>
        <Ledge><Moai of={statues.noah} unit={70} /></Ledge>
      </Part>
      <Part name="Signs" wide><ul className="signs">{Object.entries(signs).filter(([name]) => !name.startsWith("Lucide")).map(([name, Sign]) => <li key={name} title={name}><Sign size={22} /></li>)}</ul></Part>
      <Part name="About"><About of={statues.battery} name="Battery" version="1.2.0" language="th" licence="MIT License" parts={() => Promise.resolve("react 19 (MIT)")} /></Part>
      <Part name="Logo"><ul className="logos">{[...Object.keys(LOGOS), "own"].map((id) => <li key={id}><Logo of={id} size={32} />{id}</li>)}</ul></Part>
      <Part name="Keys, QrCode"><Keys keys={["Alt", "Shift", "V"]} /><QrCode size={21} dots={Array.from({ length: 441 }, (_, i) => (i * i) % 7 < 3)} label="ตัวอย่าง" /></Part>
      <Part name="Distances"><ul className="sizes">{DISTANCES.map((size, i) => <li key={size}><span className="gap" style={{ width: `var(--s-${i + 1})` }} /><small>{i + 1}, {size}</small></li>)}</ul></Part>
      <Part name="Sizes"><ul className="sizes">{SIZES.map(([name, size]) => <li key={name}><span style={{ fontSize: `var(--t-${name})` }}>ที่นี่มีโมอาย</span><small>{name}, {size}</small></li>)}</ul></Part>
      <Part name="Colours"><ul className="colours">{COLOURS.map((name) => <li key={name}><span style={{ background: `var(--${name})` }} />{name}</li>)}</ul></Part>
    </main>
  );
}

createRoot(document.getElementById("root") as HTMLElement).render(<Gallery />);
