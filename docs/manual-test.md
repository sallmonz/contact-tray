# Manual test checklist (Windows)

ไทย: [manual-test.th.md](manual-test.th.md)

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

## 11. Unwritable folder at first run
(เลือกโฟลเดอร์ที่เขียนไม่ได้ตอนเปิดครั้งแรก แล้วเห็นข้อความอธิบาย)
1. Start with a clean config. On the first-run screen keep "Create new".
2. Click the choose-folder button and pick a folder you cannot write to (for
   example `C:\Windows\System32`, or a folder whose Security tab denies you
   Write).
3. Read the message under the path.

Expected: "Cannot write to this folder. Choose another one or check its
permissions." No file is created there; you can pick another folder.

## 12. Damaged `contacts.json` is recovered from `.bak`
(contacts.json เสียหาย แอปกู้จาก .bak และแสดงข้อความแจ้ง)
1. With the app set up, add contacts "Somchai Test" and then "Malee Test"
   (two saves, so `contacts.json.bak` exists).
2. Quit from the tray menu. Open `contacts.json` in Notepad, delete the last
   few characters, save.
3. Start the app and open the window.

Expected: a banner "The data file was damaged; it was restored from the
latest backup." The list shows the backup's contacts ("Somchai Test"; the
last change may be missing). After the next added contact, `contacts.json` is
valid again (open it in Notepad).

## 13. "Create new" on a folder that already has data
(เลือก "สร้างใหม่" ในโฟลเดอร์ที่มีข้อมูลอยู่แล้ว แอปถามก่อน ไม่เขียนทับ)
1. Clean config. Choose "Create new" and pick a folder that already contains
   a `contacts.json` from an earlier test.
2. Read the question; first click Cancel, then repeat and click "Use it".

Expected: "A data file already exists here — use it?" with Use it / Cancel.
Cancel changes nothing (file date unchanged). Use it opens the existing
contacts; nothing was overwritten.

## 14. Add, edit, delete and duplicate email
(เพิ่ม แก้ไข ลบ และอีเมลซ้ำ ในหน้าต่างจริง)
1. Click "Add contact", enter name "Somchai Test", nickname "Chai", email
   `somchai@example.com`, company "Acme Test", Save. The card opens.
2. Click Edit, change the job title to "Sales", add a second email
   `chai@example.com`, Save. The card shows both emails.
3. Add another contact with email `SOMCHAI@example.com`.
4. Edit "Malee Test" (create it first) and give it the email
   `chai@example.com`.
5. Open "Somchai Test", click Delete, then Cancel; then Delete, Yes, delete.

Expected: step 3 opens the existing "Somchai Test" card with "This contact
already exists" (no new contact). Step 4 shows "That email already belongs to
another contact." and saves nothing. Step 5: Cancel keeps it, Yes removes it
from search.

## 15. Paste `Name <address>` from real Outlook
(copy อีเมลจาก Outlook จริง ทั้งแบบเติมอัตโนมัติและกด Ctrl+V เอง)
1. Add a contact with email `somchai@example.com`.
2. In Outlook, right-click a recipient whose address is `somchai@example.com`
   (or type `Somchai Test <somchai@example.com>` in a draft and copy it) and
   choose Copy.
3. Prefill: press the hotkey. The box shows `somchai@example.com` and the
   contact is listed.
4. Manual paste: turn clipboard prefill off in Settings, open the window,
   press Ctrl+V in the search box.

Expected: in both cases the search box finds "Somchai Test" (the manual paste
shows the full `Name <address>` text, and the contact is still listed). Also
try a copied `mailto:somchai@example.com` link: same result.

## 16. Unknown email + Enter creates a prefilled add form
(วางอีเมลที่ยังไม่มีแล้วกด Enter จะเปิดฟอร์มเพิ่มพร้อมอีเมล)
1. Copy `New Person <new.person@example.com>` (an address not in the list).
2. Open the window (or paste it with Ctrl+V) and press Enter at once.
3. Repeat with plain text "Pinto Test" and Enter.

Expected: step 2 opens "New contact" with the email field
`new.person@example.com`. Step 3 opens it with the name "Pinto Test". Enter on
an empty box with no contacts does nothing.

## 17. Language switch
(สลับภาษาไทย/อังกฤษในหน้าตั้งค่า)
1. Settings, Language: ไทย, Save.
2. Check the settings screen, then the search screen, a card and the form.
3. Switch to English, Save; then to System, Save.

