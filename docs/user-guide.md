# Contact Tray user guide

This guide is for people who just want to use the app. You do not need to know anything about programming. A Thai version is in [user-guide.th.md](user-guide.th.md).

Names of buttons and fields are shown in **bold**, exactly as they appear in the app (English language). The people in the examples (such as Somchai Jaidee, somchai@acme.example, ACME) are made up.

## 1. Install

1. Open the official Releases page: https://github.com/sallmonz/contact-tray/releases
2. Download the Windows installer, the file ending in `-setup.exe`.
   - Version 1.0.0 is published for Windows only. There is no macOS installer on the Releases page yet because it has not been tested. If you build the app yourself on a Mac, or a later release offers a `.dmg`, the notes marked "macOS" below apply to it.
3. Run the installer.

### Why you will see a security warning

The installer is not code-signed yet. Code signing needs a paid certificate from Microsoft or Apple, which this project does not have. Because of that, Windows (and macOS, for a macOS build) shows a warning for any program they do not recognize. The warning does not mean the file is bad, but it does mean you should be careful where you got it from. Download only from the official Releases page above, never from a link someone sent you or from another website.

### Windows: SmartScreen

If you see "Windows protected your PC":

1. Click **More info**.
2. Click **Run anyway**.

### macOS: Gatekeeper

This applies only to a macOS build you make yourself or to a future release; 1.0.0 has no macOS installer.

If macOS says it cannot open the app because the developer cannot be verified (or that Apple could not check it for malicious software):

1. Click **Done** (or **OK**) to close the message. Do not click **Move to Trash**.
2. Open System Settings and go to **Privacy & Security**.
3. Scroll down to the **Security** part. Next to the message about Contact Tray, click **Open Anyway**.
4. Confirm with **Open Anyway** (or **Open**) in the next window. You may be asked for your password.

On recent macOS versions this is the reliable way. The older trick (right-click or Control-click the app in Applications and choose **Open**) often no longer offers a way to open an unsigned app; on older macOS versions it may still work.

You only need to do this the first time.

## 2. First run: choose where to keep your data

The first time you start the app (and on any new computer) it shows **Choose where to keep your data**. You pick the folder where your contact list will be saved. There are two options:

- **Create new in the folder I choose**: for a brand new, empty contact list. This is selected by default.
- **Use an existing folder I copied**: for when you already have a Contact Tray data folder, for example copied from your old computer.

Steps:

1. Select one of the two options.
2. Click **Choose folder…** and pick a folder in the window that opens. The app checks it straight away. The window starts at the suggested folder, `Contact Tray` inside your Documents folder, which the screen also shows as **Suggested folder:**. If it does not exist yet, create it with the window's New folder button, or pick any other folder.
3. If the check passes, the app opens the search window.

What the messages mean:

- **The folder is ready.** The folder can be used.
- **That folder does not exist.** (existing-folder option) The folder you picked is not there. Pick another one.
- **That path is not a folder.** You picked something that is not a folder.
- **Cannot write to this folder. Choose another one or check its permissions.** The app cannot save files there (for example a read-only location). Pick another folder, such as one inside Documents.
- **No data file in this folder. Pick the folder you copied, or choose “Create new”.** You chose the existing-folder option, but this folder has no contact data. Pick the folder you actually copied, or switch to **Create new in the folder I choose**.
- **A data file already exists here — use it?** You chose to create a new list, but the folder already has contact data. The app will not overwrite it. Click **Use it** to keep working with that data, or **Cancel** and pick a different folder.
- **The data file in this folder is damaged and cannot be read.** The folder's data cannot be opened and no usable backup was found. Pick another folder, or restore a copy of the folder from your own backup.
- **The data file in this folder was saved by a newer version of Contact Tray. Update this app first; do not restore a backup.** Install the latest version, then pick the folder again. Restoring `contacts.json.bak` would throw away the newer data.
- **The data file in this folder could not be read (permissions, a sync app, or a drive that is not ready).** Check that you can open the folder normally (for example that OneDrive has finished starting or the USB drive is plugged in) and try again.
- **This folder belongs to the app itself (its install or settings folder); updating or uninstalling the app could delete it.** Pick a folder of your own, for example in Documents.

