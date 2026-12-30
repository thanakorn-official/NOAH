/** Words for the codes Rust answers with: what went wrong, what an AI did, why it did not. */
import type { PairProblem, Problem, Refusal } from "../api";

export type Language = "th" | "en";

const problems: Record<"th" | "en", Record<Problem, string>> = {
  th: {
    offline: "ต่อ GitHub ไม่ได้ เช็กอินเทอร์เน็ตแล้วลองใหม่",
    notReleased: "ยังไม่มีไฟล์ให้ดาวน์โหลด",
    badRelease: "ไฟล์ที่ปล่อยไว้บน GitHub ไม่ครบหรืออ่านไม่ได้",
    badSignature: "ไม่ได้ติดตั้ง เพราะลายเซ็นของไฟล์ไม่ตรงกับของ NOAH",
    disk: "เขียนไฟล์ไม่ได้ เช็กพื้นที่ว่างในเครื่องแล้วลองใหม่",
    installFailed: "ติดตั้งไม่สำเร็จ ปิดโปรแกรมแล้วลองใหม่",
    uninstallFailed: "ถอนไม่สำเร็จ ลองถอนจาก การตั้งค่า > แอป ของ Windows",
    inUse: "ยังมีโปรแกรมใช้ CLI นี้อยู่ ปิดหน้าต่างที่เปิดไว้แล้วลองใหม่",
    signOutFailed: "ออกจากระบบไม่ได้ คีย์หรือบัญชีนี้ตั้งไว้นอก CLI เช่น ในไฟล์ .env หรือตัวแปรของ Windows",
    notInstalled: "ไม่พบโปรแกรมนี้ในเครื่อง",
    openFailed: "เปิดไม่ได้ ลองติดตั้งใหม่",
    busy: "รอให้งานที่ทำอยู่เสร็จก่อน",
    noWinget: "ไม่พบ winget ในเครื่อง ติดตั้ง App Installer จาก Microsoft Store ก่อน",
    badKey: "ผู้ให้บริการไม่รับคีย์นี้ เช็กว่าคัดลอกมาครบ",
    badAddress: "ที่อยู่นี้ใช้ไม่ได้ ต้องขึ้นต้นด้วย https:// และไม่มีคีย์อยู่ในที่อยู่",
    noAnswer: "ที่อยู่นี้ไม่ตอบ เช็กอินเทอร์เน็ต หรือเช็กว่าเซิร์ฟเวอร์เปิดอยู่",
    notAnApi: "ที่อยู่นี้ไม่ได้ตอบแบบ API ของ OpenAI ลองเติม /v1 ต่อท้าย",
    notKeepTang: "ไฟล์นี้ไม่ใช่ข้อมูลจาก KeepTang ให้เลือกไฟล์ JSON ที่ได้จาก ดาวน์โหลดข้อมูลของฉัน",
    helperFailed: "CLI ตัวนี้ไม่รับการตั้งค่า อัปเดต CLI แล้วลองใหม่",
  },
  en: {
    offline: "Could not reach GitHub. Check your internet connection and try again.",
    notReleased: "There is nothing to download yet.",
    badRelease: "The files on GitHub are incomplete or unreadable.",
    badSignature: "Not installed: the file is not signed by NOAH.",
    disk: "Could not write the file. Check your free disk space and try again.",
    installFailed: "The installation did not finish. Close the program and try again.",
    uninstallFailed: "Could not uninstall it. Try Settings > Apps in Windows.",
    inUse: "Something is still using this CLI. Close the windows it is open in and try again.",
    signOutFailed: "Still signed in. The key or account is set outside the CLI, such as in an .env file or a Windows variable.",
    notInstalled: "This program is not on this PC.",
    openFailed: "It did not open. Try installing it again.",
    busy: "Wait for the current job to finish.",
    noWinget: "This PC has no winget. Get App Installer from the Microsoft Store first.",
    badKey: "The provider refused this key. Check that you copied all of it.",
    badAddress: "This address cannot be used. It must start with https:// and hold no key.",
    noAnswer: "Nothing answered there. Check your internet connection, or that the server is running.",
    notAnApi: "This address does not answer like OpenAI's API. Try adding /v1 at the end.",
    notKeepTang: "This is not a file from KeepTang. Choose the JSON file that Download my data gave you.",
    helperFailed: "This CLI did not take the setting. Update the CLI and try again.",
  },
};

export const problemText = (language: Language, problem: Problem) => problems[language][problem];

/** What an AI did, after its name. */
const tools: Record<Language, Partial<Record<string, string>>> = {
  th: { list_files: "ดูรายชื่อไฟล์", search_files: "ค้นหา", read_file: "อ่าน", edit_file: "แก้", write_file: "เขียน", make_folder: "สร้างโฟลเดอร์", copy_path: "คัดลอก", move_path: "ย้าย", delete_path: "ลบ", send_path: "ส่งข้ามเครื่อง", run_command: "รันคำสั่ง", undo: "ย้อนกลับ" },
  en: { list_files: "listed", search_files: "searched", read_file: "read", edit_file: "changed", write_file: "wrote", make_folder: "made a folder", copy_path: "copied", move_path: "moved", delete_path: "deleted", send_path: "sent to a PC", run_command: "ran a command", undo: "took back" },
};
export const toolText = (language: Language, tool: string) => tools[language][tool] ?? tool;

