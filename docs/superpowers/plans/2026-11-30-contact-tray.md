# Contact Tray Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** แอป tray / menu bar (Windows + Mac) สำหรับค้นหา/เพิ่มรายชื่อลูกค้า เปิดด้วย hotkey โดยข้อมูลอยู่ในโฟลเดอร์ที่ผู้ใช้เลือกเองและ copy ย้ายเครื่องได้

**Architecture:** workspace ของ Rust 2 crate: `core` (ตรรกะล้วน ไม่พึ่ง Tauri: model, storage, search, config, library; ทดสอบได้บน Linux) และ `src-tauri` (เปลือก Tauri v2: command, tray, hotkey, หน้าต่าง) ส่วนหน้าจอเป็น TypeScript + Vite ไม่ใช้ framework เรียกหลังบ้านผ่าน `invoke`

**Tech Stack:** Rust (serde, serde_json, uuid, chrono, unicode-normalization, tempfile), Tauri v2 + plugins (global-shortcut, clipboard-manager, dialog, autostart), TypeScript, Vite, Vitest, GitHub Actions (`tauri-apps/tauri-action`)

**Spec:** `docs/superpowers/specs/2026-11-30-contact-tray-design.md`

## Global Constraints

- Tauri v2 (Rust หลังบ้าน + UI เว็บบางๆ); ไม่มี network call, ไม่มี telemetry; ข้อมูลไม่ออกนอกเครื่อง
- แพลตฟอร์ม: Windows (เครื่องหลัก ทดสอบมือ) และ macOS (ตรวจผ่าน CI build เท่านั้น)
- ข้อมูล: ไฟล์เดียว `contacts.json` (JSON, UTF-8) + ไฟล์สำรอง 1 ชุด `contacts.json.bak` ในโฟลเดอร์ข้อมูลที่ผู้ใช้เลือก; มี `schema_version`; ห้ามเก็บ path เฉพาะเครื่อง; ห้ามอยู่ในโฟลเดอร์ติดตั้งโปรแกรม
- เขียนไฟล์แบบ atomic (ไฟล์ชั่วคราวแล้วเปลี่ยนชื่อทับ)
- path โฟลเดอร์ข้อมูลและการตั้งค่า เก็บในไฟล์ config ต่อเครื่อง นอกโฟลเดอร์ข้อมูล
- hotkey เริ่มต้น `CmdOrCtrl+Shift+Space` ปรับได้ ลงทะเบียนไม่สำเร็จต้องแสดงให้ผู้ใช้เห็น ไม่เงียบ
- ค้นหา: ไม่สนตัวพิมพ์ ค้นแบบมีคำนี้อยู่ตรงไหนก็เจอทุกช่อง; ลำดับ อีเมลตรงเป๊ะ > ชื่อเล่น > ชื่อ > บริษัท > โน้ต
- อีเมลซ้ำ (ไม่สนตัวพิมพ์) ให้เปิดการ์ดคนเดิมแทนการสร้างซ้ำ
- UI ไทย + อังกฤษตามภาษาระบบ; Mac ซ่อนไอคอน Dock; หน้าต่างไร้กรอบ ปิดด้วย Esc หรือเมื่อ blur
- Release: tag `v*` → GitHub Actions `tauri-action` → Windows NSIS `.exe`, macOS `.dmg` (aarch64 และ x86_64)
- License MIT (มีใน repo แล้ว); repo เป็น public: ห้ามมีรายชื่อจริง ตัวอย่างและ test ใช้ข้อมูลสมมติ (`*.example` domain) เท่านั้น
- เอกสาร: `README.md` (EN), `docs/user-guide.md` (EN), `docs/user-guide.th.md` (TH)
- ความปลอดภัยของ release (ผู้ใช้เก็บข้อมูลติดต่อ): ห้ามปล่อย release แรกจนกว่า Task 11 เสร็จและเจ้าของยืนยัน; capabilities ของ Tauri ให้น้อยที่สุด (ไม่มี plugin เครือข่าย/shell/fs กว้าง); ไม่มีระบบอัปเดตอัตโนมัติ

## Review Focus

1. อีเมลที่วางมาเป็น `Name <addr>`, `mailto:addr`, มีช่องว่าง/ตัวพิมพ์ใหญ่ → ต้องได้ที่อยู่ตัวเล็กที่ค้นเจอ (Task 1, Task 8)
2. ไฟล์ข้อมูลว่าง (0 ไบต์) หรือ JSON เสีย → ห้ามเขียนทับเงียบๆ ต้องกู้จากไฟล์สำรองและแจ้งผู้ใช้ (Task 2)
3. ชื่อไทยที่พิมพ์สระอำต่างรูป (`ำ` U+0E33 เทียบ `ํ`+`า`) → ต้องค้นเจอเหมือนกัน (Task 3)
4. โฟลเดอร์ข้อมูลหายไประหว่างใช้งาน (OneDrive ออฟไลน์/ถอด USB) → ไม่ crash แจ้งผู้ใช้ให้เลือกโฟลเดอร์ใหม่ (Task 5, Task 8)
5. ช่องค้นหาว่าง และรายชื่อจำนวนมาก (5,000) → ว่างแสดงรายการล่าสุดก่อน, ค้นต้องไม่ช้าจนรู้สึกหน่วง (Task 3)

---

### Task 1: Workspace + core model

