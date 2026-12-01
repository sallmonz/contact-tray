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
  "notice.data_file_missing": {
    th: "ไฟล์ข้อมูลถูกลบจากภายนอกโปรแกรม รายชื่อของคุณยังอยู่ในโปรแกรมครบ และจะถูกบันทึกลงไฟล์อีกครั้งเมื่อคุณเพิ่มหรือแก้ไขรายชื่อครั้งถัดไป (เพิ่มหรือแก้ไขอะไรสักอย่างตอนนี้เพื่อบันทึกทันที)",
    en: "The data file was removed outside the app. Your contacts are still here in the app; they will be saved to the file again on your next change (add or edit something now to save them right away).",
  },
  "notice.data_file_restored": {
    th: "ไฟล์ข้อมูลถูกลบจากภายนอกโปรแกรม โปรแกรมบันทึกรายชื่อของคุณจากหน่วยความจำลงไฟล์ข้อมูลอีกครั้งแล้ว ไม่ต้องทำอะไรเพิ่ม (ถ้าเกิดซ้ำบ่อย ให้ตรวจดูโปรแกรมซิงก์ที่อาจลบไฟล์นี้)",
    en: "The data file was removed outside the app. The app has saved your contacts again from memory; no action is needed. (If this keeps happening, check whether a sync app is deleting the file.)",
  },
  "notice.data_file_damaged": {
    th: "ไฟล์ข้อมูลถูกแทนที่ด้วยไฟล์ที่เสียหายจากภายนอกโปรแกรม (เช่น โปรแกรมซิงก์) และยังบันทึกรายชื่อลงไฟล์ข้อมูลไม่ได้ รายชื่อของคุณยังอยู่ในโปรแกรมครบ อย่าเพิ่งปิดโปรแกรม ให้เพิ่มหรือแก้ไขอะไรสักอย่างเพื่อบันทึก ถ้ายังไม่สำเร็จ ให้ตรวจดูว่าโปรแกรมซิงก์หรือโปรแกรมป้องกันไวรัสกำลังใช้โฟลเดอร์ข้อมูลอยู่หรือไม่",
    en: "The data file was replaced by a damaged copy outside the app (for example by a sync app) and your contacts could not be saved to it yet. Your contacts are still here in the app. Do not quit the app: add or edit something so they are saved. If that fails, check whether a sync app or antivirus is using the data folder.",
  },
  "notice.data_file_damaged_restored": {
    th: "ไฟล์ข้อมูลเสียหายจากภายนอกโปรแกรม (เช่น โปรแกรมซิงก์) โปรแกรมบันทึกรายชื่อของคุณจากหน่วยความจำลงไฟล์ข้อมูลอีกครั้งแล้ว ไม่ต้องทำอะไรเพิ่ม ไฟล์ที่เสียหายถูกเก็บไว้ข้าง ๆ ไฟล์ข้อมูล ในชื่อที่ขึ้นต้นด้วย contacts.damaged- (ลบได้เมื่อแน่ใจว่าไม่ต้องการแล้ว)",
    en: "The data file was damaged outside the app (for example by a sync app). The app has saved your contacts to the data file again from memory; no action is needed. The damaged file was kept beside the data file with a name starting with contacts.damaged- (you can delete it once you are sure you do not need it).",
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
  "search.hint": { th: "↑↓ เลือก · Enter เปิด (ไม่พบ = เพิ่ม) · Esc ซ่อน", en: "↑↓ select · Enter open (none found = add) · Esc hide" },
  "search.list_label": { th: "ผลการค้นหา", en: "Search results" },

  "card.edit": { th: "แก้ไข", en: "Edit" },
  "card.delete": { th: "ลบ", en: "Delete" },
  "card.back": { th: "กลับ", en: "Back" },
  "card.exists": { th: "มีรายชื่อนี้อยู่แล้ว", en: "This contact already exists" },
  "card.confirm_delete": { th: "ลบรายชื่อนี้ใช่หรือไม่?", en: "Delete this contact?" },
  "card.confirm_yes": { th: "ลบเลย", en: "Yes, delete" },
  "card.confirm_no": { th: "ยกเลิก", en: "Cancel" },
  "card.no_name": { th: "(ไม่มีชื่อ)", en: "(no name)" },
  "card.key_hints": { th: "Backspace = กลับ · Del = ลบ", en: "Backspace = back · Del = delete" },
  "card.confirm_hints": {
    th: "Enter หรือ Del = ลบ · Backspace หรือ Esc = ยกเลิก",
    en: "Enter or Del = delete · Backspace or Esc = cancel",
  },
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
  "form.key_hints": {
    th: "Enter = บันทึก · Shift+Enter = ขึ้นบรรทัดใหม่ในบันทึก · Esc = ยกเลิก",
    en: "Enter = save · Shift+Enter = new line in notes · Esc = cancel",
  },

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

  "setup.reason_missing": {
    th: "ตอนนี้หาโฟลเดอร์ข้อมูลของคุณไม่พบ อาจอยู่บนไดรฟ์ USB หรือไดรฟ์เครือข่ายที่ยังไม่ได้เชื่อมต่อ หรืออยู่ในโฟลเดอร์ซิงก์ (OneDrive, Dropbox, Google Drive) ที่ยังเริ่มทำงานไม่เสร็จ เชื่อมต่อให้เรียบร้อยแล้วกด “ลองอีกครั้ง”",
    en: "Your data folder cannot be found right now. It may be on a USB or network drive that is not connected, or in a sync folder (OneDrive, Dropbox, Google Drive) that has not finished starting. Connect it, then press “Try again”.",
  },
  "setup.reason_io_error": {
    th: "ตอนนี้อ่านโฟลเดอร์หรือไฟล์ข้อมูลของคุณไม่ได้ (สิทธิ์การเข้าถึง โปรแกรมซิงก์กำลังใช้ไฟล์อยู่ หรือไดรฟ์ยังไม่พร้อม) ตรวจสอบว่าเปิดโฟลเดอร์นี้ได้ตามปกติ แล้วกด “ลองอีกครั้ง”",
    en: "Your data folder or data file could not be read right now (permissions, a sync app using the file, or a drive that is not ready). Check that you can open the folder normally, then press “Try again”.",
  },
  "setup.reason_corrupt": {
    th: "ไฟล์ข้อมูล (contacts.json) ในโฟลเดอร์ข้อมูลของคุณเสียหาย อ่านไม่ได้ และไม่พบไฟล์สำรอง (contacts.json.bak) ที่ใช้ได้ โปรแกรมไม่ได้แก้ไขไฟล์ใด ๆ ถ้ามีสำเนาอื่น (เช่น ประวัติเวอร์ชันของโปรแกรมซิงก์ หรือสำเนาที่คุณสำรองไว้) ให้นำกลับมาไว้ในโฟลเดอร์นั้นแล้วกด “ลองอีกครั้ง” ดูหัวข้อ “แก้ปัญหา” ในคู่มือ",
    en: "The data file (contacts.json) in your data folder is damaged and cannot be read, and no usable backup (contacts.json.bak) was found. Nothing was changed. If you have another copy (your sync app's version history or your own backup), put it back in that folder and press “Try again”. See “Troubleshooting” in the user guide.",
  },
  "setup.reason_unsupported_version": {
    th: "ไฟล์ข้อมูลถูกบันทึกโดย Contact Tray รุ่นใหม่กว่ารุ่นนี้ กรุณาอัปเดตโปรแกรมเป็นรุ่นล่าสุดแล้วเปิดใหม่ อย่ากู้คืนจากไฟล์สำรองและอย่าสร้างไฟล์ข้อมูลใหม่ เพราะจะทำให้ไม่เห็นข้อมูลล่าสุด",
    en: "The data file was saved by a newer version of Contact Tray. Please update this app to the latest version, then start it again. Do not restore a backup or create a new data file: you would lose sight of your newest data.",
  },
  "setup.previous_dir": { th: "โฟลเดอร์ข้อมูลของคุณ:", en: "Your data folder:" },
  "setup.retry": { th: "ลองอีกครั้ง", en: "Try again" },
  "setup.keep_hint": {
    th: "ถ้าโฟลเดอร์เดิมแค่ยังเข้าถึงไม่ได้ชั่วคราว อย่าเลือก “สร้างใหม่” — จะทำให้มีรายชื่อแยกกันสองชุด ให้ทำให้โฟลเดอร์พร้อมใช้งานแล้วกด “ลองอีกครั้ง”",
    en: "If your old folder is only temporarily unavailable, do not choose “Create new” — you would end up with two separate lists. Make the folder available and press “Try again”.",
  },
  "setup.suggested": { th: "โฟลเดอร์ที่แนะนำ:", en: "Suggested folder:" },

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
  "dir.unsupported_version": {
    th: "ไฟล์ข้อมูลในโฟลเดอร์นี้บันทึกโดย Contact Tray รุ่นใหม่กว่า กรุณาอัปเดตโปรแกรมก่อน อย่ากู้คืนจากไฟล์สำรอง",
    en: "The data file in this folder was saved by a newer version of Contact Tray. Update this app first; do not restore a backup.",
  },
  "dir.unreadable": {
    th: "อ่านไฟล์ข้อมูลในโฟลเดอร์นี้ไม่ได้ (สิทธิ์การเข้าถึง โปรแกรมซิงก์ หรือไดรฟ์ยังไม่พร้อม) ตรวจสอบว่าเปิดโฟลเดอร์ได้ตามปกติแล้วลองอีกครั้ง",
    en: "The data file in this folder could not be read (permissions, a sync app, or a drive that is not ready). Check that you can open the folder normally and try again.",
  },
  "dir.inside_app_folder": {
    th: "โฟลเดอร์นี้เป็นของตัวโปรแกรมเอง (โฟลเดอร์ติดตั้งหรือโฟลเดอร์ตั้งค่า) การอัปเดตหรือถอนการติดตั้งอาจลบทิ้งได้ เลือกโฟลเดอร์ของคุณเอง เช่น ใน Documents",
    en: "This folder belongs to the app itself (its install or settings folder); updating or uninstalling the app could delete it. Choose a folder of your own, for example in Documents.",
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
  "settings.folder_changed": {
    th: "บันทึกรายชื่อของคุณลงโฟลเดอร์ใหม่แล้ว (โฟลเดอร์เดิมไม่ถูกลบ)",
    en: "Your contacts were saved to the new folder (the old folder was not deleted).",
  },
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
  "err.data_file_repair_failed": {
    th: "ไฟล์ข้อมูลเสียหายและยังซ่อมไม่ได้ จึงยังไม่ได้บันทึกการเปลี่ยนแปลงนี้ รายชื่อของคุณยังอยู่ในโปรแกรมครบ อย่าเพิ่งปิดโปรแกรม ตรวจดูว่าไม่มีโปรแกรมอื่น (โปรแกรมซิงก์ โปรแกรมป้องกันไวรัส) ใช้โฟลเดอร์นี้อยู่แล้วลองอีกครั้ง หรือใช้ “เปลี่ยนโฟลเดอร์ข้อมูล” ในตั้งค่าเพื่อบันทึกทั้งหมดลงโฟลเดอร์ใหม่",
    en: "Your data file is damaged and could not be repaired yet, so this change was not saved. Your contacts are still here in the app — do not close it. Make sure no other program (sync app, antivirus) is holding the folder and try again, or use Change data folder in Settings to save everything to a new folder.",
  },
  "err.config_save_failed": { th: "บันทึกการตั้งค่าไม่สำเร็จ", en: "Could not save the settings." },
  "err.hotkey_unavailable": {
    th: "ใช้ปุ่มลัดนี้ไม่ได้ (รูปแบบไม่ถูกต้องหรือมีโปรแกรมอื่นใช้อยู่)",
    en: "That shortcut cannot be used (invalid format or taken by another app).",
  },
  "err.autostart_failed": { th: "ตั้งค่าเปิดอัตโนมัติไม่สำเร็จ", en: "Could not change the start-at-login setting." },
  "err.target_has_data": { th: "โฟลเดอร์ปลายทางมีไฟล์ข้อมูลอยู่แล้ว เลือกโฟลเดอร์ว่าง", en: "The target folder already contains data. Choose an empty folder." },
  "err.inside_app_folder": {
    th: "โฟลเดอร์นี้เป็นของตัวโปรแกรมเอง (โฟลเดอร์ติดตั้งหรือโฟลเดอร์ตั้งค่า) การอัปเดตหรือถอนการติดตั้งอาจลบทิ้งได้ เลือกโฟลเดอร์ของคุณเอง เช่น ใน Documents",
    en: "This folder belongs to the app itself (its install or settings folder); updating or uninstalling the app could delete it. Choose a folder of your own, for example in Documents.",
  },
  "err.window_error": { th: "ซ่อนหน้าต่างไม่สำเร็จ", en: "Could not hide the window." },
  "err.unknown": { th: "เกิดข้อผิดพลาดที่ไม่คาดคิด", en: "An unexpected error occurred." },
};

export function t(key: string, lang: Lang): string {
  const entry = DICT[key];
  return entry ? entry[lang] : key;
}
