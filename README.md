# NOAH

ศูนย์กลางโปรแกรมบน Windows: โหลดทีละตัว เปิดใช้ และอัปเดตให้เอง

| หมวด | โปรแกรม | สถานะ |
|---|---|---|
| Extensions | AI Workspace | กำลังทำ |
| Extensions | Chat | กำลังทำ |
| Extensions | Deck | กำลังทำ |
| Extensions | [KeepTang](https://github.com/thanakorn-official/KeepTang) | โหลดลงมือถือ Android ผ่าน QR |
| Toolkits | [Microphone](https://github.com/thanakorn-official/Microphone) | Windows |
| Toolkits | [Cast](https://github.com/thanakorn-official/Cast) | Windows |

แต่ละโปรแกรมมี repo เวอร์ชัน และตัวติดตั้งของตัวเอง repo นี้มีเฉพาะตัว NOAH

## ติดตั้ง

โหลด `NOAH_<เวอร์ชัน>_x64-setup.exe` จาก[หน้า Releases](https://github.com/thanakorn-official/NOAH/releases/latest)
ไม่ต้องใช้สิทธิ์ผู้ดูแล Windows อาจเตือนว่าไม่รู้จักผู้เผยแพร่ เพราะยังไม่มีใบรับรองของ Windows

## การอัปเดตทำงานอย่างไร

- NOAH ถาม GitHub ตอนเปิดและทุก 6 ชั่วโมง
- ทุกไฟล์ต้องผ่านการตรวจลายเซ็นของ NOAH ก่อนติดตั้ง ไฟล์ที่ลายเซ็นไม่ตรงจะไม่ถูกเปิด
- โปรแกรมที่เปิดอยู่จะรอจนกว่าจะปิด หรือกดอัปเดตเลยก็ได้
- ปิดการอัปเดตอัตโนมัติได้ทีละโปรแกรม

## พัฒนา

ต้องมี Node.js 24, Rust 1.92 ขึ้นไป (MSVC) และ WebView2

```powershell
corepack enable
pnpm install
pnpm tauri dev
```

ตรวจงาน: `pnpm typecheck`, `pnpm test` และ `cargo test --workspace` ใน `src-tauri`

```text
src/                        หน้าต่าง (React)
src-tauri/src/              รายการโปรแกรม การโหลด ตรวจลายเซ็น และติดตั้ง
src-tauri/crates/noah-kit   ส่วนที่ทุกโปรแกรมใช้ร่วมกัน: อัปเดตตัวเอง เปิดพร้อม Windows
```

วิธีปล่อยเวอร์ชันและเพิ่มโปรแกรมใหม่อยู่ใน [docs/RELEASING.md](docs/RELEASING.md)