**Files:**
- Create: `Cargo.toml` (workspace, members `["core"]` ก่อน; Task 6 เพิ่ม `src-tauri`), `core/Cargo.toml` (crate `contact-tray-core`), `core/src/lib.rs`, `core/src/model.rs`, `.gitignore` (`target/`, `node_modules/`, `dist/`, `contacts.json*`, `.DS_Store`)
- Test: `core/src/model.rs` (`#[cfg(test)]`)

**Interfaces:**
- Produces (`contact_tray_core::model`):
  - `pub const SCHEMA_VERSION: u32 = 1;`
  - `struct Contact { id: String, name: String, nickname: String, emails: Vec<String>, company: String, title: String, notes: String, created_at: String, updated_at: String }` (serde, `Clone, Debug, PartialEq, Default`; เวลาเป็น RFC3339 UTC)
  - `struct ContactInput { name, nickname, emails: Vec<String>, company, title, notes }` (serde, `Default`)
  - `struct Book { schema_version: u32, contacts: Vec<Contact> }` (`Default` ใช้ `SCHEMA_VERSION`)
  - `enum AddOutcome { Added(Contact), Existing(Contact) }`
  - `enum BookError { Empty, NotFound(String), EmailTakenBy(String) }` (impl `Display`, `Error`)
  - `fn normalize_email(raw: &str) -> Option<String>`
  - `impl Book { fn add(&mut self, input: ContactInput) -> Result<AddOutcome, BookError>; fn update(&mut self, id: &str, input: ContactInput) -> Result<Contact, BookError>; fn delete(&mut self, id: &str) -> Result<(), BookError>; fn find_by_email(&self, email: &str) -> Option<&Contact> }`

- [ ] **Step 1: เขียน test ที่ล้มเหลว** (ชื่อ test และ assertion):
  - `normalize_email_cases`: `"  Foo@BLA.example "`→`Some("foo@bla.example")`; `"mailto:foo@bla.example"`→`Some("foo@bla.example")`; `"Somchai Jaidee <Somchai@ACME.example>"`→`Some("somchai@acme.example")`; `"not an email"`→`None`; `""`→`None`
  - `add_normalizes_and_stores_emails`: เพิ่มด้วยอีเมล `" A@X.example "` ได้ `Added` ที่ `emails == ["a@x.example"]`, `id` ไม่ว่าง, `created_at == updated_at`
  - `add_duplicate_email_returns_existing`: เพิ่มสองครั้งด้วยอีเมลเดียวกันต่างตัวพิมพ์ → ครั้งที่สองเป็น `Existing` id เดิม และ `contacts.len() == 1`
  - `add_rejects_empty_input`: input ว่างทั้งหมด (ไม่มีชื่อ/ชื่อเล่น/อีเมล) → `Err(BookError::Empty)`
  - `update_changes_fields_and_timestamp`; `update_rejects_email_of_other_contact` → `Err(EmailTakenBy(id_อื่น))`; `delete_unknown_id` → `Err(NotFound)`
- [ ] **Step 2: รัน** `cargo test -p contact-tray-core` — คาดว่า FAIL (ยังไม่มีโค้ด)
- [ ] **Step 3: implement** ตามลายเซ็นข้างบนใน `core/src/model.rs`; `normalize_email` ดึงส่วนใน `<...>` ถ้ามี, ตัด `mailto:`, trim, ทำเป็นตัวพิมพ์เล็ก, ตรวจรูปแบบ `local@domain` แบบหลวมๆ (ไม่มีช่องว่าง, มี `@` เดียว, domain มีจุด); `id` ใช้ `uuid` v4, เวลาใช้ `chrono::Utc::now().to_rfc3339()`
- [ ] **Step 4: รัน** `cargo test -p contact-tray-core` — คาดว่า PASS
- [ ] **Step 5: Commit** `feat(core): contact model, email normalization, add/update/delete`

### Task 2: Storage (อ่าน/เขียนอย่างปลอดภัย)

**Files:**
- Create: `core/src/storage.rs`; Modify: `core/src/lib.rs` (`pub mod storage;`)
- Test: `core/src/storage.rs` (`#[cfg(test)]`, ใช้ `tempfile::tempdir`)

**Interfaces:**
- Consumes: `model::{Book, SCHEMA_VERSION}`
- Produces (`contact_tray_core::storage`):
  - `pub const DATA_FILE: &str = "contacts.json"; pub const BACKUP_FILE: &str = "contacts.json.bak";`
  - `enum LoadOutcome { Fresh(Book), Loaded(Book), RecoveredFromBackup(Book) }`
  - `enum StorageError { Io(std::io::Error), Corrupt, UnsupportedVersion(u32) }`
  - `fn load(dir: &Path) -> Result<LoadOutcome, StorageError>`
  - `fn save(dir: &Path, book: &Book) -> Result<(), StorageError>`
  - `fn modified_time(dir: &Path) -> Option<std::time::SystemTime>` (ของ `contacts.json`)

