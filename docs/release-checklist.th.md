# เช็กลิสต์การออก release และความปลอดภัยของ repository (สำหรับเจ้าของเท่านั้น)

*ฉบับแปลภาษาไทยของ [release-checklist.md](release-checklist.md) — ถ้าสองฉบับไม่ตรงกัน ให้ถือฉบับภาษาอังกฤษเป็นหลัก*

หน้านี้สำหรับเจ้าของ repository (`sallmonz`) โค้ดใน repository นี้ทำทุกอย่างที่โค้ดทำได้แล้ว ได้แก่ สิทธิ์ของแอปที่น้อยที่สุด, รายการอนุญาต (allowlist) ของ dependency โดยตรงและ CSP ที่กำหนดตายตัว (ตรวจใน CI ดู Part D), การตรวจ dependency (audit) ใน CI, การปักหมุด (pin) actions, การ build release แบบอ่านอย่างเดียว, draft release ที่ต้องผ่าน environment `release`, และไฟล์ `SHA256SUMS.txt` ที่แนบกับทุก release

**การตั้งค่า GitHub ด้านล่างนี้ไม่มีข้อใดตั้งจากโค้ดได้** จนกว่าคุณจะตั้งเอง การตั้งค่าเหล่านั้นยังไม่มีผลใดๆ GitHub เปลี่ยนชื่อเมนูอยู่เป็นระยะ ถ้าชื่อด้านล่างไม่ตรงกับที่เห็นทุกตัวอักษร ให้มองหาชื่อที่ใกล้เคียงที่สุด และช่องค้นหาใน GitHub Docs มักหาเจอ

Part A คือการตั้งค่าครั้งเดียว Part B คือขั้นตอนประจำของทุก release Part C คือสิ่งที่ต้องทำเมื่อมีอะไรผิดพลาด Part D แสดงสิ่งที่ยังไม่ได้รับการป้องกัน

---

## Part A: การตั้งค่าครั้งเดียวบน GitHub

### A1. ปกป้องบัญชี GitHub ของคุณ (สำคัญที่สุด)

ความเสี่ยงที่ใหญ่ที่สุดคือมีคนยึดบัญชีของคุณได้ เพราะเขาจะปิดการป้องกันอื่นทั้งหมดในหน้านี้ได้

1. คลิกรูปโปรไฟล์ของคุณ (มุมขวาบน) → **Settings** → **Password and authentication**
2. ใต้ **Passkeys** คลิก **Add a passkey** (ใช้โทรศัพท์, Windows Hello หรือ Touch ID) กุญแจความปลอดภัยแบบฮาร์ดแวร์ก็ดีเท่ากัน (**Security keys** ใต้วิธียืนยันตัวตนสองขั้นตอน)
3. ใต้ **Two-factor authentication** คลิก **Enable two-factor authentication** ถ้ายังไม่ได้เปิด แนะนำให้ใช้แอป authenticator มากกว่า SMS
4. ดาวน์โหลด **recovery codes** แล้วเก็บไว้แบบออฟไลน์ (พิมพ์ออกมา หรือเก็บในโปรแกรมจัดการรหัสผ่าน) ห้ามเก็บใน repository นี้ และห้ามเก็บในอีเมลของคุณ
5. ขณะอยู่ใน Settings ให้ตรวจ **Sessions**, **SSH and GPG keys**, **Developer settings → Personal access tokens** และ **Applications** (OAuth apps / GitHub Apps ที่ได้รับอนุญาต) ลบทุกอย่างที่คุณไม่รู้จักหรือไม่ได้ใช้แล้ว

- [ ] เพิ่ม passkey หรือ security key แล้ว
- [ ] เปิด 2FA แล้ว และเก็บ recovery codes แบบออฟไลน์แล้ว
- [ ] ลบ token, key และแอปเก่าแล้ว

### A2. Ruleset สำหรับ branch `main`

