/** Every component on one page, to look at while changing them: `pnpm gallery`. */
import "../ui.css";
import "./gallery.css";
import { Download, RefreshCw, Settings, Trash2 } from "lucide-react";
import { useState, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { About, Actions, Ask, Button, Card, Choice, Field, Hint, IconButton, Keys, Logo, LOGOS, Mark, MARK_NAMES, Meters, Moai, MOAIS, Panel, Problem, QrCode, Switch } from "../src";

type Theme = "auto" | "light" | "dark";
const COLOURS = ["sky", "panel", "field", "hover", "line", "ink", "ink-2", "stone-light", "stone-dark", "slab", "accent", "danger", "danger-soft", "live", "cut"];

function Part({ name, children }: { name: string; children: ReactNode }) {
  return <section><h2>{name}</h2>{children}</section>;
}

function Gallery() {
  const [theme, setTheme] = useState<Theme>("auto");
  const [on, setOn] = useState(true);
  document.documentElement.dataset.theme = theme;
  return (
    <main>
      <Part name="Choice"><Choice label="ธีม" value={theme} options={[["auto", "ตาม Windows"], ["light", "สว่าง"], ["dark", "มืด"]]} onPick={setTheme} /></Part>
      <Part name="Button">
        <Actions>
          <Button kind="primary" icon={Download}>ติดตั้ง</Button>
          <Button icon={RefreshCw} turning>กำลังตรวจ</Button>
          <Button disabled>กดไม่ได้</Button>
          <Button aria-pressed>เลือกอยู่</Button>
          <Button kind="danger">ถอนการติดตั้ง</Button>
          <IconButton name="ตั้งค่า" icon={Settings} />
        </Actions>
        <Button kind="quiet" icon={Trash2}>ถอนการติดตั้ง</Button>
      </Part>
      <Part name="Switch"><Switch label="เปิดพร้อม Windows" hint="เปิดเงียบ ๆ ในแถบไอคอนข้างนาฬิกา" on={on} onChange={setOn} /><Switch label="หลายอย่างที่ตั้งไว้ไม่เหมือนกัน" on={null} onChange={setOn} /></Part>
      <Part name="Field"><Field label="โมเดล" placeholder="เลือกหรือพิมพ์ชื่อโมเดล" suggestions={["small", "big"]} hint="เลือกโมเดลก่อน โปรแกรมอื่นจึงจะใช้ได้" /></Part>
      <Part name="Hint, Problem"><Hint>คำอธิบายสั้น ๆ ข้างสิ่งที่มันอธิบาย</Hint><Problem>ต่อ GitHub ไม่ได้ เช็กอินเทอร์เน็ตแล้วลองใหม่</Problem></Part>
      <Part name="Ask">
        <Ask title="รุ่นเดิมยังอยู่ในเครื่อง" text="ถอนออกเพื่อไม่ให้สองโปรแกรมแย่งปุ่มลัดกัน"><Button>ถอนรุ่นเดิม</Button></Ask>
        <Ask danger text="ถอน Cast ออกจากเครื่องนี้?"><Button kind="danger">ถอนการติดตั้ง</Button><Button>ยกเลิก</Button></Ask>
      </Part>
      <Part name="Meters"><Meters items={[{ name: "5 ชั่วโมง", percent: 47, note: "รีเซ็ต 01:50" }, { name: "30 วัน", percent: 100, note: "รีเซ็ต 12 ม.ค." }, { name: "7 วัน", percent: 4 }]} /></Part>
      <Part name="Moai">
        <div className="stones">
          {MOAIS.map((name) => <Moai key={name} of={name} size={112} />)}
          {MOAIS.map((name) => <Moai key={name} of={name} size={32} />)}
          <Moai of="chat" size={112} state="ghost" />
          <Moai of="chat" size={112} filled={40} />
          <Moai of="noah" size={112} filled={64} tone="live" />
          <Moai of="noah" size={112} filled={12} tone="cut" />
        </div>
      </Part>
      <Part name="Mark"><div className="stones">{MARK_NAMES.map((name) => <Mark key={name} of={name} size={64} />)}</div></Part>
      <Part name="About"><About of="battery" name="NOAH Battery" version="1.2.0" language="th" licence="MIT License" parts={() => Promise.resolve("react 19 (MIT)")} /></Part>
      <Part name="Logo"><ul className="logos">{[...Object.keys(LOGOS), "own"].map((id) => <li key={id}><Logo of={id} size={32} />{id}</li>)}</ul></Part>
      <Part name="Keys"><Keys keys={["Alt", "Shift", "V"]} /></Part>
      <Part name="QrCode"><QrCode size={21} dots={Array.from({ length: 441 }, (_, i) => (i * i) % 7 < 3)} label="ตัวอย่าง" /></Part>
      <Part name="Panel"><Panel title="ตั้งค่า" close={{ name: "ปิดตั้งค่า", run() {} }}><p>พื้นที่วางการตั้งค่า</p></Panel></Part>
      <Part name="Card">
        <div style={{ width: 340 }}>
          <Card of="battery" title="เฉลี่ย 52%" text="4 อุปกรณ์" onFit={() => undefined} onClose={() => undefined}>
            <ul className="ui-rows"><li><span>MX Master 3S<small>ใกล้หมด</small></span><b>12%</b></li><li><span>Keychron K3</span><b>55%</b></li></ul>
          </Card>
        </div>
      </Part>
      <Part name="Colours"><ul className="colours">{COLOURS.map((name) => <li key={name}><span style={{ background: `var(--${name})` }} />{name}</li>)}</ul></Part>
    </main>
  );
}

createRoot(document.getElementById("root") as HTMLElement).render(<Gallery />);
