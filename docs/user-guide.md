# Contact Tray user guide

This guide is for people who just want to use the app. You do not need to know anything about programming. A Thai version is in [user-guide.th.md](user-guide.th.md).

Names of buttons and fields are shown in **bold**, exactly as they appear in the app (English language). The people in the examples (such as Somchai Jaidee, somchai@acme.example, ACME) are made up.

## 1. Install

1. Open the official Releases page: https://github.com/sallmonz/contact-tray/releases
2. Download the file for your computer:
   - Windows: the `.exe` installer.
   - Mac with an Apple chip (M1, M2, M3 and newer): the `.dmg` marked as Apple Silicon (aarch64).
   - Mac with an Intel chip: the `.dmg` marked as Intel (x86_64 / x64).
   - Not sure which Mac you have? Click the Apple menu, then **About This Mac**. "Chip: Apple ..." means Apple Silicon; "Processor: Intel ..." means Intel.
3. Run the installer (Windows) or open the `.dmg` and drag Contact Tray into Applications (Mac).

### Why you will see a security warning

The installers are not code-signed yet. Code signing needs a paid certificate from Microsoft or Apple, which this project does not have. Because of that, Windows and macOS show a warning for any program they do not recognize. The warning does not mean the file is bad, but it does mean you should be careful where you got it from. Download only from the official Releases page above, never from a link someone sent you or from another website.

### Windows: SmartScreen

If you see "Windows protected your PC":

1. Click **More info**.
2. Click **Run anyway**.

### macOS: Gatekeeper

If macOS says it cannot open the app because the developer cannot be verified, use either way:

- Right-click (or Control-click) the app in Applications, choose **Open**, then click **Open** again in the window that appears.
- Or open System Settings, go to Privacy & Security, scroll down, and click **Open Anyway** next to the message about Contact Tray. You may be asked for your password.

You only need to do this the first time.

## 2. First run: choose where to keep your data

The first time you start the app (and on any new computer) it shows **Choose where to keep your data**. You pick the folder where your contact list will be saved. There are two options:

- **Create new in the folder I choose**: for a brand new, empty contact list. This is selected by default.
- **Use an existing folder I copied**: for when you already have a Contact Tray data folder, for example copied from your old computer.

Steps:

1. Select one of the two options.
2. Click **Choose folder…** and pick a folder in the window that opens. The app checks it straight away.
3. If the check passes, the app opens the search window.

What the messages mean:

- **The folder is ready.** The folder can be used.
- **That folder does not exist.** (existing-folder option) The folder you picked is not there. Pick another one.
- **That path is not a folder.** You picked something that is not a folder.
- **Cannot write to this folder. Choose another one or check its permissions.** The app cannot save files there (for example a read-only location). Pick another folder, such as one inside Documents.
- **No data file in this folder. Pick the folder you copied, or choose “Create new”.** You chose the existing-folder option, but this folder has no contact data. Pick the folder you actually copied, or switch to **Create new in the folder I choose**.
- **A data file already exists here — use it?** You chose to create a new list, but the folder already has contact data. The app will not overwrite it. Click **Use it** to keep working with that data, or **Cancel** and pick a different folder.
- **The data file in this folder is damaged and cannot be read.** The folder's data cannot be opened and no usable backup was found. Pick another folder, or restore a copy of the folder from your own backup.

Never choose the folder where the program is installed (for example `C:\Program Files`). Windows may not let the app write there, and the data could be lost when the app is updated or uninstalled. A folder in Documents works well.

## 3. Daily use

### Open the window

- Press the shortcut `Ctrl+Shift+Space` (on a Mac: `Cmd+Shift+Space`). Press it again to close the window. You can change the shortcut in Settings.
- Or click the Contact Tray icon: in the Windows system tray (you may need the `^` arrow to see hidden icons) or in the macOS menu bar. Right-click the icon for a small menu with Open, Settings and Quit (these three menu words are always shown in English).
- The app keeps running in the background after you close the window. To stop it completely, right-click the icon and choose Quit.

The window closes when you press Esc or click on another window.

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
3. The email address is already in the search box and the matching person is shown. If nobody matches, click **Add contact**: the address is already filled in.

Only text that looks like an email address is pasted; anything else on the clipboard is ignored. If you do not like this, turn it off in Settings (section 6).

### Add a contact

1. Click **Add contact** at the bottom of the search window. (If you typed an email address in the search box, it is filled in the form; any other text you typed becomes the name.)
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

- Do not have the app open on two computers at the same time. If both change the contacts, the last save wins and the other computer's changes can be lost.
- Let the sync finish before you open the app on another computer.
- The app notices when the data file was changed from outside and reloads it the next time you search or make a change.

## 6. Settings

Open Settings with the **Settings** button in the search window, or from the right-click menu of the tray icon.

- **Global shortcut**: the keys that open the window. The default is `CmdOrCtrl+Shift+Space`. That means: hold Ctrl (on Windows) or Cmd (on a Mac), hold Shift, and press the space bar. Other keys are written the same way, for example `CmdOrCtrl+Alt+K`. If the shortcut is invalid or already used by another program, you will see an error and the old shortcut keeps working.
- **Prefill an email from the clipboard when opened**: on by default. When on, an email address on the clipboard is placed in the search box each time you open the window.
- **Start automatically at login**: off by default. Turn it on if you want the app to start when you sign in.
- **Language**: **System** (follow the computer), **ไทย** or **English**.
- **Data folder** and **Change data folder…**: shows where your data is. The button lets you pick another folder; the app copies your data into it and keeps the old folder (it does not delete anything). The new folder must not already contain Contact Tray data; otherwise you will see **The target folder already contains data. Choose an empty folder.** When done you will see **Data copied to the new folder (the old folder was not deleted).**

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

### "The data folder could not be found"

The app shows **The data folder could not be found (it may have been moved or deleted). Please choose a folder again.** This happens, for example, if the folder is on a USB drive that is unplugged, in a OneDrive folder that is not available, or was renamed or deleted. Reconnect the drive or wait for the sync, then choose the folder again on that screen (use **Use an existing folder I copied** if your data is still there).

### Other messages

- **The data file comes from a newer version of this app. Please update.** Download the latest version from Releases.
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

## 9. Known limitations

- The author tests the app on Windows. The macOS version has not been tested by the author yet, so some things may not work as described.
- The installers are not code-signed, so Windows and macOS show a security warning (section 1).
- There are no automatic updates. To update, download the new installer from Releases and install it over the old one; your data folder is not affected.
- The tray menu (Open, Settings, Quit) is always in English.