เป้าหมาย: ไม่มีการ push ตรง ทุกการเปลี่ยนแปลงต้องผ่าน pull request ที่ CI เป็นสีเขียว ห้าม force-push และห้ามลบ `main`

1. เปิด repository → **Settings** → **Rules** → **Rulesets** (กฎป้องกัน branch/tag)
2. **New ruleset** → **New branch ruleset**
3. **Ruleset name**: `main` **Enforcement status**: **Active**
4. **Bypass list**: ดูหัวข้อ "ถ้าคุณทำงานคนเดียว" ด้านล่าง
5. **Target branches** → **Add target** → **Include default branch**
6. ติ๊กกฎเหล่านี้:
   - **Restrict deletions**
   - **Block force pushes**
   - **Require a pull request before merging**
     - **Required approvals**: ดูด้านล่าง
     - **Dismiss stale pull request approvals when new commits are pushed**: เปิด
     - **Require review from Code Owners**: เปิด (ใช้ `.github/CODEOWNERS`) ถ้าคุณใช้การอนุมัติ (approvals)
   - **Require status checks to pass** → **Add checks** แล้วเพิ่มทุก job ของ CI:
     `audit (deps and plugin policy)`, `core`, `ui`, `app (windows-latest)`, `app (macos-latest)`, `app (ubuntu-latest)`
     (check จะแสดงในช่องค้นหาก็ต่อเมื่อมันเคยรันอย่างน้อยหนึ่งครั้ง เช่น จาก pull request ทดสอบ)
7. คลิก **Create**

**ถ้าคุณทำงานคนเดียว (ตัวเลือกที่ตรงไปตรงมา)** GitHub ไม่ให้คุณอนุมัติ pull request ของตัวเอง ดังนั้นการตั้ง "อย่างน้อย 1 approving review" จะขวางงานของคุณเอง เลือกหนึ่งข้อ:

- **Option 1 (ง่ายที่สุด และแนะนำตอนที่คุณทำงานคนเดียว):** **Required approvals = 0** และปล่อย bypass list ให้ว่าง คุณยังต้องเปิด PR, CI ต้องผ่าน, และไม่มีใคร force-push หรือลบ `main` ได้ วิธีนี้กันการ push ตรงโดยไม่ตั้งใจและโค้ดที่ไม่ได้ตรวจ แต่ไม่ได้ให้คนที่สองช่วยดู
- **Option 2:** **Required approvals = 1** + **Require review from Code Owners** และเพิ่มบทบาท **Repository admin** ลงใน **Bypass list** ด้วยโหมด **For pull requests only** คนอื่นทุกคน (เช่น collaborator ที่คุณเพิ่มภายหลัง) จะต้องได้รับการอนุมัติจากคุณ ส่วนคุณ merge PR ของตัวเองโดยใช้ bypass การ bypass มีบันทึก (log) ไว้
- **Option 3 (แข็งแรงที่สุด):** เพิ่มบัญชีของคนที่ไว้ใจได้คนที่สองเป็น collaborator เพิ่มเขาใน `.github/CODEOWNERS` และกำหนดให้ต้องได้รับการอนุมัติ **1** คนจาก Code Owners โดย bypass list ว่าง ทุกการเปลี่ยนแปลง รวมถึงของคุณ จะมีคนอื่นตรวจ

- [ ] ruleset `main` เปิดใช้งานแล้ว (ตัวเลือกที่เลือก: ___ )
- [ ] เพิ่ม required status checks แล้ว และเห็นขึ้นใน PR ทดสอบ

### A3. Ruleset สำหรับ release tags `v*`

เป้าหมาย: มีแต่คุณที่สร้าง ย้าย หรือลบ version tag ได้ tag `v*` คือสิ่งที่เริ่ม release workflow

