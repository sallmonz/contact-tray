export type Lang = "th" | "en";

export function pickLanguage(systemLocale: string, override?: string | null): Lang {
  if (override === "th" || override === "en") return override;
  return systemLocale.toLowerCase().startsWith("th") ? "th" : "en";
}

type Entry = { th: string; en: string };

export const DICT: Record<string, Entry> = {
  "app.loading": { th: "กำลังโหลด…", en: "Loading…" },
  "banner.dismiss": { th: "ปิด", en: "Dismiss" },
  "banner.hotkey_event": { th: "ตั้งปุ่มลัดไม่สำเร็จ", en: "Could not set the shortcut" },

  "notice.recovered_from_backup": {
    th: "ไฟล์ข้อมูลเสียหาย จึงกู้คืนจากไฟล์สำรองล่าสุดแล้ว",
    en: "The data file was damaged; it was restored from the latest backup.",
  },
  "notice.hotkey_unavailable": {
    th: "ลงทะเบียนปุ่มลัดไม่ได้ (อาจมีโปรแกรมอื่นใช้อยู่) เปลี่ยนได้ที่ตั้งค่า",
    en: "The global shortcut could not be registered (another app may use it). Change it in Settings.",
  },

  "search.placeholder": { th: "ค้นหาชื่อ ชื่อเล่น บริษัท หรืออีเมล", en: "Search name, nickname, company or email" },
  "search.add": { th: "เพิ่มคนใหม่", en: "Add contact" },
  "search.settings": { th: "ตั้งค่า", en: "Settings" },
  "search.empty": { th: "ไม่พบรายชื่อ", en: "No contacts found" },
  "search.none": { th: "ยังไม่มีรายชื่อ — กด “เพิ่มคนใหม่”", en: "No contacts yet — press “Add contact”" },
  "search.hint": { th: "↑↓ เลือก · Enter เปิด · Esc ซ่อน", en: "↑↓ select · Enter open · Esc hide" },
  "search.list_label": { th: "ผลการค้นหา", en: "Search results" },

  "card.edit": { th: "แก้ไข", en: "Edit" },
  "card.delete": { th: "ลบ", en: "Delete" },
  "card.back": { th: "กลับ", en: "Back" },
  "card.exists": { th: "มีรายชื่อนี้อยู่แล้ว", en: "This contact already exists" },
  "card.confirm_delete": { th: "ลบรายชื่อนี้ใช่หรือไม่?", en: "Delete this contact?" },
  "card.confirm_yes": { th: "ลบเลย", en: "Yes, delete" },
  "card.confirm_no": { th: "ยกเลิก", en: "Cancel" },
  "card.no_name": { th: "(ไม่มีชื่อ)", en: "(no name)" },
  "card.notes": { th: "บันทึก", en: "Notes" },

  "form.title_new": { th: "เพิ่มคนใหม่", en: "New contact" },
  "form.title_edit": { th: "แก้ไขรายชื่อ", en: "Edit contact" },
  "form.name": { th: "ชื่อ", en: "Name" },
  "form.nickname": { th: "ชื่อเล่น", en: "Nickname" },
  "form.company": { th: "บริษัท", en: "Company" },
  "form.job_title": { th: "ตำแหน่ง", en: "Job title" },
  "form.notes": { th: "บันทึก", en: "Notes" },
  "form.email": { th: "อีเมล", en: "Email" },
  "form.email_add": { th: "+ เพิ่มอีเมล", en: "+ Add email" },
  "form.email_remove": { th: "ลบอีเมลนี้", en: "Remove this email" },
  "form.email_invalid": { th: "รูปแบบอีเมลไม่ถูกต้อง", en: "Not a valid email address" },
  "form.email_blocked": { th: "แก้ไขอีเมลที่ไม่ถูกต้องก่อนบันทึก", en: "Fix the invalid emails before saving" },
  "form.save": { th: "บันทึก", en: "Save" },
  "form.cancel": { th: "ยกเลิก", en: "Cancel" },

  "setup.title": { th: "เลือกที่เก็บข้อมูล", en: "Choose where to keep your data" },
  "setup.create": { th: "สร้างใหม่ในโฟลเดอร์ที่เลือก", en: "Create new in the folder I choose" },
  "setup.existing": { th: "ใช้โฟลเดอร์เดิมที่ copy มา", en: "Use an existing folder I copied" },
  "setup.pick": { th: "เลือกโฟลเดอร์…", en: "Choose folder…" },
  "setup.use_it": { th: "ใช้ไฟล์นี้", en: "Use it" },
  "setup.cancel": { th: "ยกเลิก", en: "Cancel" },
  "setup.missing_dir": {
    th: "หาโฟลเดอร์ข้อมูลไม่พบ (อาจถูกย้ายหรือลบ) กรุณาเลือกโฟลเดอร์อีกครั้ง",
    en: "The data folder could not be found (it may have been moved or deleted). Please choose a folder again.",
  },

  "dir.ready": { th: "โฟลเดอร์พร้อมใช้งาน", en: "The folder is ready." },
  "dir.missing": { th: "ไม่พบโฟลเดอร์นี้", en: "That folder does not exist." },
  "dir.not_a_directory": { th: "ตำแหน่งนี้ไม่ใช่โฟลเดอร์", en: "That path is not a folder." },
  "dir.not_writable": {
    th: "เขียนข้อมูลลงโฟลเดอร์นี้ไม่ได้ เลือกโฟลเดอร์อื่นหรือตรวจสอบสิทธิ์",
    en: "Cannot write to this folder. Choose another one or check its permissions.",
  },
  "dir.no_data_file": {
    th: "ไม่พบไฟล์ข้อมูลในโฟลเดอร์นี้ เลือกโฟลเดอร์ที่ copy มา หรือเลือก “สร้างใหม่”",
    en: "No data file in this folder. Pick the folder you copied, or choose “Create new”.",
  },
  "dir.corrupt": {
    th: "ไฟล์ข้อมูลในโฟลเดอร์นี้เสียหาย อ่านไม่ได้",
    en: "The data file in this folder is damaged and cannot be read.",
  },
  "dir.existing_found": {
    th: "มีไฟล์ข้อมูลอยู่ในโฟลเดอร์นี้แล้ว — ต้องการใช้ไฟล์นี้หรือไม่?",
    en: "A data file already exists here — use it?",
  },

  "settings.title": { th: "ตั้งค่า", en: "Settings" },
  "settings.hotkey": { th: "ปุ่มลัดเปิดหน้าต่าง", en: "Global shortcut" },
  "settings.hotkey_placeholder": { th: "CmdOrCtrl+Shift+Space", en: "CmdOrCtrl+Shift+Space" },
  "settings.clipboard": { th: "เติมอีเมลจากคลิปบอร์ดตอนเปิดหน้าต่าง", en: "Prefill an email from the clipboard when opened" },
  "settings.autostart": { th: "เปิดโปรแกรมอัตโนมัติเมื่อเปิดเครื่อง", en: "Start automatically at login" },
  "settings.language": { th: "ภาษา", en: "Language" },
  "settings.lang_system": { th: "ตามระบบ", en: "System" },
  "settings.lang_th": { th: "ไทย", en: "ไทย" },
  "settings.lang_en": { th: "English", en: "English" },
  "settings.folder": { th: "โฟลเดอร์ข้อมูล", en: "Data folder" },
  "settings.change_folder": { th: "เปลี่ยนโฟลเดอร์ข้อมูล…", en: "Change data folder…" },
  "settings.folder_changed": { th: "ย้ายข้อมูลไปโฟลเดอร์ใหม่แล้ว (โฟลเดอร์เดิมไม่ถูกลบ)", en: "Data copied to the new folder (the old folder was not deleted)." },
  "settings.saved": { th: "บันทึกการตั้งค่าแล้ว", en: "Settings saved." },
  "settings.save": { th: "บันทึก", en: "Save" },
  "settings.back": { th: "กลับ", en: "Back" },

  "err.data_dir_missing": { th: "หาโฟลเดอร์ข้อมูลไม่พบ", en: "The data folder could not be found." },
  "err.corrupt": { th: "ไฟล์ข้อมูลเสียหาย อ่านไม่ได้", en: "The data file is damaged and cannot be read." },
  "err.empty": { th: "ต้องกรอกอย่างน้อยชื่อ ชื่อเล่น หรืออีเมล", en: "Enter at least a name, nickname or email." },
  "err.not_found": { th: "ไม่พบรายชื่อนี้ (อาจถูกลบไปแล้ว)", en: "That contact no longer exists." },
  "err.email_taken": { th: "อีเมลนี้ถูกใช้โดยรายชื่ออื่นแล้ว", en: "That email already belongs to another contact." },
  "err.unsupported_version": { th: "ไฟล์ข้อมูลมาจากโปรแกรมรุ่นใหม่กว่า กรุณาอัปเดตโปรแกรม", en: "The data file comes from a newer version of this app. Please update." },
  "err.io_error": {
    th: "อ่านหรือเขียนไฟล์ไม่สำเร็จ ถ้าเพิ่งตั้งค่าครั้งแรก ลองเพิ่มรายชื่อหนึ่งคนก่อนแล้วค่อยลองใหม่",
    en: "Could not read or write the file. If you just finished setup, add one contact first and try again.",
  },
  "err.config_save_failed": { th: "บันทึกการตั้งค่าไม่สำเร็จ", en: "Could not save the settings." },
  "err.hotkey_unavailable": {
    th: "ใช้ปุ่มลัดนี้ไม่ได้ (รูปแบบไม่ถูกต้องหรือมีโปรแกรมอื่นใช้อยู่)",
    en: "That shortcut cannot be used (invalid format or taken by another app).",
  },
  "err.autostart_failed": { th: "ตั้งค่าเปิดอัตโนมัติไม่สำเร็จ", en: "Could not change the start-at-login setting." },
  "err.target_has_data": { th: "โฟลเดอร์ปลายทางมีไฟล์ข้อมูลอยู่แล้ว เลือกโฟลเดอร์ว่าง", en: "The target folder already contains data. Choose an empty folder." },
  "err.window_error": { th: "ซ่อนหน้าต่างไม่สำเร็จ", en: "Could not hide the window." },
  "err.unknown": { th: "เกิดข้อผิดพลาดที่ไม่คาดคิด", en: "An unexpected error occurred." },
};

export function t(key: string, lang: Lang): string {
  const entry = DICT[key];
  return entry ? entry[lang] : key;
}