Expected: every screen switches language immediately after Save, with no
untranslated keys (text like `search.add`). System follows the Windows display
language.

## 18. Thai-named data folder path
(โฟลเดอร์ข้อมูลที่มีชื่อภาษาไทย)
1. Create `Documents\ข้อมูลรายชื่อ` in Explorer.
2. Clean config, "Create new", pick that folder. Add "สมชาย ทดสอบ".
3. Quit and start again; open Settings.

Expected: the folder is accepted, contacts survive the restart, and Settings
shows the Thai folder name correctly.

## 19. Data folder inside OneDrive
(โฟลเดอร์ข้อมูลอยู่ใน OneDrive)
1. Choose (or "Change data folder…" to) a folder inside your OneDrive folder.
2. Add a contact, wait for OneDrive's green tick on `contacts.json`.
3. Edit the contact again a few times quickly.

Expected: saves never fail with an error, the file syncs, and no
`contacts.json.tmp` file is left behind after OneDrive settles.

## 20. Launching the app twice
(เปิดแอปซ้ำ จะแสดงหน้าต่างของตัวที่ทำงานอยู่ ไม่มีไอคอน tray ที่สอง)
1. With the app running and its window hidden, start Contact Tray again from
   the Start menu.
2. Hide the window, start it again from the installed shortcut.
3. Check the tray and Task Manager.

Expected: each second launch just shows the existing window. There is only
one tray icon, one `Contact Tray` process, and no hotkey warning.

## 21. Tray Settings during first run
(กด Settings จาก tray ระหว่างหน้าเปิดครั้งแรก ยังอยู่หน้าเลือกโฟลเดอร์)
1. Clean config: the first-run screen is shown.
2. Right-click the tray icon, choose Settings.

Expected: the first-run screen stays (Settings needs a data folder first);
no error, no blank window.

## 22. Esc then hotkey quickly
(กด Esc แล้วกด hotkey ทันที หน้าต่างไม่ค้างหายไป)
1. Open the window with the hotkey, press Esc, and immediately (within about
   a quarter of a second) press the hotkey again.
2. Press the hotkey once more.

Expected: the first quick press may be ignored (a 300 ms guard stops a tray
click from re-opening a window that just lost focus); the next press always
opens the window. The window never flickers open and closed.

## 23. Click away while typing in the form keeps the typed values
(คลิกไปที่อื่นระหว่างกรอกฟอร์ม ข้อความที่พิมพ์ยังอยู่)
1. Click "Add contact", type name "Somchai Test" and part of a company name.
2. Click on Outlook (the window hides), copy something, press the hotkey.
3. Repeat from the Edit form of an existing contact.

Expected: the form comes back with everything you typed, the cursor in the
field you were in. (A card or Settings screen returns to search instead.)

## 24. Data file deleted while the app runs
(ลบไฟล์ข้อมูลตอนแอปเปิดอยู่ แอปแจ้งว่าบันทึกใหม่แล้ว และไฟล์กลับมาทันทีพร้อมรายชื่อครบ)
1. With three contacts saved, delete `contacts.json` (and also
   `contacts.json.bak` in a second run) in Explorer while the app runs.
2. Open the window and type in the search box.
3. Look at the folder in Explorer; open `contacts.json` in Notepad.
4. Add a fourth contact and check the file again.

Expected: after step 2 a banner says the data file was removed outside the
app and the app has saved your contacts again (no action needed); the three
contacts are still listed. At step 3 `contacts.json` is already back with all
three contacts (not the older backup), without any change by you. After
step 4 it has all four.

Variant, both files gone then restart: delete `contacts.json` and
`contacts.json.bak`, open the window and type until the banner appears, then
quit from the tray menu and start the app again. Expected: all contacts are
still there.

Variant, Settings while the banner shows: after the banner, open Settings and
press Save. Expected: the contacts are still listed afterwards (Settings does
not reload an older or empty list).

Variant, file cannot be written back (Windows): before deleting, make the
folder unwritable for your user (Properties, Security, Advanced: deny
"Create files / write data" on the folder only), delete the file as an
administrator, type in the search box. Expected: the banner says
the contacts will be saved on your next change and they are still listed.
Remove the deny entry, type again: the file comes back with all contacts.