- [ ] **Step 1: เขียน test ที่ล้มเหลว:**
  - `roundtrip_keeps_thai_text`: บันทึกแล้วโหลดได้ชื่อ `"สมชาย ใจดี"` และ `notes` ที่มีบรรทัดใหม่ตรงเดิม; ไฟล์ขึ้นต้นด้วยฟิลด์ `schema_version`
  - `load_without_file_is_fresh`
  - `second_save_keeps_previous_version_as_backup`: บันทึก 2 ครั้ง ไฟล์ `.bak` มีเนื้อหาของครั้งแรก; ไม่มีไฟล์ชั่วคราวค้าง (`*.tmp`) ในโฟลเดอร์
  - `corrupt_main_recovers_from_backup`: `contacts.json` เสียแต่ `.bak` ดี → `RecoveredFromBackup` และ **ไฟล์ `contacts.json` ยังไม่ถูกแก้** จนกว่าจะ `save`
  - `empty_file_is_treated_as_corrupt`: ไฟล์ 0 ไบต์ + ไม่มี bak → `Err(Corrupt)`
  - `both_corrupt_leaves_files_untouched`: ทั้งสองไฟล์เสีย → `Err(Corrupt)` และเนื้อหาไบต์ต่อไบต์เหมือนเดิม
  - `newer_schema_is_rejected`: `schema_version: 99` → `Err(UnsupportedVersion(99))`
- [ ] **Step 2: รัน** `cargo test -p contact-tray-core storage` — คาดว่า FAIL
- [ ] **Step 3: implement** — `save`: เขียน `contacts.json.tmp` + `sync_all` → ถ้ามี `contacts.json` เดิมที่อ่านได้ให้ copy เป็น `.bak` → `rename` tmp ทับ main; `load`: ลองอ่าน main แล้วลอง bak; ไฟล์ว่างนับเป็นเสีย
- [ ] **Step 4: รัน** `cargo test -p contact-tray-core` — คาดว่า PASS
- [ ] **Step 5: Commit** `feat(core): atomic storage with backup recovery`

### Task 3: Search

**Files:**
- Create: `core/src/search.rs`; Modify: `core/src/lib.rs`
- Test: `core/src/search.rs` (`#[cfg(test)]`)

**Interfaces:**
- Consumes: `model::{Book, Contact}`
- Produces: `pub fn search<'a>(book: &'a Book, query: &str, limit: usize) -> Vec<&'a Contact>`

- [ ] **Step 1: เขียน test ที่ล้มเหลว** (ใช้ข้อมูลสมมติ `สมชาย ใจดี`/"ชาย"/`ACME`/`somchai@acme.example`):
  - `ranks_exact_email_then_nickname_then_name_then_company_then_notes`: สร้างผู้ติดต่อ 5 คนที่แต่ละคนตรงกับคำค้นเดียวกันคนละช่อง ผลลัพธ์เรียงตามลำดับนี้
  - `is_case_insensitive` (`ACME` ค้นด้วย `acme`), `matches_partial_email` (`somchai@ac`)
  - `multiple_terms_must_all_match`: `"ชาย acme"` เจอ ส่วน `"ชาย globex"` ไม่เจอ
  - `thai_sara_am_variants_match`: เก็บ `"น้ำ"` (`น`+`U+0E49`+`U+0E33`) ค้นด้วย `น`+`U+0E49`+`U+0E4D`+`U+0E32` ต้องเจอ และกลับกัน (ใช้ NFKC + lowercase ทั้งสองฝั่ง)
  - `empty_query_returns_most_recently_updated_first` และเคารพ `limit`
  - `search_5000_contacts_is_fast`: สร้าง 5,000 รายการ ค้นแล้วใช้เวลาน้อยกว่า 250 ms (โหมด debug)
- [ ] **Step 2: รัน** `cargo test -p contact-tray-core search` — คาดว่า FAIL
- [ ] **Step 3: implement `search`** — ทุกเทอม (แยกด้วยช่องว่าง) ต้องตรงกับฟิลด์ใดฟิลด์หนึ่ง; อันดับ = tier ดีที่สุดของเทอมแรกที่ตรง ตามลำดับ: อีเมลตรงเป๊ะ(0) > ชื่อเล่น(1) > ชื่อ(2) > อีเมลบางส่วน(3) > บริษัท/ตำแหน่ง(4) > โน้ต(5); เสมอกันให้ `updated_at` ใหม่กว่าก่อน
- [ ] **Step 4: รัน** `cargo test -p contact-tray-core` — คาดว่า PASS
- [ ] **Step 5: Commit** `feat(core): ranked search with Thai-safe normalization`

### Task 4: Config และการตรวจโฟลเดอร์ข้อมูล

**Files:**
- Create: `core/src/config.rs`; Modify: `core/Cargo.toml` (ถ้าต้อง), `core/src/lib.rs`
- Test: `core/src/config.rs` (`#[cfg(test)]`)

**Interfaces:**
- Consumes: `storage::{load, DATA_FILE, BACKUP_FILE, StorageError}`
- Produces (`contact_tray_core::config`):
  - `struct AppConfig { data_dir: Option<PathBuf>, hotkey: String, clipboard_prefill: bool, autostart: bool, language: Option<String> }` (serde, ค่าเริ่มต้น: `None`, `"CmdOrCtrl+Shift+Space"`, `true`, `false`, `None`)
  - `fn load_config(config_dir: &Path) -> AppConfig` (ไฟล์ `config.json`; ไม่มี/เสีย → ค่าเริ่มต้น)
  - `fn save_config(config_dir: &Path, cfg: &AppConfig) -> std::io::Result<()>`
  - `enum DirChoice { CreateNew, UseExisting }`
  - `enum DirCheck { Ready, Missing, NotADirectory, NotWritable, NoDataFile, Corrupt, ExistingFound }`
  - `fn check_data_dir(dir: &Path, choice: DirChoice) -> DirCheck` (`CreateNew` กับโฟลเดอร์ที่ยังไม่มีให้สร้างแล้วคืน `Ready`)
  - `enum CopyError { TargetHasData, Io(std::io::Error) }`; `fn copy_data(from: &Path, to: &Path) -> Result<(), CopyError>` (คัดลอก `contacts.json` และ `.bak` ถ้ามี ไม่ลบต้นทาง ไม่เขียนทับถ้าปลายทางมี `contacts.json`)

