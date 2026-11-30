# Manual test checklist (Windows)

The GUI behavior below cannot be covered by automated tests. Run it on a real
Windows machine with a release or `npm run tauri dev` build. Use fictional data
only (for example "Somchai Test", `somchai@example.com`). Each item has a
one-line Thai summary.

Before starting: remove the app's config folder
(`%APPDATA%\io.github.sallmonz.contact-tray`) so the first run starts clean.

## 1. Tray icon and toggle
(ไอคอน tray ปรากฏ คลิกซ้ายสลับเปิด/ปิดหน้าต่าง)
1. Start the app. No window should appear after setup is done (see item 7).
2. Look in the system tray (check the hidden-icons overflow too).
3. Left-click the icon: the window opens, centered, focused.
4. Left-click the icon again: the window closes (it must not flicker closed and
   reopen).
5. Right-click: menu shows Open, Settings, Quit. Open shows the window;
   Settings shows the window on the settings view; Quit exits the app and
   removes the icon.

Expected: icon present, left-click toggles, menu items work.

## 2. Hotkey opens and focuses search
(hotkey เปิดหน้าต่างและโฟกัสช่องค้นหา)
1. With the window hidden and another app focused, press `Ctrl+Shift+Space`.
2. The window opens centered on the monitor where the mouse cursor is.
3. The search box has the keyboard focus: type "som" without clicking.
4. Press the hotkey again: the window closes.
5. On a multi-monitor setup, repeat with the cursor on each monitor.

Expected: window appears on the cursor's monitor, search box focused.

## 3. Conflicting hotkey shows a warning
(ตั้ง hotkey ซ้ำกับแอปอื่นแล้วเห็นข้อความเตือน)
1. Run another app that owns a global hotkey (for example `Ctrl+Alt+K`).
2. Open Settings, set the hotkey to the same combination, save.
3. A visible error message appears; saving reports failure.
4. The OLD hotkey still works; reopen Settings and the old value is shown.
5. Also try an invalid value (for example `Ctrl+Banana`): same kind of
   message, no crash.
6. Startup case: quit the app, start the other app first with the app's saved
   hotkey, then start Contact Tray. Open the window from the tray: a warning
   that the hotkey is unavailable is shown once.

Expected: failures are always shown, never silent; old hotkey stays active.

## 4. Esc and click-away close the window
(Esc และคลิกที่อื่นปิดหน้าต่าง)
1. Open the window and press Esc: it closes.
2. Open it again and click on another window or the desktop: it closes.

Expected: both close the window.

## 5. Folder picker does not dismiss the window
(เลือกโฟลเดอร์ในหน้า First-run แล้วหน้าต่างไม่หายไปเอง)
1. Start with a clean config. The first-run screen appears immediately.
2. Click the choose-folder button. The native folder dialog opens.
3. Pick a folder (for example `C:\Users\you\ContactTestData`) or cancel.
4. Back in the app, the window is still visible and did not close while the
   dialog was open or after it closed.
5. Repeat from Settings, "change data folder".
6. After the dialog is closed, click away from the window: it closes again
   (the dialog guard is released).

Expected: window stays through the dialog, normal blur-close resumes after.

## 6. Thai names render correctly
(พิมพ์ชื่อไทยแสดงสระวรรณยุกต์ถูกต้อง)
1. Add a contact named "สมชาย ทดสอบ" and another "ปิ่นโต ใจดี" with fictional
   emails.
2. Check that vowels and tone marks (ิ ่ ้ ๊ ็ ์) sit correctly above and below
   consonants in the list and edit form, in the input box as well.
3. Search "สมชาย", then a partial like "ปิ่น"; also search with a different
   tone-mark or vowel order variant and confirm the contact still matches.

Expected: correct rendering and search matching.

## 7. Data persists across restarts
(ปิด/เปิดแอปใหม่ข้อมูลยังอยู่)
1. Add two or three fictional contacts.
2. Quit from the tray menu and start the app again.
3. The window stays hidden (setup done); open it with the hotkey.
4. All contacts are present; the first-run screen is not shown.

Expected: data intact, no first-run screen after setup.

## 8. Reuse an existing data folder
(copy โฟลเดอร์ไปเครื่อง/ที่อื่นแล้วเลือก "ใช้โฟลเดอร์เดิม" ได้)
1. Copy the data folder (with `contacts.json`) to another location, or to
   another computer.
2. On a clean config (first-run), choose the copied folder.
3. The app detects the existing data and offers to use it; choose "use
   existing".
4. The contacts from the copy appear. Nothing was overwritten.

Expected: existing data is offered and loads without loss.

## 9. Data folder deleted while the app runs
(ลบโฟลเดอร์ข้อมูลตอนแอปเปิดอยู่แล้วเห็นหน้าเลือกโฟลเดอร์ ไม่ crash)
1. With the app running and set up, delete the data folder in Explorer.
2. Open the window (hotkey) and search.
3. The app shows the choose-folder screen (or a clear data-missing error that
   leads to it). It does not crash or exit.
4. Pick a folder and confirm the app works again.

Expected: graceful recovery, no crash.

## 10. Autostart toggle
(autostart เปิด/ปิดได้)
1. In Settings enable "start with Windows", save.
2. Check Task Manager > Startup apps (or `shell:startup` / registry
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`): an entry exists.
3. Disable it, save: the entry is gone.
4. Enable again, sign out and in: the app starts in the tray with no window.

Expected: the OS entry matches the setting; saving shows no error.