1. **Settings** → **Rules** → **Rulesets** → **New ruleset** → **New tag ruleset**
2. **Ruleset name**: `release tags` **Enforcement status**: **Active**
3. **Target tags** → **Add target** → **Include by pattern** → `v*`
4. ติ๊ก **Restrict creations**, **Restrict updates**, **Restrict deletions**, **Block force pushes**
5. **Bypass list** → **Add bypass** → **Repository admin** (คือคุณ) โหมด **Always allow** วิธีนี้ทำให้คุณเป็นคนเดียวที่สร้าง tag `v*` ได้
6. **Create**

ตรวจสอบ: release workflow ยังปฏิเสธ tag ที่ commit ไม่อยู่บน `main` ด้วย (job `preflight`) และขั้นตอน publish ใช้ `--verify-tag` ดังนั้น workflow ไม่เคยสร้าง tag เอง

- [ ] ruleset ของ tag เปิดใช้งานแล้ว และมีแค่ Repository admin ที่ bypass ได้

### A4. การตั้งค่า Actions

**Settings** → **Actions** → **General**:

1. **Actions permissions**: เลือก **Allow sallmonz, and select non-sallmonz, actions and reusable workflows** ติ๊ก **Allow actions created by GitHub** และในรายการอนุญาตให้ใส่:
   `dtolnay/rust-toolchain@*, swatinem/rust-cache@*`
   (นี่คือ action ที่ไม่ใช่ของ GitHub เพียงสองตัวที่ workflow ใช้ และทั้งสองถูกปักหมุดด้วย commit SHA เต็มในไฟล์ workflow) ถ้าหน้าของคุณมีตัวเลือก **Require actions to be pinned to a full-length commit SHA** ให้ติ๊กด้วย
2. **Fork pull request workflows from outside collaborators**: เลือก **Require approval for all outside collaborators** (UI ใหม่อาจเขียนว่า "Require approval for all external contributors") ก่อนคลิก **Approve and run** บน fork PR ให้อ่านการเปลี่ยนแปลงในไฟล์ `.github/`, `package.json`, `scripts/` และ `build.rs` ก่อน
3. **Workflow permissions**: เลือก **Read repository contents and packages permissions** (ค่าเริ่มต้นแบบอ่านอย่างเดียว) release workflow ขอสิทธิ์เขียนเฉพาะใน job `publish`
4. เอาติ๊กออกจาก **Allow GitHub Actions to create and approve pull requests**
5. กด **Save** ในแต่ละส่วน

- [ ] จำกัด actions ที่อนุญาตแล้ว
- [ ] ต้องมีการอนุมัติ fork PR สำหรับ outside collaborators แล้ว
- [ ] token เริ่มต้นเป็นแบบอ่านอย่างเดียว และ Actions สร้าง/อนุมัติ PR ไม่ได้

### A5. Environment `release`

**ทำข้อนี้ก่อน push tag `v*` ใดๆ** ถ้ายังไม่มี environment `release` GitHub จะสร้างมันให้อัตโนมัติ *โดยไม่มีการป้องกันใดๆ* ในครั้งแรกที่ workflow ใช้มัน และ job `publish` จะรันโดยไม่รอการอนุมัติจากคุณ

job `publish` (job เดียวที่มีสิทธิ์เขียน และเป็นตัวสร้าง draft release) จะรอการอนุมัติจากคุณ

1. **Settings** → **Environments** → **New environment** → ตั้งชื่อ `release` → **Configure environment**
2. ติ๊ก **Required reviewers** แล้วเพิ่มตัวคุณเอง (`sallmonz`)
   - ปล่อย **Prevent self-review** ไว้ที่ OFF ขณะที่คุณทำงานคนเดียว: คุณ push tag เอง และถ้าเปิดไว้ คุณจะอนุมัติการรันของตัวเองไม่ได้
3. **Deployment branches and tags** → **Selected branches and tags** → **Add deployment branch or tag rule** → **Ref type: Tag** → pattern `v*` → **Add rule**
4. อย่าเพิ่ม environment secrets ใดๆ workflow ไม่ต้องการ secret
5. **Save protection rules**

