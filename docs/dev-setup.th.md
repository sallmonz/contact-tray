# การติดตั้งสำหรับนักพัฒนา และวิธีรับไฟล์ทดสอบ

English: [dev-setup.md](dev-setup.md)

หน้านี้อธิบายวิธีรับไฟล์ทดสอบของ Contact Tray และวิธีเตรียมเครื่องสำหรับ build เอง เป้าหมายหลักคือ Windows ส่วน release แยกต่างหาก ดู [ควรใช้ build แบบไหน](#ควรใช้-build-แบบไหน)

## ใครต้องใช้อะไร

| คุณคือ | สิ่งที่ต้องมี |
| --- | --- |
| ผู้ทดสอบ (แค่อยากลองใช้แอป) | ไม่ต้องติดตั้งอะไรเลยนอกจากตัวแอป ดาวน์โหลด dev build ดูหัวข้อถัดไป |
| ผู้ร่วมพัฒนาที่แก้เฉพาะ UI ที่เขียนด้วย TypeScript | Node.js 22 สำหรับ `npm ci`, `npm test` และ `npm run build` รันเทสต์และตรวจชนิดข้อมูลได้ แต่เปิดหน้าต่างแอปไม่ได้ถ้าไม่มี Rust เพราะหน้าต่างคือแอป Tauri |
| ผู้ร่วมพัฒนาที่แก้ Rust หรืออยากรัน/build แอปในเครื่อง | Node.js 22, Rust ผ่าน rustup แบบ MSVC toolchain, Microsoft C++ Build Tools พร้อม workload "Desktop development with C++" และ WebView2 |

Tauri ไม่รองรับ MinGW (GNU toolchain) ดูหน้า prerequisites: https://v2.tauri.app/start/prerequisites/

## รับไฟล์ทดสอบโดยไม่ต้องติดตั้งเครื่องมือนักพัฒนา

workflow ของ GitHub ชื่อ "Dev build" จะ build ตัวติดตั้ง Windows ให้ นี่คือ build สำหรับพัฒนา ไม่ใช่ release

1. push หรือ merge การแก้ไขเข้า branch `develop` หรือเปิดที่เก็บบน GitHub ไปที่แท็บ Actions เลือก "Dev build" กด Run workflow แล้วเลือก branch `develop`
2. รอให้รันเสร็จ โดยปกติใช้เวลาประมาณ 10 ถึง 20 นาที (เป็นการประมาณ ยังไม่ได้วัดจริง)
3. เปิดหน้า run แล้วเลื่อนลงไปที่ "Artifacts" ดาวน์โหลดไฟล์ zip ชื่อ `contact-tray-dev-windows-x64-<commit>` ต้องล็อกอิน GitHub จึงจะดาวน์โหลด artifact ได้
4. แตกไฟล์ zip แล้วรันไฟล์ `...-setup.exe` ข้างใน
5. Windows SmartScreen จะเตือน เพราะ build นี้ไม่ได้ลงนามโค้ด (code-signed) ให้กด "More info" แล้วกด "Run anyway"
6. ตรวจเพิ่มเติม (ไม่บังคับ): เปิดหน้าสรุปของ run คัดลอกค่า SHA-256 ที่แสดงอยู่ แล้วเทียบกับผลของคำสั่งนี้ใน PowerShell (ในโฟลเดอร์ที่มีไฟล์):
   ```
   Get-FileHash .\<file>-setup.exe -Algorithm SHA256
   ```
7. artifact หมดอายุใน 14 วัน ถ้าต้องการใหม่ให้รัน workflow อีกครั้ง
8. เมื่อจะทดสอบ ให้ทำตาม [manual-test.th.md](manual-test.th.md) (อังกฤษ: [manual-test.md](manual-test.md)) เริ่มด้วยการลบโฟลเดอร์ `%APPDATA%\io.github.sallmonz.contact-tray` เพื่อให้การเปิดครั้งแรกสะอาด

dev build ไม่ใช่ release ไม่ได้ลงนาม และมีวันหมดอายุ ไฟล์ดาวน์โหลดที่เป็นทางการมีที่เดียวคือ https://github.com/sallmonz/contact-tray/releases

## เตรียมเครื่องเพื่อ build เอง (ผู้พัฒนา Rust)

ตั้งค่าครั้งเดียวบน Windows:

1. ติดตั้ง Git
2. ติดตั้ง Node.js 22
3. ติดตั้ง Rust ด้วย rustup จาก https://rustup.rs และใช้ MSVC toolchain ตามค่าเริ่มต้น
4. ติดตั้ง Microsoft C++ Build Tools ด้วย winget:
   ```
   winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   ผู้เขียนยังไม่ได้ตรวจสอบคำสั่งนี้ ถ้าไม่สำเร็จ ให้ตรวจ package id ที่ถูกต้องด้วย `winget search BuildTools` และเอกสารของ Microsoft ทางเลือกแบบทำเอง: ดาวน์โหลดจาก https://visualstudio.microsoft.com/visual-cpp-build-tools/ แล้วติ๊ก "Desktop development with C++"
5. ตรวจว่ามี WebView2 แล้ว (ดู https://v2.tauri.app/start/prerequisites/)
6. ปิดเทอร์มินัลแล้วเปิดใหม่ เพื่อให้เครื่องมือใหม่อยู่ใน PATH
7. ตรวจเครื่องมือ:
   ```
   cargo --version
   rustc --version
   ```

จากนั้นในโฟลเดอร์ของโปรเจกต์:

```
npm ci
npm run tauri dev
npm run tauri build -- --bundles nsis
```

- `npm run tauri dev` รันแอปในโหมดพัฒนา
- `npm run tauri build -- --bundles nsis` สร้างตัวติดตั้ง ไฟล์อยู่ที่ `target\release\bundle\nsis\`
- การคอมไพล์ครั้งแรกใช้เวลาหลายนาที ครั้งต่อไปจะเร็วขึ้น

ข้อผิดพลาดที่พบบ่อย:

| ข้อผิดพลาด | วิธีแก้ |
| --- | --- |
| `cargo metadata ... program not found` | Rust ไม่อยู่ใน PATH ปิดเทอร์มินัลแล้วเปิดใหม่ |
| `link.exe not found` | ติดตั้ง C++ Build Tools พร้อม workload "Desktop development with C++" |
| "version mismatched Tauri packages" | แพ็กเกจ npm `@tauri-apps/*` และ crate `tauri` ต้องมีเวอร์ชัน major.minor เดียวกัน ดูเวอร์ชันที่ล็อกไว้ใน `package.json` |

## ควรใช้ build แบบไหน

| Build | ใช้กับใคร | หมายเหตุ |
| --- | --- | --- |
| Dev build artifact (แท็บ Actions, "Dev build") | ผู้ทดสอบ | ไม่ได้ลงนาม หมดอายุใน 14 วัน ไม่ใช่ release |
| Build ในเครื่อง (`npm run tauri build`) | ผู้ร่วมพัฒนา | build บนเครื่องของตัวเอง ไม่ได้ลงนาม ไม่ใช่ release |
| Release (tag `v*`) | ทุกคน | สร้างเป็น draft ต้องให้เจ้าของอนุมัติ มี checksum เป็นไฟล์ดาวน์โหลดที่เป็นทางการเท่านั้น |
| `npm run tauri dev` | เพื่อการพัฒนาเท่านั้น | รันแอปกับ dev server ไม่ใช่ตัวติดตั้ง |

**macOS:** เวอร์ชัน 1.0.0 ไม่มีตัวติดตั้ง macOS อย่างเป็นทางการ เพราะยังไม่ได้ทดสอบ build บน macOS ผู้ร่วมพัฒนา build จากซอร์สโค้ดบน Mac ได้ (`npm run tauri -- build --bundles dmg`) ผลลัพธ์ไม่ได้ลงนาม ผู้เขียนยังไม่ได้ทดสอบ และไม่ใช่ release release workflow build เฉพาะ Windows ดูคอมเมนต์เหนือ build matrix ใน `.github/workflows/release.yml` สำหรับวิธีเปิดใช้อีกครั้งภายหลัง