- [ ] **Step 1: เขียน test ที่ล้มเหลว:** `config_defaults_match_spec` (hotkey ตรงค่าข้างบน), `missing_or_invalid_config_yields_defaults`, `config_roundtrip`; `check_data_dir`: `CreateNew` โฟลเดอร์ว่าง→`Ready`, `CreateNew` ที่มี `contacts.json` แล้ว→`ExistingFound`, `UseExisting` ไม่มีไฟล์→`NoDataFile`, `UseExisting` ไฟล์เสีย→`Corrupt`, path ที่เป็นไฟล์→`NotADirectory`, path ไม่มีอยู่จริงกับ `UseExisting`→`Missing`, โฟลเดอร์อ่านอย่างเดียว→`NotWritable` (`#[cfg(unix)]`); `copy_data_keeps_source_and_refuses_overwrite`
- [ ] **Step 2: รัน** `cargo test -p contact-tray-core config` — คาดว่า FAIL
- [ ] **Step 3: implement** ตามลายเซ็น (เช็กเขียนได้ด้วยการสร้าง/ลบไฟล์ทดลองเล็กๆ ในโฟลเดอร์)
- [ ] **Step 4: รัน** `cargo test -p contact-tray-core` — คาดว่า PASS
- [ ] **Step 5: Commit** `feat(core): app config and data-folder validation`

### Task 5: Library (สถานะของสมุดรายชื่อ + โหลดซ้ำเมื่อไฟล์เปลี่ยน)

**Files:**
- Create: `core/src/library.rs`; Modify: `core/src/lib.rs`
- Test: `core/src/library.rs` (`#[cfg(test)]`)

**Interfaces:**
- Consumes: `model::*`, `storage::*`, `search::search`
- Produces (`contact_tray_core::library`):
  - `enum Notice { RecoveredFromBackup }`
  - `enum LibraryError { DataDirMissing, Corrupt, Book(BookError), Storage(StorageError) }`
  - `struct Library` พร้อม `fn open(dir: PathBuf) -> Result<(Library, Option<Notice>), LibraryError>`
  - `fn refresh_if_changed(&mut self) -> Result<(), LibraryError>` (เทียบ `modified_time`; โฟลเดอร์หาย→`DataDirMissing`)
  - `fn search(&self, query: &str, limit: usize) -> Vec<Contact>`
  - `fn add(&mut self, input: ContactInput) -> Result<AddOutcome, LibraryError>`; `fn update(&mut self, id: &str, input: ContactInput) -> Result<Contact, LibraryError>`; `fn delete(&mut self, id: &str) -> Result<(), LibraryError>` (ทุกตัวบันทึกลงดิสก์ทันที)

- [ ] **Step 1: เขียน test ที่ล้มเหลว:** `add_persists_and_reopens`, `external_change_is_picked_up` (เขียนไฟล์จากภายนอกด้วย `storage::save` แล้ว `refresh_if_changed` เห็นรายชื่อใหม่), `missing_dir_reports_data_dir_missing` (ลบโฟลเดอร์ทิ้งหลังเปิด → `refresh_if_changed` ได้ `Err(DataDirMissing)` ไม่ panic), `open_with_corrupt_main_returns_recovered_notice`, `open_with_unrecoverable_files_errors_and_leaves_them` (ได้ `Err(Corrupt)` ไฟล์ไม่ถูกแก้)
- [ ] **Step 2: รัน** `cargo test -p contact-tray-core library` — คาดว่า FAIL
- [ ] **Step 3: implement** `Library` เก็บ `dir`, `Book`, `last_mtime`; หลังบันทึกทุกครั้งอัปเดต `last_mtime`
- [ ] **Step 4: รัน** `cargo test -p contact-tray-core` และ `cargo clippy -p contact-tray-core -- -D warnings` — คาดว่า PASS ทั้งคู่
- [ ] **Step 5: Commit** `feat(core): library with external-change reload`

### Task 6: เปลือก Tauri + commands + หน้าจอเปล่า

**Files:**
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `src/index.html` (หน้าเปล่าที่ `main.ts` เติมภายหลัง), `src/main.ts` (placeholder), `src-tauri/Cargo.toml` (crate `contact-tray-app`, พึ่ง `contact-tray-core`), `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/src/{main.rs,lib.rs,state.rs,commands.rs}`, ไอคอนจาก `npm run tauri icon <png>`; Modify: root `Cargo.toml` (เพิ่ม `src-tauri`)
- `tauri.conf.json`: หน้าต่าง `main` ขนาด 560×420, `decorations:false`, `visible:false`, `alwaysOnTop:true`, `skipTaskbar:true`, `resizable:false`; bundle targets: `nsis` และ `dmg`; ชื่อผลิตภัณฑ์ "Contact Tray"
- Plugins ที่ต้องเปิดสิทธิ์ใน capabilities: global-shortcut, clipboard-manager (read), dialog, autostart