## 25. Unavailable data folder at startup
(โฟลเดอร์ข้อมูลอยู่ใน USB ที่ถอดออก ตอนเปิดแอปเห็นหน้าอธิบายพร้อมปุ่มลองอีกครั้ง)
1. Set the data folder to a folder on a USB drive, add a contact, quit.
2. Unplug the drive, start the app.
3. Read the screen; plug the drive back in; click "Try again".

Expected: the window opens on "Choose where to keep your data" with an
explanation that the folder cannot be found right now, the old folder path,
a warning not to choose "Create new", and a "Try again" button. After plugging
the drive in, Try again opens the search with the contact.

Variant, unplugged while the app runs: with the app open and contacts saved
on the USB drive, unplug it and type in the search box (the setup screen with
"Try again" appears). Plug it back in and click "Try again". Expected: the
search shows all contacts, and `contacts.json` on the drive has all of them
(nothing was replaced by an empty list).

## 26. A folder inside the install folder is refused
(เลือกโฟลเดอร์ในที่ติดตั้งโปรแกรม แอปไม่ยอมรับ)
1. Clean config. Choose "Create new" and pick the install folder (default per
   user: `%LOCALAPPDATA%\Contact Tray`) or a new subfolder of it.
2. Also try `%APPDATA%\io.github.sallmonz.contact-tray`.
3. In Settings, "Change data folder…" to the install folder.

Expected: "This folder belongs to the app itself …" each time; no data file
is created there and the data folder setting does not change.

## 27. The picker opens at the suggested Documents folder
(หน้าต่างเลือกโฟลเดอร์เปิดที่ Documents\Contact Tray ที่แนะนำ)
1. Clean config. The first-run screen shows "Suggested folder:
   C:\Users\you\Documents\Contact Tray".
2. Click the choose-folder button.
3. Repeat from Settings, "Change data folder…".

Expected: the dialog opens in Documents with "Contact Tray" proposed (or
inside it if it exists). Creating it with the dialog's New folder button and
selecting it works. Nothing was created before you chose it.

## 28. Data file from a newer app version
(ไฟล์ข้อมูลจากโปรแกรมรุ่นใหม่กว่า แอปบอกให้อัปเดต ไม่ใช่ให้กู้จาก .bak)
1. Quit the app. In `contacts.json` change `"schema_version": 1` to
   `"schema_version": 2`, save.
2. Start the app.

Expected: the setup screen says the file was saved by a newer version and to
update the app; it does not suggest restoring a backup. The file is not
modified. (Change it back to 1 and click "Try again" to continue.)

## 29. IME Enter in the search box
(พิมพ์ภาษาไทย/ญี่ปุ่นด้วย IME แล้วกด Enter เพื่อยืนยันคำ ต้องไม่เปิดฟอร์มเพิ่มรายชื่อ)
1. Turn on a Japanese (or another composing) IME. Click in the search box,
   type a word so a candidate list appears, press Enter to confirm it.

Expected: the word is confirmed in the box; no card or add form opens. A
second Enter (no longer composing) behaves as usual.

Variant, macOS: repeat with the Japanese (Kana) or Thai input source on a Mac
(WKWebView sends the confirming Enter after the composition ends). Expected:
the same, the confirming Enter opens nothing.

## 30. Damaged data file while the app runs, then quit and reopen
(ไฟล์ข้อมูลเสียหายตอนแอปเปิดอยู่ แอปบันทึกรายชื่อจากหน่วยความจำกลับทันที เก็บไฟล์เสียไว้เป็น contacts.damaged-… ปิดแล้วเปิดใหม่รายชื่อครบ)
1. Add "Somchai Test", then "Malee Test" (the `.bak` now has only Somchai).
2. With the app running, open `contacts.json` in Notepad, delete the last few
   lines so it is no longer valid, save.
3. Open the window and type in the search box.
4. Look at the folder in Explorer.
5. Without making any change, quit from the tray menu and start the app again.

Expected: after step 3 a banner says the data file was damaged outside the app
and your contacts were saved to the data file again; no action is needed; the
damaged file was kept beside it with a name starting with `contacts.damaged-`.
At step 4 `contacts.json` is valid again with both contacts and a
`contacts.damaged-<date>T<time>Z.json` file holds the broken text exactly as
you saved it. After step 5 both contacts are listed and no "restored from the
latest backup" banner appears. Repeat step 2 once more: a second
`contacts.damaged-…json` appears and the first one is unchanged.

Variant, newer-version file: instead of breaking the file in step 2, change
`"schema_version": 1` to `2` while the app runs and search. Expected: the
"newer version" message; the file is NOT renamed or changed and no
`contacts.damaged-` file appears. (Change it back to 1 afterwards.)