**Warning: never choose the folder where the program is installed** (for example `C:\Program Files`, or Applications on a Mac). Windows may not let the app write there, and the data could be lost when the app is updated or uninstalled. A folder in Documents works well. The app refuses its install folder and its own settings folders with the message above.

## 3. Daily use

### Open the window

- Press the shortcut `Ctrl+Shift+Space` (on a Mac: `Cmd+Shift+Space`). Press it again to close the window. You can change the shortcut in Settings.
- Or click the Contact Tray icon: in the Windows system tray (you may need the `^` arrow to see hidden icons) or in the macOS menu bar. Right-click the icon for a small menu with Open, Settings and Quit (these three menu words are always shown in English).
- The app keeps running in the background after you close the window. To stop it completely, right-click the icon and choose Quit.
- Starting Contact Tray again (for example from the Start menu) while it is already running does not start a second copy: it just shows the window.

The window closes when you click on another window. On the search screen, Esc also closes the window. On the other screens (a contact, the add/edit form, Settings) Esc goes back one step instead and does not save anything. If you click away while filling in the add/edit form, what you typed is kept: open the window again and carry on (handy for copying a company name or a second email from Outlook).

### Search

Start typing in the box (**Search name, nickname, company or email**). Results appear as you type.

- The search looks in name, nickname, email, company, job title and notes. It does not care about upper or lower case, and a part of a word is enough (typing `acme` finds `somchai@acme.example`).
- If you type several words separated by spaces, a contact must match every word.
- Order of results, best first: an exact email match; then nickname; then name; then part of an email; then company or job title; then notes. Within the same level, the most recently changed contact comes first. With an empty box, all contacts are shown, most recently changed first (up to 50 results).
- Use the up and down arrow keys to choose a result and press Enter to open it, or click it.

### Paste from Outlook

By default the app fills the search box from your clipboard. So:

1. In Outlook, copy an email address (for example, right-click an address and choose Copy, or copy `Somchai Jaidee <somchai@acme.example>`).
2. Open Contact Tray with the shortcut or the icon.
3. The email address is already in the search box and the matching person is shown. If nobody matches, press Enter (or click **Add contact**): the address is already filled in.

You can also paste by hand: press Ctrl+V (Cmd+V on a Mac) in the search box. If you paste `Somchai Jaidee <somchai@acme.example>` or a `mailto:` link, the app searches for the address alone.

Only text that looks like an email address is pasted; anything else on the clipboard is ignored. If you do not like this, turn it off in Settings (section 6).

### Add a contact

1. Click **Add contact** at the bottom of the search window, or press Enter in the search box when nothing was found. (If you typed an email address in the search box, it is filled in the form; any other text you typed becomes the name.)
2. Fill in **Name**, **Nickname**, **Email**, **Company**, **Job title** and **Notes**. You need at least a name, a nickname or an email.
3. To add more than one email for the same person, click **+ Add email**. The **×** button next to an email removes it.
4. Click **Save**. (**Cancel** or Esc goes back without saving.)

Emails are saved in lower case. If an email does not look valid you will see **Not a valid email address**, and **Fix the invalid emails before saving** when you try to save.

### Duplicate emails

Each email address can belong to only one contact. If you add a new contact whose email is already used, nothing new is created: the app shows the existing contact with the message **This contact already exists**. If you edit a contact and give it an email that belongs to someone else, you get **That email already belongs to another contact.**

### Edit or delete

1. Open a contact (search, then Enter or click).
2. Click **Edit** to change it, then **Save**.
3. Or click **Delete**. The app asks **Delete this contact?**; click **Yes, delete** to confirm or **Cancel** to keep it. Deleting cannot be undone from inside the app.
4. **Back** (or Esc) returns to the search.

### Keyboard shortcuts