**Interfaces:**
- Consumes: `core::{config::*, library::*, model::*}`
- Produces (Tauri commands, ชื่อตรงกับ `invoke`; ทุกตัวคืน `Result<T, String>` ที่ `String` เป็นข้อความรหัสสั้นๆ เช่น `"data_dir_missing"`, `"corrupt"`):
  - `get_app_state() -> AppState { needs_setup: bool, settings: AppConfig, notice: Option<String> }` (`needs_setup` เป็นจริงถ้า `data_dir` ว่าง หรือโฟลเดอร์ไม่พร้อม; `notice` เช่น `"recovered_from_backup"`)
  - `setup_data_dir(path: String, choice: DirChoice, use_existing_file: bool) -> DirCheck` (สำเร็จเมื่อ `Ready`; ถ้าเจอ `ExistingFound` และ `use_existing_file == true` ให้ใช้ไฟล์เดิม)
  - `search_contacts(query: String) -> Vec<Contact>` (เรียก `refresh_if_changed` ก่อน, limit 50)
  - `add_contact(input: ContactInput) -> AddOutcome`; `update_contact(id: String, input: ContactInput) -> Contact`; `delete_contact(id: String) -> ()`
  - `save_settings(settings: AppConfig) -> ()` (ลงทะเบียน hotkey ใหม่ Task 7; ล้มเหลวให้คืน error `"hotkey_unavailable"`); `change_data_dir(path: String) -> ()` (ใช้ `copy_data` แล้วสลับ ไม่ลบที่เก่า)
  - `hide_window() -> ()`; `set_dialog_open(open: bool) -> ()`
- state: `struct AppState { config_dir: PathBuf, config: Mutex<AppConfig>, library: Mutex<Option<Library>>, dialog_open: AtomicBool }` ใน `state.rs`; `config_dir` ใช้ `app.path().app_config_dir()`

- [ ] **Step 1: สร้างโครงโปรเจกต์** `npm init`, ติดตั้ง `@tauri-apps/cli@^2`, `@tauri-apps/api@^2`, plugin ฝั่ง JS, `vite`, `typescript`, `vitest`; เพิ่มสคริปต์ `dev`, `build`, `test`, `tauri`
- [ ] **Step 2: เขียน commands** เป็นตัวห่างบางๆ เรียก `core` (ไม่มีตรรกะซ้ำ) ลงทะเบียนใน `lib.rs` ด้วย `tauri::Builder` + plugins
- [ ] **Step 3: ตรวจว่าคอมไพล์ผ่าน:** `cargo check --workspace` — คาดว่าสำเร็จ; ถ้าเครื่องนี้ขาดไลบรารีระบบของ Tauri บน Linux (เช่น `webkit2gtk-4.1`) ให้ลองติดตั้งด้วย `apt-get`; ถ้าติดตั้งไม่ได้ ให้ระบุผลนี้ตรงๆ ในรายงานและพึ่ง CI (Task 9) ตรวจแทน ห้ามอ้างว่าผ่านโดยไม่ได้รัน
- [ ] **Step 4: รัน** `cargo test --workspace` และ `npm run build` (ตรวจ `tsc` + vite) — คาดว่า PASS
- [ ] **Step 5: Commit** `feat(app): Tauri shell and backend commands`

### Task 7: tray, hotkey, หน้าต่าง, clipboard

**Files:**
- Create: `src-tauri/src/{tray.rs,hotkey.rs,window.rs}`; Modify: `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`
- Create: `docs/manual-test.md` (รายการทดสอบมือบน Windows ด้านล่าง)

**Interfaces:**
- Consumes: commands ของ Task 6, `AppState`
- Produces:
  - `window::toggle_main(app: &AppHandle)`, `window::show_main(app: &AppHandle)` (จัดกลางจอของ monitor ปัจจุบัน, โฟกัส, ส่ง event `window-shown`), `window::hide_main(app: &AppHandle)`
  - `hotkey::register(app: &AppHandle, accelerator: &str) -> Result<(), String>` (ยกเลิกตัวเดิมก่อน; ถ้าลงทะเบียนล้มเหลว ส่ง event `hotkey-error` พร้อมข้อความ และคืน `Err`)
  - `tray::build(app: &AppHandle) -> tauri::Result<()>`: คลิกซ้ายสลับหน้าต่าง; เมนูขวา `Open`, `Settings` (ส่ง event `open-settings`), `Quit`

- [ ] **Step 1: tray + window:** ไอคอนถาวร; หน้าต่างซ่อนเมื่อ `WindowEvent::Focused(false)` **ยกเว้นขณะ `dialog_open` เป็นจริง** (ตัวเลือกโฟลเดอร์ทำให้ blur); macOS ตั้ง `ActivationPolicy::Accessory` ภายใต้ `#[cfg(target_os = "macos")]`; ตอนเปิดแอปถ้า `needs_setup` ให้แสดงหน้าต่างทันที ไม่งั้นซ่อนไว้
- [ ] **Step 2: hotkey:** ลงทะเบียนจาก `AppConfig.hotkey` ตอนเริ่มและเมื่อ `save_settings`; รูปแบบ accelerator ที่ผู้ใช้กรอกไม่ถูกต้องก็ต้องคืน error เดียวกัน
- [ ] **Step 3: autostart:** `save_settings` เปิด/ปิด plugin autostart ตามค่า `autostart`
- [ ] **Step 4: ตรวจว่าคอมไพล์:** `cargo check --workspace` (ข้อจำกัดเดียวกับ Task 6)
- [ ] **Step 5: เขียน `docs/manual-test.md`** รายการที่ต้องกดทดสอบจริงบน Windows: (1) ไอคอน tray ปรากฏ คลิกแล้วเปิด/ปิด (2) hotkey เปิดหน้าต่างและโฟกัสช่องค้นหา (3) ตั้ง hotkey ซ้ำกับแอปอื่นแล้วเห็นข้อความเตือน (4) Esc และคลิกที่อื่นปิดหน้าต่าง (5) เลือกโฟลเดอร์ในหน้า First-run แล้วหน้าต่างไม่หายไปเอง (6) พิมพ์ชื่อไทยแสดงสระวรรณยุกต์ถูกต้อง (7) ปิด/เปิดแอปใหม่ข้อมูลยังอยู่ (8) copy โฟลเดอร์ไปเครื่อง/ที่อื่นแล้วเลือก "ใช้โฟลเดอร์เดิม" ได้ (9) ลบโฟลเดอร์ข้อมูลตอนแอปเปิดอยู่แล้วเห็นหน้าเลือกโฟลเดอร์ ไม่ crash (10) autostart เปิด/ปิดได้
- [ ] **Step 6: Commit** `feat(app): tray, global hotkey, window behavior`