## 31. Change data folder while the data file is damaged or missing
(เปลี่ยนโฟลเดอร์ข้อมูลตอนไฟล์ข้อมูลเสียหายหรือถูกลบ โฟลเดอร์ใหม่ได้รายชื่อครบ)
1. With "Somchai Test" and "Malee Test" saved, break `contacts.json` in Notepad
   as in item 30 (do not search afterwards).
2. Open Settings, "Change data folder…", pick a new empty folder.
3. Open the new folder in Explorer; open its `contacts.json` in Notepad.
4. Repeat with `contacts.json` deleted instead of broken.
5. Repeat with a new folder that already contains a `contacts.json.bak`.

Expected: in steps 2 and 4 the move succeeds ("Your contacts were saved to the
new folder …"), the new folder has `contacts.json` and `contacts.json.bak`
with both contacts, the search shows both, and the old folder is still there
(with its data file written back and, in step 2, a `contacts.damaged-…json`).
Step 5 shows "The target folder already contains data …", the data folder in
Settings does not change and the existing `.bak` there is untouched.

## 32. Thai wording of the data-file messages
(ตรวจถ้อยคำภาษาไทยของข้อความเรื่องไฟล์ข้อมูล)
1. Set the language to ไทย. Repeat item 24 (delete the file) and item 30
   (damage the file) and read each banner.

Expected: the messages say the app saved your contacts to the data file again
("ลงไฟล์ข้อมูลอีกครั้ง"), not that it created a new or different file, and the
damaged-file message mentions `contacts.damaged-`. The meaning matches the
English messages.

## 33. Damaged data file with no usable backup while the folder is busy
(ไฟล์ข้อมูลเสียหาย ไม่มีไฟล์สำรอง และโฟลเดอร์ถูกใช้อยู่ แอปเก็บรายชื่อไว้และลองใหม่เอง ห้ามปิดแอป)
1. Use a new data folder and add one contact "Somchai Test" (one save, so
   there is no `contacts.json.bak`; delete it if there is one).
2. Make the folder unwritable for your user (Properties, Security, Advanced:
   deny "Create files / write data" on the folder only). Break `contacts.json`
   in Notepad as an administrator.
3. Open the window and type in the search box; then try to add a contact
   "Malee Test".
4. Remove the deny entry; type in the search box again.
5. Quit and start the app again.

Expected: at step 3 a banner says the data file was replaced by a damaged copy
and your contacts could not be saved yet, and not to quit; "Somchai Test" is
still listed; saving the new contact shows "Your data file is damaged and could
not be repaired yet, so this change was not saved …" (mentioning Change data
folder) under the form, and the form stays open with "Malee Test" still typed
in; `contacts.json` still holds the broken text and no `contacts.damaged-…json`
file appears. At step 4 the
"saved your contacts to the data file again" banner appears, `contacts.json`
has the contact and exactly one `contacts.damaged-…json` holds the broken text.
After step 5 the contact is listed.

Variant, Change data folder as the way out: repeat steps 1 to 3, then (folder
still blocked) open Settings, "Change data folder…" and pick a new empty
folder. Expected: the move succeeds and the new folder has "Somchai Test".

Variant, backup removed after the failure: with two contacts saved (so a
`contacts.json.bak` exists), block the folder and break `contacts.json`, search
(banner), then delete `contacts.json.bak` as an administrator, remove the deny
entry and add a contact. Expected: the add succeeds, `contacts.json` has all
contacts and one `contacts.damaged-…json` holds the broken text.

## 34. Contact card keys and delete confirmation
(ปุ่มลัดหน้ารายชื่อและการยืนยันการลบ; การกดค้าง Del ต้องไม่ลบซ้ำ)
1. With a contact "Somchai Test" saved, open it from the search (Enter).
2. Check the key hints under the buttons: "Backspace = back · Del = delete".
3. Press Backspace. Open the contact again and press Esc.
4. Open the contact and press Del.
5. Press Backspace. Press Del again, then Esc.
6. Press Del, then Enter.
7. Add the contact again. Open it, then press and HOLD Del for about 2 seconds.
8. Release, then press Del once more.
9. Open a contact, hold Ctrl and press Backspace and Del.
10. Open a contact, press Del, then press Tab until "Cancel" has focus and press Enter.

