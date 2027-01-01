# ปล่อยเวอร์ชัน

## ครั้งแรกของแต่ละ repo

ใส่กุญแจเซ็นไฟล์เป็น secret ชื่อ `TAURI_SIGNING_PRIVATE_KEY` ที่ Settings > Secrets and variables > Actions
ทุกโปรแกรมใช้กุญแจเดียวกัน ถ้ายังไม่มี secret ระบบจะตรวจโค้ดอย่างเดียวและไม่ปล่อยเวอร์ชัน

กุญแจนี้ต้องไม่อยู่ใน repo และต้องสำรองไว้ ถ้าหาย โปรแกรมที่ติดตั้งไปแล้วจะอัปเดตไม่ได้อีก ต้องให้ผู้ใช้ติดตั้งใหม่เอง

## ปล่อยเวอร์ชันใหม่

1. แก้เลขเวอร์ชันใน `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` และ `package.json`
2. เขียน `RELEASE_NOTES.md` ข้อความนี้จะขึ้นใน NOAH
3. ถ้า `Cargo.lock` หรือ `pnpm-lock.yaml` เปลี่ยน รัน `pnpm notices` ที่ NOAH เพื่อเขียน `THIRD_PARTY_NOTICES.txt` ใหม่
   ของโปรแกรมอื่นรัน `pnpm notices <โฟลเดอร์ของโปรแกรม>` ส่วน AI Workspace มีคำสั่งของตัวเอง ใช้ `--check` เพื่อตรวจอย่างเดียว
4. push ขึ้น `main`

GitHub Actions จะตรวจ สร้าง เซ็น และปล่อย release พร้อม `latest.json` ให้เอง

ถ้า `packages/ui` เปลี่ยน ให้ปล่อย NOAH ก่อน แล้วค่อยปล่อยโปรแกรมที่ใช้ `@noah/ui` รุ่นใหม่ เพราะโปรแกรมโหลดแพ็กเกจนี้จาก release ของ NOAH

## โลโก้

โลโก้ของทุกโปรแกรมคือรูปปั้นของมัน ปั้นและเรนเดอร์ด้วยโค้ดใน [art/](../art/README.md) แก้แล้วรัน `pnpm icons` เพื่อเขียนไฟล์ไอคอนใหม่ทุกขนาด

## เพิ่มโปรแกรมใน NOAH

1. repo ของโปรแกรมเรียก `thanakorn-official/NOAH/.github/workflows/release-app.yml@main` (ถ้าเป็น Tauri)
   หรือปล่อยตัวติดตั้ง NSIS พร้อม `latest.json` ที่เซ็นแล้วด้วยวิธีของตัวเอง
2. เพิ่มโปรแกรมใน `src-tauri/src/catalog.json` โดย `product` ต้องตรงกับชื่อที่ตัวติดตั้งลงทะเบียนกับ Windows
   ใส่ `"tray": true` ถ้ามีไอคอนข้างนาฬิกาและเรียก `noah_kit::together::follow` แล้ว NOAH จะรวมไอคอนให้
3. ปล่อย NOAH เวอร์ชันใหม่

โปรแกรมที่มี release แต่ไม่มี `latest.json` จะขึ้นเป็นปุ่มไปหน้าดาวน์โหลดแทน