### Task 8: หน้าจอ (TypeScript)

**Files:**
- Create: `src/api.ts`, `src/i18n.ts`, `src/nav.ts`, `src/email.ts`, `src/views/{search.ts,card.ts,form.ts,setup.ts,settings.ts}`, `src/style.css`; Modify: `src/main.ts`, `src/index.html`
- Test: `src/nav.test.ts`, `src/email.test.ts`, `src/i18n.test.ts` (Vitest)

**Interfaces:**
- Consumes: commands และ events (`window-shown`, `hotkey-error`, `open-settings`) ของ Task 6–7
- Produces:
  - `api.ts`: ฟังก์ชันห่อ `invoke` แบบมีชนิดตรงกับ Task 6 ทุกตัว (`getAppState`, `searchContacts`, `addContact`, …) และชนิด `Contact`, `ContactInput`, `AppConfig`, `DirCheck`
  - `nav.ts`: `moveIndex(current: number, length: number, key: "ArrowUp" | "ArrowDown"): number` (วนรอบ; `length === 0` คืน `0`)
  - `email.ts`: `extractEmail(text: string): string | null` (กติกาเดียวกับ `normalize_email` ใน Task 1)
  - `i18n.ts`: `pickLanguage(systemLocale: string, override?: string | null): "th" | "en"` และ `t(key: string, lang: "th" | "en"): string` (key ที่ไม่มีให้คืน key เอง)

- [ ] **Step 1: เขียน test ที่ล้มเหลว:** `nav.test.ts` (วนจากท้ายไปต้น/ต้นไปท้าย, `length` 0); `email.test.ts` (ชุดเดียวกับ `normalize_email_cases` ใน Task 1 รวม `Name <addr>`, `mailto:`, ช่องว่าง, ตัวพิมพ์ใหญ่); `i18n.test.ts` (`th-TH`→`th`, `en-US`→`en`, `fr-FR`→`en`, override ชนะระบบ, key ขาดคืน key, ทุก key ในพจนานุกรมมีทั้ง `th` และ `en`)
- [ ] **Step 2: รัน** `npm test` — คาดว่า FAIL
- [ ] **Step 3: implement** `nav.ts`, `email.ts`, `i18n.ts` — คาดว่า `npm test` PASS
- [ ] **Step 4: implement views** — `search`: ช่องค้นหาโฟกัสทันที พิมพ์แล้วค้น (debounce สั้นๆ), ลูกศรเลื่อน, Enter เปิดการ์ด, Esc → `hide_window`, ปุ่ม "เพิ่มคนใหม่"; ตอนได้ event `window-shown` ถ้า `clipboard_prefill` เปิดและ clipboard ผ่าน `extractEmail` ให้เติมในช่องแล้วค้น; `card`: แสดงข้อมูล แก้ไข ลบ (ยืนยันก่อนลบ); `form`: ฟิลด์ตามสเปก, อีเมลเพิ่มได้หลายอัน, ได้ `Existing` ให้เปิดการ์ดคนเดิมพร้อมข้อความแจ้ง; `setup`: ตัวเลือก "สร้างใหม่ในโฟลเดอร์ที่เลือก" / "ใช้โฟลเดอร์เดิมที่ copy มา" พร้อมจัดการทุกค่าของ `DirCheck` เป็นข้อความที่เข้าใจได้ (ใช้ `set_dialog_open` ครอบตอนเปิดตัวเลือกโฟลเดอร์); `settings`: hotkey, clipboard prefill, autostart, ภาษา, เปลี่ยนโฟลเดอร์ข้อมูล; เมื่อ command ใดตอบ `data_dir_missing` ให้กลับไปหน้า `setup` พร้อมข้อความ; แสดงข้อความจาก `hotkey-error` และ `notice` (`recovered_from_backup`)
- [ ] **Step 5: รัน** `npm test && npm run build` — คาดว่า PASS (`tsc` ไม่มี error)
- [ ] **Step 6: Commit** `feat(ui): search, card, form, first-run setup, settings`

### Task 9: CI และ Release workflow

**Files:**
- Create: `.github/workflows/ci.yml`, `.github/workflows/release.yml`

**Interfaces:**
- Consumes: สคริปต์ `npm test`, `npm run build`, `npm run tauri`
- Produces: GitHub Release แบบ draft ที่แนบ installer เมื่อ push tag `v*`