| Where | Key | What it does |
| --- | --- | --- |
| Search | Up / Down arrows | Choose a result |
| Search | Enter | Open the chosen contact (nobody found: add the typed text as a new contact) |
| Search | Esc | Hide the window |
| Contact card | Backspace or Esc | Go back to the search |
| Contact card | Del | Ask **Delete this contact?** |
| Delete question | Enter or Del | Delete the contact (press the key again; holding it down does not count) |
| Delete question | Backspace or Esc | Cancel and stay on the contact |
| Add / edit form | Enter | Save (also in the Notes box) |
| Add / edit form | Shift+Enter | New line in the Notes box |
| Add / edit form | Esc | Cancel without saving |
| Add / edit form | Backspace | Cancel, but only when the cursor is not in a text field **and** you have not changed anything in the form (inside a field it deletes a character as usual; once you have edited something it does nothing, use Esc or **Cancel** to leave) |

Enter on a button (for example **Cancel**, also in the delete question) presses that button. The contact card and form keys do nothing while you are composing text with an input method (such as a Japanese, Chinese or Korean one; this includes Esc and Enter), while Ctrl, Alt or Cmd is held, or when the key is held down and repeating.

## 4. Move to a new computer

1. On the old computer, copy the whole data folder (the folder you chose in section 2, which contains `contacts.json`) to a USB drive or cloud drive.
2. On the new computer, install Contact Tray (section 1).
3. Copy the data folder from the USB drive to a folder on the new computer, for example in Documents.
4. Start Contact Tray. The **Choose where to keep your data** screen appears. This is normal: the app remembers the folder in a small settings file that lives on each computer and is not part of the data folder, so a new computer starts with no memory of it.
5. Select **Use an existing folder I copied**.
6. Click **Choose folder…** and pick the folder you copied. The app opens your contacts.

This also works between Windows and Mac, because the data is a plain text file (`contacts.json`, UTF-8) that both can read. Your app settings (shortcut, language and so on) are not copied; set them again in Settings.

## 5. Backup and sharing a folder

### The `.bak` file

Every time you save a change, the app first keeps the previous good version as `contacts.json.bak` in the same folder. This protects you from a damaged main file: if `contacts.json` cannot be read, the app uses `contacts.json.bak` instead and shows **The data file was damaged; it was restored from the latest backup.**

The `.bak` file does NOT protect you from:

- Deleting the whole folder, or losing the computer or disk. The backup is in the same folder.
- A mistake you already saved, such as deleting a contact. The `.bak` is only the version just before your last save, so it will soon be replaced.

### Make your own backups

Copy the whole data folder now and then to a USB drive or cloud drive. Keep copies somewhere that is not the same computer.

### OneDrive, Dropbox and other synced folders

You can choose a folder inside OneDrive or Dropbox as your data folder, which is handy for using the same list on two computers. Please note:

- **Warning: do not have the app open on two computers at the same time with a shared folder.** If both change the contacts, the last save wins and the other computer's changes can be lost.
- Let the sync finish before you open the app on another computer.
- The app notices when the data file was changed from outside and reloads it the next time you search or make a change.
- If the data file disappears while the app is open (for example deleted by a sync app), the app keeps your contacts, writes the file again from memory right away and shows a message. If the file is replaced by a damaged copy, the app keeps the damaged file beside it as `contacts.damaged-<date and time>.json`, saves your contacts from memory as the data file again right away and shows a message (see section 7).

## 6. Settings

Open Settings with the **Settings** button in the search window, or from the right-click menu of the tray icon.

- **Global shortcut**: the keys that open the window. The default is `CmdOrCtrl+Shift+Space`. That means: hold Ctrl (on Windows) or Cmd (on a Mac), hold Shift, and press the space bar. Other keys are written the same way, for example `CmdOrCtrl+Alt+K`. If the shortcut is invalid or already used by another program, you will see an error and the old shortcut keeps working.
- **Prefill an email from the clipboard when opened**: on by default. When on, an email address on the clipboard is placed in the search box each time you open the window.
- **Start automatically at login**: off by default. Turn it on if you want the app to start when you sign in.
- **Language**: **System** (follow the computer), **ไทย** or **English**.
- **Data folder** and **Change data folder…**: shows where your data is. The button lets you pick another folder; the app saves your current contacts from its memory into it (so a damaged or missing data file in the old folder does not matter) and keeps the old folder (it does not delete anything). The new folder must not already contain Contact Tray data; otherwise you will see **The target folder already contains data. Choose an empty folder.** If the old folder cannot be used right now (for example it is on a drive that is not connected, or its data file was saved by a newer version of the app), nothing is changed and a message tells you why. When done you will see **Your contacts were saved to the new folder (the old folder was not deleted).**