- [ ] environment `release` มีคุณเป็น required reviewer และอนุญาตเฉพาะ tag `v*`

### A6. ฟีเจอร์ความปลอดภัย

**Settings** → **Advanced Security** (ในหน้าเก่า: **Code security** หรือ **Code security and analysis**):

1. **Dependency graph**: Enable (มักเปิดอยู่แล้วสำหรับ repository สาธารณะ)
2. **Dependabot alerts**: Enable
3. **Dependabot security updates**: Enable (version updates ตั้งค่าโดย `.github/dependabot.yml` ให้ตรวจ PR เหล่านั้นเหมือนการเปลี่ยนแปลงอื่นๆ Dependabot merge อะไรเองไม่ได้)
4. **Secret Protection / Secret scanning**: Enable และเปิด **Push protection** ด้วย
5. **Private vulnerability reporting**: Enable `SECURITY.md` บอกให้ผู้คนใช้ฟีเจอร์นี้

และถ้ามีให้เลือก: **Settings** → **General** → **Releases** → **Enable release immutability** release ที่ publish แล้ว (ไฟล์แนบและ tag) จะแก้ไขภายหลังไม่ได้ ส่วน draft ยังแก้ไขได้ ดังนั้นการตรวจใน Part B ยังคงสำคัญ

- [ ] เปิด Dependabot alerts + security updates แล้ว
- [ ] เปิด Secret scanning + push protection แล้ว
- [ ] เปิด Private vulnerability reporting แล้ว
- [ ] เปิด Release immutability แล้ว (ถ้ามีให้เลือก)

### A7. Collaborators และ integrations

**Settings** → **Collaborators**: เก็บรายชื่อให้สั้นที่สุดเท่าที่ทำได้ **Settings** → **Deploy keys**, **Webhooks**, **GitHub Apps** (ใต้ **Integrations**): ลบทุกอย่างที่คุณไม่ได้เพิ่มเองโดยตั้งใจ

- [ ] ตรวจแล้ว

---

## Part B: ทุกครั้งที่ออก release

ทำขั้นตอนนี้ทุกเวอร์ชัน ก่อนที่คุณจะคลิก **Publish release**

1. **เตรียม** บน `main` ที่ CI เป็นสีเขียว: ตั้งเวอร์ชันเดียวกันใน `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` และ `package.json` (ผ่าน PR) release job จะปฏิเสธตัวติดตั้งที่ชื่อไฟล์ไม่มีเวอร์ชันของ tag
2. **สร้าง tag** ที่ commit ที่ merge แล้วบน `main` และ push เฉพาะ tag นั้น ก่อนอื่นให้แน่ใจว่า environment `release` มีอยู่และมีคุณเป็น required reviewer (A5): สร้างและป้องกันมันก่อน push tag `v*` ใดๆ มิฉะนั้น GitHub จะสร้างมันแบบไม่มีการป้องกันในการใช้ครั้งแรก และ job publish จะรันโดยไม่ต้องรออนุมัติ
   ```
   git switch main && git pull
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```
3. **ตรวจการรัน** **Actions** → **Release** → การรันใหม่:
   - [ ] Event เป็น `push`, branch/tag เป็น `vX.Y.Z` และผู้กระทำ (actor) คือคุณ ถ้าคุณไม่ได้ push tag นี้ ให้หยุดแล้วไปที่ Part C
   - [ ] `preflight` และ job `build` เพียงตัวเดียว (`build (windows-x64)`) เป็นสีเขียว (1.0.0 ไม่ build macOS)
