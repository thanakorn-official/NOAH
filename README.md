# NOAH

ศูนย์กลางโปรแกรมบน Windows: โหลดทีละตัว เปิดใช้ และอัปเดตให้เอง

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/home-dark.png">
  <img src="docs/home-light.png" alt="หน้าโปรแกรมของ NOAH: แถบบนบอกว่ามีเวอร์ชันใหม่กี่รายการ มีปุ่มอัปเดตทั้งหมด ข้างใต้เป็นรูปปั้นของแต่ละโปรแกรมยืนเรียงกันบนหิ้ง ใต้หิ้งมีชื่อ สถานะ และปุ่มเดียว" width="860">
</picture>

| หมวด | โปรแกรม | สถานะ |
|---|---|---|
| Extensions | [AI Workspace](https://github.com/thanakorn-official/AI-Workspace) | Windows |
| Extensions | [Chat](https://github.com/thanakorn-official/Chat) | Windows |
| Extensions | [Deck](https://github.com/thanakorn-official/Deck) | Windows |
| Extensions | [KeepTang](https://github.com/thanakorn-official/KeepTang) | Windows และมือถือ Android ผ่าน QR |
| Toolkits | [Microphone](https://github.com/thanakorn-official/Microphone) | Windows |
| Toolkits | [Cast](https://github.com/thanakorn-official/Cast) | Windows |
| Toolkits | [KillTerminal](https://github.com/thanakorn-official/KillTerminal) | Windows |
| Toolkits | [Calendar](https://github.com/thanakorn-official/Calendar) | Windows |
| Toolkits | [Battery](https://github.com/thanakorn-official/Battery) | Windows |

แต่ละโปรแกรมมี repo เวอร์ชัน และตัวติดตั้งของตัวเอง repo นี้มีเฉพาะตัว NOAH

Multi-Desk รวมเข้าไปใน Cast แล้วตั้งแต่ Cast 0.11 NOAH แสดงเฉพาะเครื่องที่ยังไม่ได้ถอน

## ติดตั้ง

โหลด `NOAH_<เวอร์ชัน>_x64-setup.exe` จาก[หน้า Releases](https://github.com/thanakorn-official/NOAH/releases/latest)
ไม่ต้องใช้สิทธิ์ผู้ดูแล Windows อาจเตือนว่าไม่รู้จักผู้เผยแพร่ เพราะยังไม่มีใบรับรองของ Windows

## เริ่มใช้

1. เลือกโปรแกรมที่สนใจ ใต้ชื่อบอกว่าใช้ทำอะไร
2. กด **ติดตั้ง** NOAH โหลดและติดตั้งให้
3. กด **เปิด** ที่ปุ่มเดิม

กดที่ชื่อหรือรูปปั้นเพื่อดูว่ามีอะไรใหม่ ตั้งค่า หรือถอนโปรแกรมนั้น
กด Ctrl+K ค้นหาโปรแกรม หน้า หรือคำสั่งได้จากทุกที่ และ Ctrl+1 ถึง Ctrl+5 เปลี่ยนหน้า

### จัดการหลายโปรแกรมพร้อมกัน

กดเมาส์ค้างที่พื้นที่ว่างแล้วลากคลุมโปรแกรมที่ต้องการ แถบด้านล่างจะติดตั้ง อัปเดต เปิด ตั้งค่า หรือถอนทุกตัวที่เลือกได้ในครั้งเดียว
เลือกทีละตัวเพิ่มได้ด้วย Ctrl หรือ Shift + คลิก หรือช่องติ๊ก Ctrl+A เลือกทั้งหมด และ Esc ยกเลิก

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/many-dark.png">
  <img src="docs/many-light.png" alt="เลือกสี่โปรแกรมพร้อมกัน แถบด้านล่างมีปุ่มอัปเดต เปิด ตั้งค่า และถอนของทั้งสี่ตัว" width="860">
</picture>

## การอัปเดตทำงานอย่างไร

- NOAH ถาม GitHub ตอนเปิดและทุก 6 ชั่วโมง
- ทุกไฟล์ต้องผ่านการตรวจลายเซ็นของ NOAH ก่อนติดตั้ง ไฟล์ที่ลายเซ็นไม่ตรงจะไม่ถูกเปิด
- โปรแกรมที่เปิดอยู่จะรอจนกว่าจะปิด หรือกดอัปเดตเลยก็ได้
- **อัปเดตทั้งหมด** ทำทีละโปรแกรมแล้วปิดท้ายด้วยตัว NOAH ถ้ามีโปรแกรมเปิดอยู่จะถามก่อน และเลือกทำเฉพาะตัวที่ปิดอยู่ได้
- ปิดการอัปเดตอัตโนมัติได้ทีละโปรแกรม

## ไอคอนข้างนาฬิกา

- โปรแกรมที่เปิดอยู่รวมอยู่ในไอคอนของ NOAH อันเดียว คลิกเพื่อดูว่าแต่ละตัวบอกอะไร เปิดการ์ดของตัวนั้น หรือปิดโปรแกรม
- แยกออกมาเป็นไอคอนของตัวเองได้ทีละโปรแกรมที่หน้าของโปรแกรมนั้น หรือแยกทั้งหมดในตั้งค่า
- เมื่อ NOAH ปิด ไอคอนของทุกโปรแกรมกลับมาเอง
- โปรแกรมต้องเป็นเวอร์ชันที่รองรับ เวอร์ชันเก่ายังมีไอคอนของตัวเองตามเดิม

## เชื่อม AI

เปิดหน้า เชื่อม AI ใน NOAH เพื่อเชื่อม AI ครั้งเดียว แล้วโปรแกรมอื่นขอใช้ผ่าน NOAH

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/providers-dark.png">
  <img src="docs/providers-light.png" alt="หน้าเชื่อม AI: AI ที่เชื่อมไว้พร้อมโควตาที่ใช้ไป และ CLI ที่ติดตั้งเพิ่มได้ (ข้อมูลตัวอย่าง)" width="860">
</picture>

- **CLI**: ตรวจว่ามีในเครื่องและลงชื่อเข้าใช้หรือยัง ติดตั้งให้ได้ รองรับ Claude Code, Codex, Gemini CLI, GitHub Copilot CLI, Antigravity CLI, OpenCode, Qwen Code และ Ollama
- **จัดการ CLI**: ออกจากระบบ ถอนการติดตั้ง และเพิ่มได้หลายบัญชีใน Claude Code, Codex, Gemini CLI และ Antigravity CLI แล้วเลือกว่าจะใช้บัญชีไหน
- **ลงชื่อเข้าใช้เสร็จแล้วรู้เอง**: สถานะและโควตาในหน้าต่างเปลี่ยนตามโดยไม่ต้องกดตรวจใหม่
- **แชตผ่าน CLI**: Claude Code, Codex และ Antigravity CLI ใช้บัญชีที่ลงชื่อเข้าใช้ไว้ ไม่ต้องมีคีย์
- **โควตาที่ใช้ไป**: Claude Code, Codex, Antigravity CLI และ GitHub Copilot CLI
- **API**: มีผู้ให้บริการให้เลือก 18 ราย หรือใส่ที่อยู่ของคุณเองที่ใช้รูปแบบเดียวกับ OpenAI คีย์เก็บใน Credential Manager ของ Windows

## ให้ AI ทำงานกับไฟล์

เปิดหน้า ให้ AI ใช้ไฟล์ แล้ว AI ที่เชื่อมไว้อ่านและแก้ไฟล์ในคอม Windows ได้สองเครื่องจากแชตเดียว

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/files-dark.png">
  <img src="docs/files-light.png" alt="หน้าให้ AI ใช้ไฟล์: ระดับการเข้าถึง โฟลเดอร์ที่เลือก AI ที่ใช้ได้ และประวัติพร้อมปุ่มย้อนกลับ (ข้อมูลตัวอย่าง)" width="860">
</picture>

1. เลือกว่าให้ AI เข้าถึงแค่ไหน: ปิด เฉพาะโฟลเดอร์ที่เลือก หรือทั้งเครื่อง (ส่ง ย้าย คัดลอก ลบได้)
2. เปิดสวิตช์ของ CLI ที่จะใช้ ส่วน AI แบบ API และ Ollama ใช้ในโปรแกรม Chat
3. ถ้ามีอีกเครื่อง กด **สร้างรหัสจับคู่** แล้วใส่รหัสนั้นใน NOAH ของอีกเครื่อง

- ทุกอย่างที่ AI เปลี่ยนอยู่ในประวัติ และย้อนกลับได้ 30 วัน ถ้าไฟล์ถูกแก้ต่อหลังจากนั้นจะถามก่อน
- เนื้อหาของไฟล์ที่ AI อ่านถูกส่งไปหาผู้ให้บริการของ AI ตัวนั้น
- ไฟล์ `.env` ไฟล์กุญแจ และที่เก็บบัญชีปิดไว้ในทุกระดับ ยกเว้นเมื่อเปิดให้รันคำสั่ง ซึ่งเข้าถึงได้ทุกอย่างและย้อนกลับไม่ได้

โปรแกรมที่จะใช้ AI หรือเครื่องมือเหล่านี้ผ่าน NOAH ดู [docs/PROVIDERS.md](docs/PROVIDERS.md)

## วิเคราะห์การเงิน

เปิดหน้าการเงินใน NOAH เพื่อดูรับจ่ายรายเดือน หมวดที่ใช้มากกว่าปกติ และรายการที่จ่ายทุกเดือน

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/money-dark.png">
  <img src="docs/money-light.png" alt="หน้าการเงิน: กราฟรับจ่ายรายเดือน ยอดแต่ละหมวดเทียบกับปกติ และช่องถาม AI (ข้อมูลตัวอย่าง)" width="860">
</picture>

- เปิด KeepTang ในเครื่องเดียวกันแล้วเข้าสู่ระบบ ข้อมูลจะมาเองทุกครั้งที่มีรายการใหม่ ถ้าไม่มา ให้เปิด ส่งให้ NOAH ในตั้งค่าของ KeepTang
- หรือนำเข้าด้วยไฟล์ JSON จากเมนู ดาวน์โหลดข้อมูลของฉัน ใน KeepTang
- ข้อมูลเก็บในเครื่องนี้ที่ `%LOCALAPPDATA%\app.noah.hub\money.json` และลบได้จากหน้าเดียวกัน
- AI ได้ข้อมูลเฉพาะตอนกดถาม และได้แค่ยอดรวมรายเดือนกับรายหมวด ไม่ได้ชื่อรายการ ชื่อบัญชี หรือเลขอ้างอิง

## พัฒนา

ต้องมี Node.js 24, Rust 1.92 ขึ้นไป (MSVC) และ WebView2

```powershell
corepack enable
pnpm install
pnpm tauri dev
```

ตรวจงาน: `pnpm typecheck`, `pnpm test` และ `cargo test --workspace` ใน `src-tauri`

```text
src/                        หน้าต่าง (React) แยกโฟลเดอร์ตามหน้า
src-tauri/src/              รายการโปรแกรม การโหลด ตรวจลายเซ็น และติดตั้ง
src-tauri/src/tray.rs       ไอคอนข้างนาฬิกาที่แทนโปรแกรมอื่นด้วย
src-tauri/src/money.rs      อ่านข้อมูลจาก KeepTang และสรุปยอด
src-tauri/src/providers/    ผู้ให้บริการ AI และบริการที่โปรแกรมอื่นเรียกใช้
src-tauri/crates/noah-files เครื่องมือกับไฟล์: สิทธิ์ การอ่านและแก้ ประวัติ และการย้อนกลับ
src-tauri/crates/noah-pairs การจับคู่และคุยกับ NOAH อีกเครื่อง
src-tauri/src/bin/noah-mcp.rs ตัวกลางให้ CLI เรียกเครื่องมือผ่าน MCP
packages/ui                 หน้าตาที่ทุกโปรแกรมใช้ร่วมกัน: สี ตัวอักษร คอมโพเนนต์ (ดูด้วย pnpm gallery)
src-tauri/crates/noah-kit   ส่วนที่ทุกโปรแกรมใช้ร่วมกัน: อัปเดตตัวเอง เปิดพร้อม Windows รวมไอคอนข้างนาฬิกา
```

ไอคอนในหน้าต่างมาจาก [Phosphor Icons](https://phosphoricons.com) (MIT) ตัวอักษรคือ [LINE Seed](https://seed.line.me) และ [Anuphan](https://github.com/cadsondemak/Anuphan) (OFL 1.1)

โลโก้ของผู้ให้บริการ AI มาจาก [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT) ยกเว้น Typhoon ที่มาจากเว็บของ Typhoon เอง เครื่องหมายการค้าเป็นของเจ้าของแต่ละราย

วิธีปล่อยเวอร์ชันและเพิ่มโปรแกรมใหม่อยู่ใน [docs/RELEASING.md](docs/RELEASING.md)

## ผู้สร้างและลิขสิทธิ์

© 2026 Thanakorn Ruenayu ([@thanakorn-official](https://github.com/thanakorn-official)) เป็นผู้ออกแบบและพัฒนา NOAH กับทุกโปรแกรมในนี้ โค้ดใน repo นี้ใช้สัญญาอนุญาต [MIT](LICENSE) ซึ่งให้นำไปใช้ต่อได้ แต่ต้องคงชื่อผู้สร้างไว้

ซอฟต์แวร์ของผู้อื่นที่อยู่ใน NOAH และสัญญาอนุญาตของแต่ละตัวอยู่ใน [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) อ่านได้จากหน้า ตั้งค่า ในโปรแกรมด้วย