Expected: step 3, both keys return to the search. Step 4: the question "Delete
this contact?" appears with the hint "Enter or Del = delete · Backspace or Esc =
cancel". Step 5: Backspace and Esc only close the question; the contact card
stays open and nothing is deleted. Step 6: the contact is deleted and the search
list no longer shows it. Step 7: holding Del opens the question and does NOT
delete; the question stays open after the key is released. Step 8: the contact
is deleted (one fresh press confirms). Step 9: nothing happens. Step 10: Enter presses Cancel: the question closes, the contact stays and is not deleted.

## 35. Add/edit form keys
(ปุ่มลัดในฟอร์ม: Enter บันทึก, Shift+Enter ขึ้นบรรทัดใหม่ในบันทึก, Esc ยกเลิก, Backspace ยกเลิกเฉพาะนอกช่องพิมพ์เมื่อยังไม่ได้แก้อะไร)
Needs the Microsoft Japanese IME (or another Chinese/Korean IME that shows an
underlined candidate while you type) installed for step 11. The Windows Thai
keyboard has no composition step, so it cannot test this.
1. Click "Add contact". Check the hint under the buttons: "Enter = save ·
   Shift+Enter = new line in notes · Esc = cancel".
2. Type "Keys Test" in Name and "keys@example.com" in Email, then press Enter.
3. Edit the contact. Click in Notes, type "a", press Shift+Enter, type "b",
   then press Enter.
4. Edit again. Click in Nickname, type "xyz" and press Backspace three times.
5. Click an empty part of the window (not a field), then press Backspace.
6. Edit again, type "q" in Name, click an empty part of the window, press
   Backspace; then press Esc.
7. Edit again, click the "×" next to the email, click an empty part of the
   window and press Backspace; then press Esc.
8. Edit again, put "not-an-email" in an email field and press Enter.
9. Press Tab until "Cancel" has focus and press Enter.
10. Edit again, hold Esc for about 2 seconds.
11. Edit again, in Name switch to the Japanese IME, type "nihon" (an underlined candidate
    appears), press Esc once, then type "nihon" again and press Enter to
    confirm the candidate.

Expected: step 2 saves and shows the card. Step 3: Shift+Enter adds a new line
in Notes (nothing is saved), Enter saves, and the card shows "a" and "b" on two
lines. Step 4: the letters are deleted one by one, the form stays open. Step 5:
the form had no changes left, so it closes without saving and shows the card.
Step 6: Backspace does nothing, "q" stays; Esc closes the form without saving
"q". Step 7: Backspace does nothing (the email is still removed on screen); Esc
closes the form and the email is still on the contact. Step 8: it is not saved;
"Fix the invalid emails before saving" appears. Step 9: Cancel is pressed (the
form closes, nothing saved). Step 10: the form closes once and the window
stays open on the card (it does not go on to the search or hide). Step 11: Esc
only cancels the candidate, the form stays open; Enter only confirms the
candidate and does not save.

## 36. Card and form layout and bottom space (560×420 window)
(เลย์เอาต์หน้ารายชื่อตรงกับฟอร์ม และมีที่ว่างใต้ปุ่ม)
1. Add a contact with every field filled: Name "Somchai Test", Nickname,
   Company, Job title, two emails (one very long, for example
   "a-very-long-address-for-testing-1234567890@example-company-name.example"),
   and Notes with five lines and one very long line with no spaces. Add a second
   contact with only a name.
2. Open the first contact. Then click Edit and compare the two screens
   (the window stays at its normal 560×420 size).
3. Scroll to the very bottom of the card and of the form.
4. Open the second contact.
5. Repeat step 2 with Thai text in every field.

Expected: the card shows the title in the same place as the form's heading and
the labels Name, Nickname, Email, Company, Job title, Notes in the same order
and with the same size and position as in the form; each value sits where the
form's input is. Each email is on its own line. Notes keep their line
breaks. Long values wrap inside the window; there is no sideways scroll. At the
bottom of the card (Back, Delete, Edit) and of the form (Cancel, Save) there is
a clear empty space (about 16 px) under the buttons. Step 4: empty fields show
"—". Thai text shows correctly, no clipped characters.

In all three places the key-hint text (form: "Enter = save ..."; card: "Backspace = back · Del = delete";
delete confirmation: "Enter or Del = delete ...") sits on the SAME row as the buttons, on the left, like the
search screen: vertically centered with the buttons, never below them, and not wrapping past two lines
(on the delete confirmation the question "Delete this contact?" is on its own line above that row).