4. **อนุมัติ** `publish` รอคุณอยู่: **Review deployments** → ติ๊ก `release` → **Approve and deploy** อนุมัติเฉพาะการรันที่คุณเริ่มเอง
   - [ ] job `publish` แสดง **Waiting for review** ก่อนรัน ถ้ามันไม่รอ ให้หยุด: environment ไม่ได้รับการป้องกัน ลบ draft ที่มันสร้าง แก้ A5 แล้วเริ่มใหม่ตั้งแต่ต้น
5. **ตรวจ draft** **Releases** → draft `Contact Tray vX.Y.Z`:
   - [ ] มี 2 ไฟล์พอดี: `Contact-Tray_X.Y.Z_x64-setup.exe` และ `SHA256SUMS.txt` ไม่มีอย่างอื่น (ไฟล์ "Source code" ที่ GitHub สร้างให้อัตโนมัติไม่ใช่ของเรา) และไม่มี draft ที่สองสำหรับ tag เดียวกัน
   - [ ] `SHA256SUMS.txt` บน draft ตรงกับ checksum (ค่าตรวจสอบไฟล์) ที่พิมพ์ใน log ของ job `publish` (ขั้นตอน "Check installers and write SHA256SUMS.txt")
   - [ ] ดาวน์โหลดทั้ง 2 ไฟล์แล้วตรวจ (ในโฟลเดอร์ที่ดาวน์โหลด):
     - Git Bash / Linux: `sha256sum -c SHA256SUMS.txt`
     - macOS (เฉพาะกรณีที่คุณเผยแพร่ไฟล์ macOS ในอนาคต): `shasum -a 256 -c SHA256SUMS.txt`
     - Windows PowerShell: `Get-FileHash .\<file> -Algorithm SHA256` กับแต่ละไฟล์ แล้วเปรียบเทียบด้วยสายตา
6. **อ่านสิ่งที่เปลี่ยนไปตั้งแต่ release ก่อนหน้า:**
   ```
   git fetch --tags
   git log --oneline vPREV..vX.Y.Z
   git diff --stat vPREV..vX.Y.Z
   ```
   - [ ] ทุก commit เป็น commit ที่คุณรู้จัก
   - [ ] ดูให้ละเอียดเป็นพิเศษกับการเปลี่ยนแปลงใดๆ ใต้ `.github/`, `src-tauri/` (โดยเฉพาะ `tauri.conf.json` และ `capabilities/`), `scripts/`, `Cargo.lock`, `package-lock.json`, `Cargo.toml`, `package.json`
7. **ทดสอบ** ตัวติดตั้ง Windows ตาม [manual-test.th.md](manual-test.th.md) บนเครื่อง Windows จริง
   - [ ] ผ่านการทดสอบด้วยมือ (manual test)
8. **Publish**: แก้ไข draft → **Publish release**

---

## Part C: ถ้ามีอะไรผิดพลาด

ถ้ามีการ publish release ที่คุณไม่ได้ตั้งใจ หรือ release ที่ publish แล้วอาจมีโค้ดประสงค์ร้าย:

1. **หยุดการแพร่กระจาย:** เปิด release → **Delete** (หรือถ้าเปิด immutable releases ไว้แล้วลบไม่ได้ ให้แก้ชื่อ/บันทึกให้เขียนว่า "DO NOT USE" ถ้าทำได้) ลบ tag: `git push origin :refs/tags/vX.Y.Z` (และใน **Tags** บน GitHub)
2. **รักษาความปลอดภัยของบัญชี:** เปลี่ยนรหัสผ่าน GitHub ของคุณ, ออกจากระบบ **Sessions** อื่นๆ, ตรวจ 2FA และ passkeys, ยกเลิก **Personal access tokens**, SSH keys, OAuth apps และ GitHub Apps ทั้งหมดที่คุณไม่รู้จัก ตรวจ **Settings** → **Collaborators**, **Deploy keys**, **Webhooks**, **Rules**, **Environments**, การตั้งค่า **Actions** ว่ามีการเปลี่ยนแปลงที่คุณไม่ได้ทำหรือไม่ (**Settings** → **Security log** ในบัญชีของคุณแสดงกิจกรรมล่าสุด)
3. **หาสาเหตุ:** ดูการรัน Actions ที่ build มัน (ใครเป็นคนเริ่ม, commit ไหน) และดู `git log` หา commit ที่คุณไม่รู้จัก ย้อนกลับ (revert) commit เหล่านั้นผ่าน PR ที่มีการตรวจ
4. **แจ้งผู้ใช้:** เผยแพร่ security advisory (**Security** → **Advisories** → **New draft security advisory**) และประกาศใน issue/README: เวอร์ชันไหน และต้องทำอะไร (ถอนการติดตั้ง, เก็บไว้หรือกู้คืน `contacts.json` จากข้อมูลสำรองที่ทำก่อนติดตั้งเวอร์ชันนั้น, ติดตั้งเวอร์ชันที่แก้แล้ว)
5. **ออกเวอร์ชันที่แก้แล้ว** ด้วยหมายเลขเวอร์ชันใหม่ โดยทำตาม Part B ครบทุกขั้นตอน

---

## Part D: สิ่งที่ป้องกันได้ และสิ่งที่ป้องกันไม่ได้

| ป้องกันได้ | ป้องกัน "ไม่ได้" |
| --- | --- |
| pull request จากคนแปลกหน้าถูก merge โดยพลาดโดยไม่ผ่าน CI (เมื่อตั้ง A2) | คนที่ยึดบัญชี GitHub ของคุณได้ (เขาเปลี่ยนการตั้งค่าทั้งหมดกลับได้) การป้องกันคือ 2FA ด้วย passkey (A1) |
| workflow ของ fork PR ได้สิทธิ์เขียนหรือ secrets (fork PR ได้ token แบบอ่านอย่างเดียว; ไม่มี `pull_request_target`; ต้องมีการอนุมัติ, A4) | การอัปเดต dependency ที่เป็นอันตรายซึ่งคุณตรวจแล้วและ merge (Dependabot และ audit จับได้เฉพาะปัญหาที่ *เป็นที่รู้จักแล้ว*) |
| tag `v*` ที่คนอื่น push แล้วเริ่ม release (A3; และ `preflight` ปฏิเสธ commit ที่ไม่อยู่บน `main`) | GitHub Action ที่เลวอยู่แล้วที่ commit ที่คุณปักหมุดไว้ หรือที่คุณอัปเดตไปเป็น commit ที่เลว |
| release ที่เผยแพร่สู่สาธารณะโดยที่คุณไม่รู้ (เป็น draft เท่านั้น; `publish` ต้องได้รับการอนุมัติจากคุณ, A5; คุณเป็นคนคลิก Publish) | collaborator ที่มีสิทธิ์เขียนแก้ไฟล์ workflow บน branch (บรรเทาได้เพียงบางส่วนด้วย A2/A3; จำกัด collaborator ให้น้อยที่สุด) |
| ขั้นตอน build (สคริปต์ npm install, สคริปต์ cargo build) ที่ใช้ token แบบเขียนในทางที่ผิด: release build มีสิทธิ์อ่านอย่างเดียวและไม่มี cache | GitHub เอง หรือ toolchain ของ Rust/Node ถูกเจาะ |
| ไฟล์ดาวน์โหลดที่เสียหายหรือถูกสลับ (`SHA256SUMS.txt`) | คนที่แก้หน้า Releases ได้ แก้ทั้งไฟล์และ `SHA256SUMS.txt` |
| dependency ใหม่ (เช่น HTTP client อย่าง `reqwest` หรือ Tauri plugin ด้านเครือข่าย/shell/opener) แอบเข้ามาโดยไม่มีใครสังเกต: CI จะล้มเหลว เว้นแต่จะเพิ่ม dependency นั้นใน `scripts/allowed-dependencies.txt` ด้วย (เจ้าของต้องตรวจผ่าน CODEOWNERS) CI ยังล้มเหลวเมื่อ CSP เปลี่ยน, มีสิทธิ์ shell/http/fs/updater หรือสิทธิ์ URL ระยะไกล, และเมื่อมี Tauri config overlay | โค้ดประสงค์ร้ายที่ใช้เพียง dependency ที่อนุญาตไว้แล้ว หรือ standard library ของ Rust (เช่น ใช้ `std::net` ส่ง `contacts.json` ไปที่ใดที่หนึ่ง) หรือ *เวอร์ชัน* ใหม่ที่เป็นอันตรายของ crate ที่อนุญาตไว้ CI มองไม่เห็นเจตนา: ให้อ่านทุก diff ของ Rust/TypeScript |
| | ผู้ใช้ที่ดาวน์โหลดจากที่อื่นที่ไม่ใช่หน้า Releases ทางการ |