Click **Save** to apply the shortcut, clipboard, start-at-login and language choices (you will see **Settings saved.**). **Back** returns without saving those changes. Changing the data folder happens immediately when you pick a folder.

## 7. Troubleshooting

### The shortcut does nothing, or shows a warning

- If another program already uses the same keys, the app shows **The global shortcut could not be registered (another app may use it). Change it in Settings.** Open Settings (right-click the tray icon and choose Settings, or open the window and click **Settings**) and enter a different **Global shortcut**, then **Save**.
- Windows: also check that the app is running (look for the tray icon).
- macOS: if the shortcut does nothing, System Settings → Privacy & Security may need to allow the app (for example under Accessibility or Input Monitoring). This is unverified: the author has not tested on a Mac. You can always open the window by clicking the menu-bar icon.

### I cannot see the tray icon

On Windows the icon may be hidden. Click the small `^` arrow near the clock to show hidden icons; you can drag the Contact Tray icon out onto the taskbar to keep it visible. On a Mac look at the right side of the top menu bar; the app has no Dock icon.

### "The data file was damaged; it was restored from the latest backup."

The main file could not be read, so the app loaded `contacts.json.bak`. Changes made after that backup was taken may be missing. Check your contacts. Your next saved change makes the restored data the main file. If you have your own backup copy, compare it.

### "The data file was removed outside the app"

Something (often a sync app, or tidying up the folder) deleted `contacts.json` while the app was open. The app still has all your contacts in memory and you will see one of two messages:

- **The data file was removed outside the app. The app has saved your contacts again from memory; no action is needed.** The file has already been written again with all your contacts. If this keeps happening, check whether a sync app is deleting the file.
- **The data file was removed outside the app. Your contacts are still here in the app; they will be saved to the file again on your next change.** The app could not write the file right away (for example the folder is locked or read-only for a moment). Nothing is lost: it tries again the next time you search, and adding or editing any contact writes the file with all your contacts. Keep the app open until that has worked.

If the data file was replaced by a damaged copy (for example a sync app or another program wrote half a file), you will see **The data file was damaged outside the app (for example by a sync app). The app has saved your contacts to the data file again from memory; no action is needed.** The damaged file is not deleted: it is kept beside the data file as `contacts.damaged-<date and time>.json` (for example `contacts.damaged-20261201T101500Z.json`, the time is in UTC). You can delete it once you are sure you do not need it; the app never deletes these copies itself.

In the rare case the app cannot do that right away (for example a sync app or antivirus is holding the folder for a moment), you see **The data file was replaced by a damaged copy outside the app and your contacts could not be saved to it yet** instead. Your contacts are still in the app's memory. **Do not quit the app** until they are saved: if you quit now, the app starts again from the older backup (`contacts.json.bak`), so your latest changes are lost; if there is no usable backup, it starts on the damaged-file setup screen and the contacts that were only in the app's memory are lost. Check that your sync app or antivirus is not holding the data folder, then add or edit something so the contacts are saved. When there is no usable backup (or it disappears), the app also keeps trying by itself each time you search; until that has worked, a change is not saved and you see **Your data file is damaged and could not be repaired yet, so this change was not saved.** (the damaged file is not overwritten). If it keeps failing, use **Change data folder…** in Settings: it saves all your contacts from the app's memory into a new folder.

### "The data folder could not be found"