/** Why an AI did not get what it asked for, in the history. */
const results: Record<Language, Partial<Record<string, string>>> = {
  th: { off: "ไม่ได้ทำ เพราะปิดไว้", outside: "ไม่ได้ทำ เพราะอยู่นอกโฟลเดอร์ที่เลือก", readOnly: "ไม่ได้ทำ เพราะให้อ่านอย่างเดียว", needsFull: "ไม่ได้ทำ เพราะต้องเปิดแบบทั้งเครื่อง", noCommands: "ไม่ได้ทำ เพราะไม่ได้ให้รันคำสั่ง", protected: "ไม่ได้ทำ เพราะเป็นไฟล์รหัสหรือกุญแจ", git: "ไม่ได้ทำ เพราะเป็นไฟล์ภายในของ Git", offline: "ติดต่ออีกเครื่องไม่ได้", lost: "การเชื่อมต่อขาดก่อนเสร็จ", stale: "ไม่ได้ทำ เพราะไฟล์เปลี่ยนไปแล้ว" },
  en: { off: "Not done: access is off", outside: "Not done: outside the chosen folders", readOnly: "Not done: reading only", needsFull: "Not done: needs the whole PC", noCommands: "Not done: commands are off", protected: "Not done: passwords or keys", git: "Not done: belongs to Git", offline: "The other PC could not be reached", lost: "The connection ended before it was done", stale: "Not done: the file had changed" },
};
export const resultText = (language: Language, code: string) => results[language][code] ?? (language === "th" ? "ไม่สำเร็จ" : "Did not work");

/** Why something the user asked for in this window did not work. */
const refusals: Record<Language, Partial<Record<string, string>>> = {
  th: { protected: "เลือกโฟลเดอร์นี้ไม่ได้ เลือกโฟลเดอร์ที่ไม่ใช่ทั้งไดรฟ์ ของ Windows หรือที่เก็บบัญชี", badPath: "เลือกโฟลเดอร์นี้ไม่ได้ ต้องอยู่ในไดรฟ์ของเครื่องนี้ ไม่ใช่ในเครือข่าย", notFound: "ไม่พบไฟล์หรือโฟลเดอร์นี้แล้ว", notKept: "ไม่มีไฟล์เดิมเก็บไว้แล้ว", exists: "มีไฟล์อื่นอยู่ตรงนั้นแล้ว ย้ายออกก่อนแล้วลองใหม่", busy: "มีโปรแกรมใช้ไฟล์นี้อยู่ ปิดแล้วลองใหม่", noRecycleBin: "ไดรฟ์นี้ไม่มีถังขยะ จึงไม่ได้ลบอะไร", tooLarge: "ไฟล์ใหญ่เกินไป" },
  en: { protected: "This folder cannot be chosen. Pick one that is not a whole drive, Windows itself or where accounts are kept.", badPath: "This folder cannot be chosen. It must be on a drive of this PC, not on the network.", notFound: "This file or folder is no longer there.", notKept: "The original is no longer kept.", exists: "Something else is there now. Move it away and try again.", busy: "A program is using this file. Close it and try again.", noRecycleBin: "This drive has no Recycle Bin, so nothing was deleted.", tooLarge: "The file is too large." },
};
export const refusalText = (language: Language, { code }: Refusal) => refusals[language][code] ?? problems[language].disk;

const pairing: Record<Language, Record<PairProblem, string>> = {
  th: { badKey: "รหัสไม่ครบหรือพิมพ์ผิด มี 20 ตัว", badAddress: "ที่อยู่ไม่ถูกต้อง ใส่ IP หรือชื่อเครื่อง", noAnswer: "ที่อยู่นี้ไม่ตอบ เปิด NOAH ในอีกเครื่อง และเช็กว่า Windows อนุญาตให้ NOAH ใช้เครือข่าย", wrongKey: "รหัสไม่ตรงกับเครื่องนั้น สร้างรหัสใหม่แล้วลองอีกครั้ง", known: "รหัสนี้เป็นของเครื่องนี้เอง ใส่ในอีกเครื่อง", tooMany: "จับคู่ครบจำนวนแล้ว เลิกจับคู่เครื่องที่ไม่ใช้ก่อน", disk: "บันทึกการจับคู่ไม่ได้ เช็กพื้นที่ว่างในเครื่อง", port: "พอร์ต 45995 มีโปรแกรมอื่นใช้อยู่ อีกเครื่องจึงต่อเข้ามาไม่ได้" },
  en: { badKey: "The key is incomplete or mistyped. It has 20 characters.", badAddress: "That is not an address. Enter an IP or a name.", noAnswer: "Nothing answered there. Open NOAH on the other PC, and check that Windows lets NOAH use the network.", wrongKey: "That PC has another key. Make a new one and try again.", known: "This key was made on this PC. Enter it on the other one.", tooMany: "No more PCs can be paired. Unpair one you do not use.", disk: "Could not save the pairing. Check your free disk space.", port: "Another program uses port 45995, so the other PC cannot reach this one." },
};
export const pairText = (language: Language, problem: PairProblem) => pairing[language][problem];