### Development builds ไม่ใช่ release

workflow `.github/workflows/dev-build.yml` ("Dev build" ในแท็บ Actions) สร้างตัวติดตั้ง Windows ที่ยังไม่ได้เซ็นรหัส (code signing) จากการ push เข้า `develop` (หรือการรันด้วยมือ) ให้ผู้ทดสอบใช้ มันใช้ token แบบอ่านอย่างเดียวและไม่มี secrets และ pull request ไม่ได้เริ่มมัน artifacts ของมันคือ development builds **ไม่ใช่ release ทางการ**: ยังไม่ได้เซ็นรหัส, หมดอายุใน 14 วัน, และไม่ได้เผยแพร่ที่ใดเลย มีเพียง https://github.com/sallmonz/contact-tray/releases เท่านั้นที่เป็นทางการ ห้ามชี้ผู้ใช้ไปที่ artifact ของ Dev build เด็ดขาด คำแนะนำสำหรับผู้ทดสอบ: [dev-setup.th.md](dev-setup.th.md)

### เกี่ยวกับการตรวจนโยบายใน CI

`scripts/check-app-policy.py` (job `audit` ของ CI) จะล้มเหลวเมื่อ:

- dependency โดยตรงใน `Cargo.toml`, `core/Cargo.toml`, `src-tauri/Cargo.toml` (ทุกตาราง dependency รวมถึง dev/build และที่เฉพาะ target) หรือ `package.json` ไม่อยู่ใน `scripts/allowed-dependencies.txt` หรือมี crate ที่ดึงมาจาก git/registry อื่น หรือผ่าน `[patch]`/`[replace]`
- CSP ใน `src-tauri/tauri.conf.json` ไม่ตรงกับค่าที่คาดไว้ซึ่งเขียนอยู่ในสคริปต์ทุกตัวอักษร
- capability ให้สิทธิ์ `shell:`, `http:`, `fs:` หรือ `updater:` หรือ IPC สำหรับ URL ระยะไกล
- มี Tauri config overlay (`tauri.<platform>.conf.json`, `tauri.conf.json5`, `Tauri.toml`) หรือ `src-tauri/permissions/`

การเพิ่ม dependency ทำโดยแก้รายการอนุญาต (allowlist) ใน pull request เดียวกัน และเพราะ `scripts/` อยู่ใน CODEOWNERS การเปลี่ยนแปลงนั้นจึงต้องให้คุณตรวจ ให้ถือว่า crate หรือ package ใหม่ใดๆ ที่ใช้เครือข่ายได้เป็นการตัดสินใจด้านความปลอดภัย

สิ่งที่มัน **ไม่** จับได้: dependency ทางอ้อม (transitive), release ที่เป็นอันตรายของ crate ที่อนุญาตไว้ (มีเพียง `cargo audit`/Dependabot สำหรับปัญหาที่ *เป็นที่รู้จักแล้ว* และการตรวจ lockfile), และโค้ดประสงค์ร้ายที่เขียนด้วย crate ที่อนุญาตหรือ standard library (เช่น `std::net::TcpStream`) การตรวจ diff ของ Rust และ TypeScript ยังคงจำเป็นอย่างยิ่ง

