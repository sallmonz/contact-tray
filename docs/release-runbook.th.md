# Release runbook: การเผยแพร่ v1.0.0 (สำหรับเจ้าของเท่านั้น)

*ฉบับแปลภาษาไทยของ [release-runbook.md](release-runbook.md) — ถ้าสองฉบับไม่ตรงกัน ให้ถือฉบับภาษาอังกฤษเป็นหลัก*

## สรุปสั้นๆ: ต้องทำอะไรก่อน tag แรก

รายการนี้เป็นภาพรวมให้ดูในแวบเดียว มันสรุปเฉพาะสิ่งที่เอกสารนี้และ [release-checklist.th.md](release-checklist.th.md) บอกไว้แล้ว ไม่ได้เพิ่มข้อมูลใหม่ ยังไม่มีอะไรถูกตั้งค่าให้คุณ คุณต้องทำเองทั้งหมด

- เปิด 2FA/passkey ให้บัญชี GitHub ของคุณ: [A1](release-checklist.th.md#a1-ปกป้องบัญชี-github-ของคุณ-สำคัญที่สุด)
- ตั้ง ruleset ป้องกัน `main`: [A2](release-checklist.th.md#a2-ruleset-สำหรับ-branch-main) — คุณต้อง **ตัดสินใจเอง** ว่าจะเลือกตัวเลือกสำหรับคนทำงานคนเดียวข้อไหน (Option 1, 2 หรือ 3) ดูหัวข้อ "ถ้าคุณทำงานคนเดียว" ใน A2
- ตั้ง ruleset ให้ tag `v*` สร้างได้เฉพาะเจ้าของ: [A3](release-checklist.th.md#a3-ruleset-สำหรับ-release-tags-v)
- ตั้งค่า Actions: [A4](release-checklist.th.md#a4-การตั้งค่า-actions)
- สร้างและป้องกัน environment `release` **ก่อน** push tag ใดๆ: [A5](release-checklist.th.md#a5-environment-release) — ถ้าไม่ทำ GitHub จะสร้างมันแบบไม่มีการป้องกัน และ job `publish` จะรันโดยไม่ต้องรอการอนุมัติจากคุณ
- ทดสอบตัวติดตั้งบน Windows ให้ผ่านทุกข้อ ([ขั้นตอนที่ 2](#2-ยืนยันการทดสอบบน-windows)) แล้วเปิด pull request จาก `develop` ไป `main` ([ขั้นตอนที่ 3](#3-pull-request-จาก-develop-ไป-main))

เรื่องที่คุณยังต้องตัดสินใจเองเหลือเรื่องเดียว: จะใช้ Option ไหน (1/2/3) สำหรับ ruleset ของ `main` (release 1.0.0 เผยแพร่เฉพาะตัวติดตั้ง Windows จึงไม่ต้องตัดสินใจเรื่อง macOS ดู "อ่านข้อนี้ก่อน" ด้านล่าง)

---

นี่คือรายการเรียงลำดับของสิ่งที่ **คุณ** (เจ้าของ repository) ต้องทำเพื่อเผยแพร่
`v1.0.0` เอกสารนี้ไม่ได้ทวนรายละเอียดที่อยู่ใน
[release-checklist.th.md](release-checklist.th.md) แต่จะลิงก์ไปที่นั่น ยังไม่มีอะไรในนี้
ที่ถูกทำให้คุณแล้ว และเอกสารนี้ไม่ได้อ้างว่ามีการตั้งค่า GitHub ใดๆ
เสร็จแล้ว

อ่านข้อนี้ก่อน:

- **การ push tag (ขั้นตอนที่ 4) คือขั้นตอนที่เริ่มการ build release** จนกว่าจะถึงตอนนั้น
  ยังไม่มีอะไรถูก build หรือเผยแพร่
- release workflow สร้าง release แบบ **draft** ยังไม่มีอะไรเป็นสาธารณะจนกว่าคุณจะ
  คลิก **Publish release** (ขั้นตอนที่ 6)
- **1.0.0 เผยแพร่เฉพาะตัวติดตั้ง Windows** ผู้เขียนไม่เคยทดสอบตัวติดตั้ง macOS
  จึงไม่ build และไม่เผยแพร่ใน 1.0.0 ถ้าจะเปิดใช้อีกครั้งภายหลัง ให้ทำตามคอมเมนต์
  เหนือ build matrix ใน `.github/workflows/release.yml` และทำหลังจากทดสอบตัวติดตั้ง
  macOS แล้วเท่านั้น
- ตัวติดตั้งยังไม่ได้เซ็นรหัส (code signing) ผู้ใช้จะเห็นคำเตือน Windows SmartScreen
  (ดู [user-guide.th.md](user-guide.th.md) หัวข้อที่ 1)

## 1. การตั้งค่า GitHub ครั้งเดียว (ก่อน tag แรก)

การตั้งค่าเหล่านี้อยู่บน GitHub และตั้งจากโค้ดไม่ได้ ให้ทำทุกข้อ เรียงตามลำดับ
ความสำคัญ และติ๊กช่องใน
[release-checklist.th.md](release-checklist.th.md) Part A:

- [ ] **A1** ปกป้องบัญชีของคุณ (passkey/2FA, recovery codes, ลบ token เก่า)
- [ ] **A2** Ruleset สำหรับ `main` (ต้องมี pull request, ต้องผ่าน CI checks ที่กำหนด, ห้าม force-push)
- [ ] **A3** Ruleset สำหรับ release tags `v*` (มีแต่คุณที่สร้างได้)
- [ ] **A4** การตั้งค่า Actions (actions ที่อนุญาต, การอนุมัติ fork PR, token เริ่มต้นแบบอ่านอย่างเดียว)
- [ ] **A5** Environment `release` ที่มีคุณเป็น required reviewer และอนุญาตเฉพาะ tag `v*`
      **ทำข้อนี้ก่อน push tag ใดๆ** ถ้ายังไม่มี environment
      GitHub จะสร้างมันแบบไม่มีการป้องกันในครั้งแรกที่ workflow ใช้
      และ job publish จะรันโดยไม่รอคุณ
- [ ] **A6** ฟีเจอร์ความปลอดภัย (Dependabot, secret scanning, private vulnerability reporting)
- [ ] **A7** ตรวจ collaborators และ integrations

อย่างน้อย A2, A3 และ A5 จำเป็นเพื่อให้ขั้นตอน release ด้านล่างทำงานตาม
ที่อธิบายไว้ pull request แรกในขั้นตอนที่ 3 เป็นจังหวะที่ดีในการยืนยันว่า
required checks จาก A2 ขึ้นมาแล้ว

## 2. ยืนยันการทดสอบบน Windows

1. เปิดแท็บ **Actions** ของ repository เลือกการรัน **Dev build** ที่สำเร็จล่าสุด
   บน `develop` (ต้อง build จาก commit ของ `develop` ที่คุณกำลังจะ
   merge; commit ที่คุณ tag ภายหลังคือ merge commit บน `main` ซึ่งมี
   เนื้อหาเหมือนกันแต่ SHA ต่างกัน) แล้วดาวน์โหลด artifact ขั้นตอนสำหรับเรื่องนี้อยู่ใน [dev-setup.th.md](dev-setup.th.md)
2. ติดตั้งบนเครื่อง Windows จริง และรัน
   [manual-test.th.md](manual-test.th.md) ให้ครบทุกข้อ รวมถึงข้อ 34 ถึง 36 (ปุ่มคีย์บอร์ด
   และ layout)
3. [ ] ผ่านทุกข้อ ถ้ามีข้อที่ไม่ผ่าน ให้แก้บน `develop` แล้วทำซ้ำ
   ตั้งแต่ขั้นตอนนี้ด้วย Dev build ตัวใหม่

## 3. Pull request จาก `develop` ไป `main`

1. บน GitHub เปิด pull request จาก `develop` เข้า `main` ตรวจว่า
   เวอร์ชันใน `package.json`, `src-tauri/tauri.conf.json`,
   `src-tauri/Cargo.toml` และ `core/Cargo.toml` คือ `1.0.0` และ [CHANGELOG.md](../CHANGELOG.md)
   เขียนสิ่งที่คุณต้องการให้ผู้ใช้อ่านแล้ว
2. รอให้ CI ผ่าน (ทุก check ที่ A2 กำหนดว่าต้องผ่าน)
3. Merge มัน จด commit ที่ตอนนี้อยู่ที่หัวของ `main` ไว้

ทำไม pull request จึงข้ามไม่ได้: job แรกของ
`.github/workflows/release.yml` (`preflight`) ปฏิเสธทุก tag ที่ commit ไม่อยู่
บน default branch คอมเมนต์และกฎของมันเขียนว่า:

> Refuse tags that point at commits not on the default branch, i.e. code that
> never went through a pull request into main.

และมันจะล้มเหลวด้วยข้อความ `Tagged commit $SHA is not on $DEFAULT_BRANCH` เว้นแต่
`gh api repos/$REPO/compare/$DEFAULT_BRANCH...$SHA` จะรายงานสถานะเป็น
`identical` หรือ `behind` ดังนั้นให้ tag commit ที่อยู่บน `main` ไม่ใช่ commit ที่
มีอยู่แค่บน `develop` (ถ้าคุณ merge แบบ "Squash" หรือ "Rebase" commit บน
`main` จะเป็น commit ใหม่: ให้ tag อันนั้น ไม่ใช่หัวของ `develop` เดิม)

## 4. สร้าง tag `v1.0.0` (ขั้นตอนนี้เริ่มการ build release)

รันบนคอมพิวเตอร์ของคุณ หลังการ merge:

```
git switch main
git pull
git log --oneline -1          # check this is the merge commit you expect
git tag -a v1.0.0 -m "Contact Tray 1.0.0"   # annotated tag
# or the lightweight form: git tag v1.0.0
git push origin v1.0.0
```

**บรรทัด `git push origin v1.0.0` คือบรรทัดที่เริ่มการ build** ให้ push เฉพาะ
tag นี้ (ไม่ใช่ `--tags`) tag ต้องตรงกับเวอร์ชันของ bundle: job publish
ตัดตัว `v` ข้างหน้าออก และคาดว่าชื่อไฟล์ตัวติดตั้งจะมี `1.0.0`
(`Contact-Tray_1.0.0_x64-setup.exe`) ชื่อนี้มาจาก `version` ใน
`src-tauri/tauri.conf.json` ซึ่งคือ `1.0.0`

จากนั้นตรวจการรันตามที่ [release-checklist.th.md](release-checklist.th.md) Part B
ขั้นตอนที่ 3 บอกไว้: **Actions** แล้ว **Release** ผู้กระทำ (actor) ต้องเป็นคุณ และ `preflight` กับ
job `build` เพียงตัวเดียว (`build (windows-x64)`) ต้องเป็นสีเขียว

**ถ้า tag `v1.0.0` ถูก push ไปแล้วก่อนการเปลี่ยนเป็น Windows อย่างเดียว และการรันนั้นล้มเหลวหรือถูกยกเลิก และไม่เคยมีอะไรถูกเผยแพร่เลย** (ไม่มี draft และไม่มี release สาธารณะ): ให้ลบ tag แล้ว tag ใหม่หลังจากการแก้ไขถูก merge เข้า `main`:

```
git push origin :refs/tags/v1.0.0
git tag -d v1.0.0
```

จากนั้นทำขั้นตอนที่ 4 ซ้ำตั้งแต่ `git switch main` การใช้ชื่อ tag เดิมซ้ำทำได้
**เฉพาะ** เพราะไม่เคยมีอะไรถูกเผยแพร่ภายใต้ tag นั้นเลย ห้ามทำเช่นนี้กับ tag ที่มี release
ที่เผยแพร่แล้ว หรือที่ใครอาจดาวน์โหลดไฟล์ไปแล้ว

## 5. อนุมัติ environment `release`

เมื่อ job `publish` แสดง **Waiting for review** ให้เปิดมัน เลือก **Review
deployments** ติ๊ก `release` และ **Approve and deploy** อนุมัติเฉพาะการรันที่คุณ
เริ่มเอง ถ้า `publish` **ไม่** รอ แสดงว่า environment ไม่ได้รับการป้องกัน: ให้หยุด
ลบ draft ที่มันสร้าง แก้ A5 แล้วเริ่มใหม่ (Part B ขั้นตอนที่ 4)

## 6. ตรวจ draft แล้วจึง publish

1. **Releases** แล้วเลือก draft `Contact Tray v1.0.0` ต้องมีไฟล์ที่อัปโหลด
   2 ไฟล์พอดี (GitHub ยังแสดงไฟล์ zip และ tar.gz "Source code" ที่สร้างอัตโนมัติ
   ด้วย; ไฟล์เหล่านั้นไม่ใช่ของเรา): `Contact-Tray_1.0.0_x64-setup.exe`
   และ `SHA256SUMS.txt`
2. เปรียบเทียบ `SHA256SUMS.txt` กับ checksum (ค่าตรวจสอบไฟล์) ที่พิมพ์ใน log ของ job `publish`
   ดาวน์โหลดไฟล์แล้วตรวจ (คำสั่งอยู่ใน
   [release-checklist.th.md](release-checklist.th.md) Part B ขั้นตอนที่ 5)
3. อ่านสิ่งที่อยู่ใน release: `git log` และ `git diff --stat` ตามที่ Part B
   ขั้นตอนที่ 6 บอก (สำหรับ release แรก ให้ตรวจประวัติทั้งหมดที่คุณไม่แน่ใจ)
4. ติดตั้ง `.exe` ที่ดาวน์โหลดมาอีกครั้งบน Windows และรัน
   [manual-test.th.md](manual-test.th.md) แบบสั้น (เปิดใช้ครั้งแรก, เพิ่ม, ค้นหา, แก้ไข, ลบ)
5. แก้บันทึกของ draft ได้ถ้าต้องการ (บันทึกบอกอยู่แล้วว่า release นี้มีเฉพาะ Windows
   และตัวติดตั้ง macOS ยังไม่ได้ทดสอบจึงไม่รวมอยู่ด้วย) แล้วคลิก
   **Publish release**

## 7. ถ้ามีอะไรผิดพลาด

ทำตาม [release-checklist.th.md](release-checklist.th.md) **Part C: ถ้ามีอะไรผิดพลาด**
(หยุดการแพร่กระจาย, รักษาความปลอดภัยของบัญชี, หาสาเหตุ, แจ้งผู้ใช้, ออกเวอร์ชันที่แก้แล้ว)
ถ้ามีแค่ตัว build หรือ checksum ที่ดูผิดปกติและยังไม่ได้เผยแพร่อะไร ให้ลบ draft release และ tag
(`git push origin :refs/tags/v1.0.0`) แก้สาเหตุบน `develop` แล้วเริ่มใหม่
ตั้งแต่ขั้นตอนที่ 3 ด้วย commit ใหม่ ห้ามย้ายหรือใช้ tag ที่เคยเผยแพร่แล้วซ้ำ
