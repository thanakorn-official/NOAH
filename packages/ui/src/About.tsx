import { useState } from "react";
import { Moai } from "./pictures";
import type { Statue } from "./statues/statue";

const WORDS = {
  th: {
    version: "เวอร์ชัน {version}", made: "ออกแบบและพัฒนาโดย Thanakorn Ruenayu",
    mit: "ใช้ แก้ไข และแจกต่อได้ฟรีตามสัญญาอนุญาต MIT แค่คงชื่อผู้สร้างและข้อความนี้ไว้ โปรแกรมให้ใช้ตามสภาพ ไม่มีการรับประกัน",
    licence: "สัญญาอนุญาตฉบับเต็ม", parts: "ซอฟต์แวร์ของผู้อื่นที่ใช้ในโปรแกรมนี้", failed: "เปิดรายการไม่ได้ อ่านได้ในไฟล์ THIRD_PARTY_NOTICES.txt ที่โฟลเดอร์ของโปรแกรม",
  },
  en: {
    version: "Version {version}", made: "Designed and built by Thanakorn Ruenayu",
    mit: "Free to use, change and pass on under the MIT licence, as long as the maker's name and this notice stay with it. It comes as it is, without warranty.",
    licence: "The full licence", parts: "Other people's software in this program", failed: "The list did not open. You can read it in THIRD_PARTY_NOTICES.txt in the program's folder.",
  },
} as const;

/** Who made the program, what others may do with it, and whose work is in it. `licence` is the text of the
 *  program's LICENSE; `parts` gets that of its THIRD_PARTY_NOTICES.txt, which is long, once it is asked for.
 *  Without `version` the page says it elsewhere. */
export function About({ of, name, version, language, licence, parts, note }: {
  of: Statue; name: string; version?: string; language: "th" | "en"; licence: string; parts: () => Promise<string>; note?: string;
}) {
  const words = WORDS[language];
  const [list, setList] = useState<string | null>(null);
  return (
    <section className="ui-about">
      <header>
        <Moai of={of} size={112} />
        <div><h2>{name}</h2>{version && <p>{words.version.replace("{version}", version)}</p>}</div>
      </header>
      <div className="ui-about-text">
      <p><strong>© 2026 Thanakorn Ruenayu</strong><br />{words.made}<br /><span className="ui-about-link">github.com/thanakorn-official</span></p>
      <p>{words.mit}</p>
      {note && <p>{note}</p>}
      </div>
      <details><summary>{words.licence}</summary><pre>{licence.trim().replace(/(\S)\r?\n(?=\S)/g, "$1 ")}</pre></details>
      <details onToggle={(event) => { if (event.currentTarget.open && list === null) parts().then(setList, () => setList(words.failed)); }}>
        <summary>{words.parts}</summary>{list !== null && <pre>{list}</pre>}
      </details>
    </section>
  );
}