- [ ] **Step 1: `ci.yml`** (push/PR): job `core` (ubuntu): `cargo fmt --check`, `cargo clippy -p contact-tray-core -- -D warnings`, `cargo test -p contact-tray-core`; job `ui`: `npm ci`, `npm test`, `npm run build`; job `app` matrix `windows-latest`, `macos-latest`, `ubuntu-latest` (ubuntu ติดตั้งไลบรารีระบบของ Tauri ก่อน): `cargo check --workspace`
- [ ] **Step 2: `release.yml`** (tag `v*`): matrix `windows-latest` (NSIS), `macos-latest` target `aarch64-apple-darwin`, `macos-latest` target `x86_64-apple-darwin`; ใช้ `tauri-apps/tauri-action` (ตรวจ README ของ action เพื่อเลือกเวอร์ชัน pin ที่ปัจจุบันแนะนำ — เอกสาร Tauri v2 ใช้ `@v1`), `fail-fast: false`, `releaseDraft: true`, `tagName: ${{ github.ref_name }}`
- [ ] **Step 3: ตรวจไวยากรณ์:** ถ้ามี `actionlint` ให้รัน; ถ้าไม่มี ให้บอกตรงๆ ว่าตรวจกับ GitHub จริงไม่ได้จากเครื่องนี้ และจะรู้ผลเมื่อ push branch (CI) และ tag ทดสอบ
- [ ] **Step 4: Commit** `ci: build, test and release workflows`
- [ ] หมายเหตุ: **ห้าม push tag `v*` เอง** รอเจ้าของโปรเจกต์ทดสอบ `docs/manual-test.md` บน Windows ผ่าน และ **Task 11 (ความปลอดภัย) เสร็จ** แล้วสั่งให้ปล่อย

### Task 10: เอกสารสำหรับผู้ใช้

**Files:**
- Create: `README.md` (EN), `docs/user-guide.md` (EN), `docs/user-guide.th.md` (TH)

**Interfaces:**
- Consumes: พฤติกรรมจริงของแอป (ชื่อปุ่ม/ข้อความใน `src/i18n.ts`, hotkey เริ่มต้น, ชื่อไฟล์ `contacts.json`)

- [ ] **Step 1: เขียน `README.md`**: แอปคืออะไร (1 ย่อหน้า) + ภาพหน้าจอ (ใส่ไว้หลังมีแอปจริง; ตอนนี้เว้น placeholder ที่ระบุชัด) + ลิงก์ Releases + ลิงก์คู่มือทั้งสองภาษา + License MIT
- [ ] **Step 2: เขียนคู่มือ 2 ภาษา** เนื้อหาและลำดับหัวข้อ `##` ตรงกัน ตามสเปกหัวข้อ 9 ข้อ 1–8 (ติดตั้งพร้อมวิธีผ่านคำเตือน SmartScreen/Gatekeeper, First-run, ใช้งานประจำวัน, **ย้ายเครื่องใหม่**, สำรองข้อมูลและโฟลเดอร์ร่วม OneDrive/Dropbox, แก้ปัญหา, ความเป็นส่วนตัว, ข้อจำกัดที่ทราบรวมการที่ Mac ยังไม่ผ่านการทดสอบจริงโดยผู้เขียน) ใช้ข้อมูลตัวอย่างสมมติเท่านั้น
- [ ] **Step 4: ตรวจ:** `test "$(grep -c '^## ' docs/user-guide.md)" = "$(grep -c '^## ' docs/user-guide.th.md)"` — คาดว่า exit 0; และ `grep -rniE '@(gmail|hotmail|outlook)\.' README.md docs/` ไม่พบอีเมลจริงโผล่
- [ ] **Step 5: ตรวจกับแอป:** อ่านทุกชื่อปุ่ม/hotkey/ชื่อไฟล์ในคู่มือเทียบ `src/i18n.ts` และ `AppConfig` ให้ตรงกันทุกจุด
- [ ] **Step 6: Commit** `docs: README and bilingual user guide`

### Task 11: ป้องกัน repo และ release (ทำท้ายสุด ก่อนปล่อยครั้งแรก)

เป้าหมาย: คนนอกแก้โค้ดแล้วปล่อย release อันตรายออกไปไม่ได้ และผู้ใช้ตรวจได้ว่าไฟล์ที่โหลดมาเป็นของจริง แบ่งเป็นส่วนที่ผู้ช่วยทำในไฟล์ได้ กับส่วนที่ **ต้องให้เจ้าของตั้งค่าบน GitHub เอง** (ผู้ช่วยไม่มีสิทธิ์ admin และต้องไม่อ้างว่าตั้งแล้วถ้าไม่ได้ตั้ง)