The app shows **The data folder could not be found (it may have been moved or deleted). Please choose a folder again.** This happens, for example, if the folder is on a USB drive that is unplugged, in a OneDrive folder that is not available, or was renamed or deleted.

When this happens at startup (for example the app starts at login before OneDrive or the USB drive is ready), the **Choose where to keep your data** screen explains why the folder cannot be used, shows **Your data folder:** and has a **Try again** button. **Do not choose “Create new” if your folder is only temporarily unavailable**: you would end up with two separate lists. Reconnect the drive or wait for the sync, then click **Try again**. Only if the folder is really gone, pick it again with **Use an existing folder I copied** (for example a copy from your own backup).

### Other messages

- **The data file comes from a newer version of this app. Please update.** (at startup: **The data file was saved by a newer version of Contact Tray.**) Download the latest version from Releases. Do not restore `contacts.json.bak` and do not create a new data file: that would hide the newer data.
- **Your data folder or data file could not be read right now** (at startup). Check that you can open the folder normally, then click **Try again**.
- **Could not read or write the file. If you just finished setup, add one contact first and try again.** Check that the folder is still available and writable.

### Where the app keeps its own settings

The app saves a small file `config.json` (your data folder location, shortcut and so on) on each computer. It is typically here:

- Windows: `%APPDATA%\io.github.sallmonz.contact-tray` (paste this into the File Explorer address bar)
- macOS: `~/Library/Application Support/io.github.sallmonz.contact-tray`

This is separate from your contacts. To see the first-run screen again, quit the app and rename or delete this folder (your contacts in the data folder are not touched).

## 8. Privacy and safety

- Your contacts stay on your computer, in the folder you chose. The app does not connect to the internet, has no accounts and no telemetry. Nothing is sent anywhere.
- The data file (`contacts.json`) is NOT encrypted. Anyone who can open that folder can read it. If the computer could be lost or shared, turn on disk encryption: BitLocker on Windows, FileVault on macOS.
- Download the app only from the official Releases page: https://github.com/sallmonz/contact-tray/releases
- Back up your data folder regularly (section 5).

### Verify your download

Each release on the Releases page has a file `SHA256SUMS.txt`. It lists a checksum (a long string of letters and numbers) for every installer. If your downloaded file gives the same checksum, it is exactly the file that was published.

1. Download the installer and `SHA256SUMS.txt` from the same release on https://github.com/sallmonz/contact-tray/releases
2. Work out the checksum of the installer (replace the file name with the one you downloaded):
   - Windows: open PowerShell in your Downloads folder (in File Explorer, click the address bar, type `powershell` and press Enter), then run:
     `Get-FileHash .\Contact-Tray_1.0.0_x64-setup.exe -Algorithm SHA256`
     The result is in the **Hash** column. If it is cut off with `...`, run the same command with ` | Format-List` added at the end.
   - macOS (only for a future release that offers a macOS file): open Terminal and run `shasum -a 256` followed by the path of the downloaded file, for example:
     `shasum -a 256 ~/Downloads/<file name>`
     The result is the long string before the file name.
3. Open `SHA256SUMS.txt` (for example with Notepad or TextEdit) and find the line with the same file name. The two strings must be identical. Upper or lower case does not matter (Windows shows capital letters).
4. If they differ, do not run the file. Delete it and download it again from the official Releases page. If it still differs, report it (see `SECURITY.md` in the repository).

What this does and does not protect against: the checksum catches a download that was damaged or a file that was swapped on its way to you. But the checksums are on the same page as the installers, so someone who could change that page could change both. That is why you should also only ever download from the official address above, never from a copy somewhere else.

## 9. Known limitations

- Version 1.0.0 is published for Windows only. The macOS version has not been tested by the author and has no installer yet, so macOS notes in this guide may not work as described.
- The installer is not code-signed, so Windows shows a security warning (section 1).
- There are no automatic updates. To update, download the new installer from Releases and install it over the old one. This should not touch your contacts, because they are stored in your data folder, outside the install folder. This has not been fully verified yet, so back up your data folder first if you are unsure (section 5).
- The tray menu (Open, Settings, Quit) is always in English.