### ยังไม่ได้ทำ (ช่องว่างที่ทราบอยู่)

- **ไม่มี code signing** ตัวติดตั้งยังไม่ได้เซ็นด้วยใบรับรอง Windows (Authenticode) หรือ Apple Developer ID และไม่ได้ผ่าน notarization ผู้ใช้จึงเห็นคำเตือน Windows SmartScreen (และคำเตือน Gatekeeper กับ build macOS ใดๆ) และระบบปฏิบัติการยืนยันไม่ได้ว่าใคร build ไฟล์นี้ ขั้นตอนถัดไปเมื่อต้องการ: ซื้อใบรับรองแล้วเพิ่มการเซ็นรหัสใน release workflow (ต้องเก็บ secrets ไว้ใน environment `release`)
- **ไม่มีการเข้ารหัสไฟล์ข้อมูลภายในแอป** `contacts.json` เป็นข้อความธรรมดา (plain text) ผู้ใช้ได้รับคำแนะนำให้ใช้ BitLocker/FileVault
- **ไม่มี reproducible builds และไม่มี build provenance attestation** ผู้ใช้ build ตัวติดตั้งที่เหมือนกันทุกไบต์ด้วยตัวเองไม่ได้ ขั้นตอนถัดไปที่เป็นไปได้คือ GitHub artifact attestations (`actions/attest-build-provenance`) ซึ่งทำให้ผู้ใช้รัน `gh attestation verify` ได้
- **CSP ยังอนุญาต inline styles** (`style-src 'self' 'unsafe-inline'` ใน `src-tauri/tauri.conf.json`) เหตุผลที่ยังคงอยู่: production build ไม่มี `<style>` แบบ inline หรือ attribute `style=` และ TypeScript ไม่เคยตั้ง inline style attributes (ใช้เฉพาะ CSS class) จึงน่าจะเอาออกได้ แต่ Vite dev server ฉีดแท็ก `<style>` ซึ่งจะทำให้ `npm run tauri dev` พัง และตอนที่เขียนเอกสารนี้ไม่สามารถทดสอบ GUI ได้ inline styles รันสคริปต์ไม่ได้ และ `script-src` ยังคงเป็น `'self'` อย่างเดียว **ให้ประเมินใหม่หลังการทดสอบด้วยมือ:** เอา `'unsafe-inline'` ออก รัน [manual-test.th.md](manual-test.th.md) ให้ครบทุกข้อบน Windows และเก็บการเปลี่ยนแปลงนี้ไว้ก็ต่อเมื่อทุกหน้าจอยังดูถูกต้อง
- **คำเตือนเรื่อง advisory ของเครื่องมือ dev ที่ทราบอยู่** ณ เวลาที่เขียน `npm audit` (รวม dev dependencies) รายงาน advisory ระดับ critical/moderate ใน `vitest` และ dependency ของมันคือ `tinypool` / `@vitest/mocker` (เป็นเครื่องมือทดสอบเท่านั้น ไม่ได้ส่งไปกับแอป) CI ตรวจเฉพาะแพ็กเกจที่ส่งไปกับแอป (`--omit=dev`) แก้โดยอัปเกรด `vitest` เป็น major version ที่แก้แล้วใน PR แยกต่างหากที่มีการตรวจ
- **Rust crates ที่ไม่มีคนดูแลแล้ว (เป็นเพียงคำเตือน)** `cargo audit` เตือนเรื่อง `chrono` (ไม่มีคนดูแลแล้ว, `core` ใช้อยู่) และชุด GTK เฉพาะ Linux (`glib`, `proc-macro-error`) ซึ่งไม่อยู่ในตัวติดตั้งของ Windows/macOS