**Files:**
- Create: `SECURITY.md`, `.github/CODEOWNERS`, `.github/dependabot.yml`, `docs/release-checklist.md`
- Modify: `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `docs/user-guide.md`, `docs/user-guide.th.md`

**Interfaces:**
- Consumes: workflow จาก Task 9, config จาก Task 6
- Produces: release ที่ต้องผ่านการอนุมัติของเจ้าของ และมีไฟล์ checksum

- [ ] **Step 1: ล็อกฝั่งแอป** — `tauri.conf.json` ตั้ง CSP เข้มงวด (`default-src 'self'`; ไม่อนุญาต remote script/connection ใดๆ); `capabilities/default.json` ให้เฉพาะสิทธิ์ที่ใช้จริง (หน้าต่างหลัก, global-shortcut, clipboard read, dialog เลือกโฟลเดอร์, autostart); ตรวจว่า `Cargo.toml`/`package.json` ไม่มี plugin เครือข่าย, shell, หรือ fs แบบกว้าง และไม่ใช้ updater; ตรวจคำสั่ง: `grep -rniE 'http-plugin|plugin-shell|plugin-fs|plugin-updater|plugin-http' src-tauri package.json` ต้องไม่พบ
- [ ] **Step 2: ล็อก supply chain ใน CI** — commit `Cargo.lock` และ `package-lock.json`; CI ใช้ `npm ci` และ `cargo build --locked`/`--locked` ในทุก job; เพิ่ม job `cargo audit` (หรือ `cargo deny`) และ `npm audit --audit-level=high`; ตรึง action ของบุคคลที่สามทุกตัวด้วย commit SHA เต็ม (ไม่ใช้ tag ลอย) พร้อมคอมเมนต์เวอร์ชัน; `.github/dependabot.yml` ตรวจ `cargo`, `npm`, `github-actions` รายสัปดาห์
- [ ] **Step 3: ล็อก workflow** — ทุก workflow ตั้ง `permissions: contents: read` เป็นค่าเริ่มต้น; เฉพาะ job build ของ `release.yml` ได้ `contents: write`; `release.yml` ทำงานเฉพาะ `push` tag `v*` **ห้ามใช้ `pull_request_target`** ใน workflow ใดๆ; job release ผูกกับ GitHub Environment ชื่อ `release` (เจ้าของตั้ง required reviewer เอง); release ออกเป็น draft เสมอ; ท้าย job สร้าง `SHA256SUMS.txt` ของ installer ทุกตัวแล้วแนบใน release
- [ ] **Step 4: ไฟล์กำกับดูแล** — `.github/CODEOWNERS` ให้เจ้าของเป็นผู้ตรวจบังคับของ `.github/`, `src-tauri/` (โดยเฉพาะ `tauri.conf.json`, `capabilities/`), `Cargo.toml`, `package.json`; `SECURITY.md` บอกวิธีแจ้งช่องโหว่แบบส่วนตัว (GitHub private vulnerability reporting) และบอกว่าไฟล์ที่เชื่อถือได้มาจากหน้า Releases ของ repo นี้เท่านั้น
- [ ] **Step 5: เขียน `docs/release-checklist.md`** รายการที่ **เจ้าของต้องตั้งบน GitHub เอง** พร้อมขั้นตอนกดทีละข้อ แล้วติ๊กยืนยันก่อนปล่อยแต่ละครั้ง:
  1. เปิด 2FA ที่บัญชี GitHub ของเจ้าของ (ความเสี่ยงอันดับต้นคือบัญชีเจ้าของถูกยึด)
  2. Branch protection/Ruleset บน `main`: ห้าม push ตรง ต้องผ่าน PR + ต้องมี review จากเจ้าของ + ต้องผ่าน CI + ห้าม force push/ลบ branch
  3. Tag ruleset สำหรับ `v*`: ให้เฉพาะเจ้าของสร้าง/แก้/ลบ tag ได้
  4. Settings → Actions: "Require approval for all outside collaborators" สำหรับ workflow จาก fork; ตั้ง default `GITHUB_TOKEN` เป็น read-only
  5. สร้าง Environment `release` พร้อม required reviewer = เจ้าของ
  6. เปิด Dependabot alerts และ private vulnerability reporting
  7. ก่อนกด Publish draft: เปิด release ดูไฟล์ครบ ตรวจ `SHA256SUMS.txt` ตรงกับไฟล์ที่ build; ตรวจ diff ตั้งแต่ tag ก่อนหน้าว่าไม่มีการเปลี่ยนที่ไม่รู้จัก
- [ ] **Step 6: เตือนผู้ใช้เรื่องข้อมูลในคู่มือ** (ทั้ง 2 ภาษา เพิ่มหัวข้อภายใต้ความเป็นส่วนตัว/ปลอดภัย โดยหัวข้อ `##` ในสองไฟล์ยังต้องมีจำนวนเท่ากัน): ไฟล์ `contacts.json` ไม่ได้เข้ารหัส ควรเปิด BitLocker (Windows) / FileVault (Mac); ดาวน์โหลดจากหน้า Releases ของ repo เท่านั้น และตรวจ SHA256 ได้ด้วยคำสั่งที่ระบุ; สำรองโฟลเดอร์ข้อมูลเป็นระยะ (ไฟล์ `.bak` กันได้เฉพาะไฟล์พังจากโปรแกรม ไม่กันการลบโดยตั้งใจ); ยังไม่มีการเซ็นรหัสแอป จึงเจอคำเตือนตอนเปิดครั้งแรก
- [ ] **Step 7: รัน** `npm test`, `cargo test --workspace --locked`, และตรวจ workflow ว่าไม่มี `pull_request_target`: `grep -rn 'pull_request_target' .github || echo ok` — คาดว่า `ok`
- [ ] **Step 8: Commit** `chore(security): lock down release pipeline and document owner-side settings`
- [ ] **ข้อจำกัดที่ต้องบอกเจ้าของตรงๆ:** ข้อ 1–6 ใน checklist เป็นการตั้งค่าบน GitHub ที่แก้จากโค้ดไม่ได้ และการเซ็นรหัสแอป (Windows/Apple certificate) ยังไม่อยู่ในแผนนี้ จึงเป็นงานรอบถัดไปเมื่อต้องการลดคำเตือนตอนติดตั้ง
