# DisIsCraft 1.0.0

ตัวจัดการบอท Minecraft Java สำหรับ Windows x64 พร้อมแดชบอร์ดธีมเทศกาล

## ดาวน์โหลดและเริ่มใช้งาน

ตารางเลือกไฟล์ตาม OS และวิธีติดตั้ง: [คู่มือไฟล์ Release](.github/release-notes.md)

ดาวน์โหลด **DisIsCraft-1.0.0-Windows-x64-Native-Portable.exe** จาก [GitHub Releases](https://github.com/watggwp/DisIsCraft/releases/latest) แล้วเปิดใช้งาน รุ่น native ใช้ egui/OpenGL ไม่ต้องติดตั้ง WebView2

1. เปิดหน้า **เพิ่มบอท** ใส่เซิร์ฟเวอร์ พอร์ต ชื่อผู้เล่น และรุ่น Minecraft
2. กดเริ่มบอท รองรับเซิร์ฟเวอร์ที่เปิด offline-mode; การลงชื่อเข้าใช้บัญชี Microsoft ยังไม่พร้อม
3. หน้า **ควบคุมบอท** เลือกเซิร์ฟเวอร์และบอทด้วย dropdown เลือกทั้งหมดเพื่อเริ่ม/หยุด ส่งแชต และสั่งเคลื่อนไหวเป็นกลุ่มได้
4. เลือกบอทหนึ่งตัวเพื่อดูแชตและเครื่องมือรายตัว กด **เปิดกระเป๋า** แล้วเลือกบอทใน dropdown คลิกซ้ายเพื่อหยิบ/วางทั้งกอง คลิกขวาเพื่อแบ่งครึ่ง/วางหนึ่งชิ้น และ Shift+คลิกเพื่อย้ายด่วน
5. ใน **การเก็บข้อความเซิร์ฟเวอร์** เลือกบอทที่ต้องการเก็บข้อความได้หลายตัว จำกัด 1–500 ข้อความต่อตัว ค่าเริ่มต้นไม่เก็บ ปิดแล้วล้างประวัติในหน่วยความจำทันที ค่าที่เลือกบันทึกข้ามการเปิดแอป แต่ตัวข้อความไม่ได้บันทึกลงดิสก์

ชื่อไฟล์เก่า DisIsCraft-Offline.exe เป็นสำเนาของแอปเดียวกัน ไม่ใช่รุ่นที่ทำงานได้โดยไม่ใช้เครือข่าย ใช้ DisIsCraft.exe เพียงไฟล์เดียวได้ การอัปเดตรุ่น native บน Windows: เปิดหน้า “รุ่นและอัปเดต” กดตรวจสอบ → ดาวน์โหลดอัปเดต → ติดตั้งและเปิดใหม่ → ยืนยัน แอปตรวจรุ่นเมื่อเปิดและตรวจ SHA256 จาก Release ก่อนติดตั้ง การยืนยันจะปิดแอป ตัดการเชื่อมต่อบอท แล้วแทนที่ EXE และเปิดใหม่ หากแทนที่หรือเปิดใหม่ล้มเหลวจะพยายามคืน EXE เดิม โฟลเดอร์แอปต้องเขียนได้; กรณีติดตั้งล้มเหลวดู install.log ในโฟลเดอร์ DisIsCraft-update-* ของ Windows Temp

## มีอะไรใหม่ใน 1.0.0

- แสดงเหตุผลหลุดและรายละเอียดที่เซิร์ฟเวอร์แจ้ง แยกข้อผิดพลาดชั่วคราวจากเหตุผลที่ควรหยุดลอง
- เปิดต่อใหม่รายบอท รอเพิ่ม 5–160 วินาที บวก 0–3 วินาที สูงสุด 6 ครั้ง รีเซ็ตเมื่อออนไลน์ต่อเนื่อง 60 วินาที
- สำรอง/นำเข้าโปรไฟล์ JSON ในเมนู “สำรอง / ดูแลโปรแกรม” ไม่รวมรหัสผ่านเป็นค่าเริ่มต้น นำเข้าแบบเพิ่มและข้ามรายการซ้ำ ไม่เชื่อมต่อเอง
- RAM/CPU จริงของแอปทั้งโปรเซสบนแถบข้าง อัปเดตทุก 2 วินาที CPU ปรับเทียบกับ logical processor ทั้งหมด RAM คือ working set


- อัปเดต native Windows จากในแอป พร้อมแจ้งเตือนทุกหน้าและตรวจซ้ำทุกชั่วโมง
- ชื่อแพ็กเกจ Release ระบุรุ่น, OS, สถาปัตยกรรม, native/Tauri และวิธีติดตั้ง

ฟีเจอร์เดิมจาก 0.2.0:

- โลโก้ D แบบ voxel และไอคอน EXE/หน้าต่างใหม่
- แดชบอร์ดแบบ 3 ธีมเทศกาล พร้อมปีใหม่ คริสต์มาส และซันเซ็ต
- Dropdown เลือกเซิร์ฟเวอร์/บอท ลดแผงควบคุมซ้ำเมื่อมีบอทหลายตัว
- เปิดกระเป๋าจากหน้าควบคุมและเลือกดูทีละบอท
- เลือกเก็บแชตรายบอท จำกัดคิวรับ 64 ข้อความและความยาว 2048 ตัวอักษรต่อข้อความ คิวเต็มอาจทิ้งข้อความเพื่อไม่บล็อกการเชื่อมต่อ
- เอาหน้ารายได้ออก ข้อมูลรายได้เก่าที่บันทึกไว้ยังคงอยู่

## รุ่น Minecraft กับรุ่นแอป

เลขแอป **1.0.0** แยกจากเลขโปรโตคอล Minecraft เสมอ

| Minecraft Java | โปรโตคอล | ความสามารถใน native |
| --- | --- | --- |
| 1.21.11 | 774 | เข้าเกม คงเซสชัน ส่งแชตและ /login |
| 26.2 | 776 | เข้าเกม แชต ควบคุม กระเป๋าและคำสั่งอัตโนมัติ |
| 26.4 | 778 | เข้าเกม แชต ควบคุม กระเป๋าและคำสั่งอัตโนมัติ |
| 26.4.1 | 779 | เข้าเกม แชต ควบคุม กระเป๋าและคำสั่งอัตโนมัติ |

Auto อ่านโปรโตคอลจาก Status และอาจลองรุ่นที่รองรับอีกครั้งหากเซิร์ฟเวอร์ปฏิเสธพร้อมระบุรุ่นอื่น ความสามารถอาจขึ้นกับเซิร์ฟเวอร์/ปลั๊กอิน ดูผลจริงแยกจาก mock ใน [PROGRESS.md](PROGRESS.md) การปิดเก็บแชตไม่ได้หยุดการรับแพ็กเก็ตเครือข่ายที่จำเป็น

## บิลด์และทดสอบบน Windows

ต้องมี Rust stable MSVC, Visual Studio Build Tools (Desktop development with C++ และ Windows SDK), Node.js 22 และ Git

```powershell
npm.cmd ci
cargo test --locked --manifest-path core/Cargo.toml
cargo test --locked --manifest-path desktop/Cargo.toml
npm.cmd run build
cargo build --locked --release --manifest-path desktop/Cargo.toml
```

ตรวจว่าทุกคำสั่งสำเร็จ ก่อนปิดแอปและคัดลอกไฟล์ใหม่:

```powershell
Copy-Item desktop/target/release/disiscraft-native.exe DisIsCraft.exe -Force
```

โลโก้ต้นฉบับอยู่ที่ assets/logo.png สร้างชุดไอคอนใหม่ด้วย `powershell -File assets/Generate-Icons.ps1`

## ออก Release เวอร์ชันใหม่

Workflow อยู่ที่ [.github/workflows/release.yml](.github/workflows/release.yml) การ push main อย่างเดียวไม่สร้าง Release; **push tag v* จะเริ่มบิลด์และเผยแพร่อัตโนมัติเมื่อทุก job ผ่าน** เจ้าของโปรเจกต์หรือผู้ที่ได้รับอนุญาตเป็นผู้สั่ง push/tag/เผยแพร่

1. เลือกเลขใหม่ที่ยังไม่มี tag เช่น 0.2.1
2. แก้ version ให้ตรงกันใน package.json, core/Cargo.toml, desktop/Cargo.toml, src-tauri/Cargo.toml และ src-tauri/tauri.conf.json ห้ามแก้เลขโปรโตคอลตามเลขแอป
3. อัปเดต lockfile โดยรัน `npm.cmd install --package-lock-only`, `cargo check --manifest-path core/Cargo.toml`, `cargo check --manifest-path desktop/Cargo.toml` และ `cargo check --manifest-path src-tauri/Cargo.toml` (Tauri ต้องมี dependency ของแพลตฟอร์มด้วย)
4. รันทดสอบและบิลด์ข้างต้น แก้ README/บันทึกการเปลี่ยนแปลง ตรวจ staged files ว่าไม่มีข้อมูลส่วนตัวหรือกุญแจ
5. Commit และ push จาก PowerShell ตัวอย่างเมื่อเตรียม 0.2.1 แล้ว:

```powershell
git status --short
git add README.md PROGRESS.md package.json package-lock.json core desktop src src-tauri .github assets .gitignore
git diff --cached --stat
git commit -m "Release 0.2.1: describe changes here"
git push origin main
# รันต่อเมื่อ push main สำเร็จ และตรวจว่าเลขรุ่นในไฟล์ตรงกับ tag
git tag -a v0.2.1 -m "DisIsCraft 0.2.1"
git push origin v0.2.1
```

เปิด [Actions](https://github.com/watggwp/DisIsCraft/actions) ดู workflow ของ tag นั้น งาน build สร้าง draft และแพ็กเกจ Tauri Windows เท่านั้น งาน native-windows สร้าง DisIsCraft.exe จากซอร์สล่าสุด งาน publish ตรวจ updater manifest/ไฟล์แนบ แล้วแนบ native EXE และเผยแพร่ Release

หาก job ล้มเหลว ให้เปิด log แก้ปัญหาและรันงานที่ล้มเหลวใหม่เมื่อเหมาะสม ถ้าต้องแก้โค้ดที่เผยแพร่แล้ว ให้ออกเลขเวอร์ชันใหม่แทนการย้าย tag เดิม **Run workflow** ใช้ทดลองบิลด์และรับ artifact; ไม่ทำขั้น publish ของ tag

### ตั้งค่า GitHub ครั้งแรก

Repository ต้องเปิด Actions และมี repository variable `TAURI_PUBLIC_KEY` พร้อม secrets `TAURI_SIGNING_PRIVATE_KEY` และ `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (หากกุญแจมีรหัสผ่าน) Workflow ใช้ GITHUB_TOKEN ที่ GitHub ให้โดยอัตโนมัติ โดยมีสิทธิ์ contents: write

สำหรับ repository ใหม่เท่านั้น ติดตั้ง GitHub CLI แล้วสร้างกุญแจ updater เก็บสำรองไว้นอก repository และใช้กุญแจเดิมทุก Release:

```powershell
gh auth login
$repo = 'watggwp/DisIsCraft'
$signingKeyPath = "$env:USERPROFILE/disiscraft-release.key"
npm.cmd run tauri signer generate -- -w $signingKeyPath
Get-Content -Raw $signingKeyPath | gh secret set TAURI_SIGNING_PRIVATE_KEY -R $repo
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD -R $repo
Get-Content -Raw "$signingKeyPath.pub" | gh variable set TAURI_PUBLIC_KEY -R $repo
```

ไม่สร้างกุญแจทับของเดิมเมื่อออกเวอร์ชันใหม่ และไม่ commit private key หรือรหัสผ่าน

## รุ่นเดิม Tauri และไฟล์อื่นใน Release

ไฟล์ setup.exe (NSIS), DMG และ AppImage มาจาก **แอป Tauri เดิม** ไม่ใช่ UI native ใหม่ด้านบน Windows ต้องมี WebView2 ส่วน native DisIsCraft.exe ไม่ต้องใช้ ฟีเจอร์ของสองแอปไม่เท่ากัน

```powershell
npm.cmd ci
npm.cmd run build
cargo build --locked --release --manifest-path src-tauri/Cargo.toml --features custom-protocol
```

Tauri มี updater ที่ใช้กุญแจและ latest.json บน Release; native Windows อัปเดตในแอปจาก DisIsCraft-<รุ่น>-Windows-x64-Native-Portable.exe และไฟล์ .sha256 คู่กันบน GitHub Release (รุ่นเก่าที่ไม่มีตัวอัปเดตต้องเปลี่ยน EXE เองหนึ่งครั้ง) การเซ็น Developer ID/notarization ของ macOS ยังไม่ได้ตั้งค่า

หากต้องการ Tauri แบบรวม WebView2 Runtime ใช้ `portable/Build.ps1 -RuntimeCab "C:\Downloads\runtime-x64.cab"` หลังบิลด์ Tauri โดยดาวน์โหลด CAB จาก Microsoft ก่อน ใน Actions ต้องตั้ง variables `WEBVIEW2_FIXED_X64_URL` และ `WEBVIEW2_FIXED_X64_SHA256` ให้ตรงกับ CAB ที่ตรวจสอบแล้ว จึงจะสร้าง DisIsCraft-Portable.exe เพิ่ม

## ขอบเขตผลทดสอบ

ผลก่อนเผยแพร่ 1.0.0: core 3 เทสต์, desktop 21 เทสต์, frontend build และ native release build การทดสอบเครือข่ายอัตโนมัติใช้ mock/local server ไม่ได้ยืนยันทุกฟีเจอร์บนเซิร์ฟเวอร์ Minecraft จริง ดูรายละเอียดและข้อจำกัดใน [PROGRESS.md](PROGRESS.md)

ระบบ native ใช้ HTTPS และ checksum จาก Release เดียวกันเพื่อตรวจความครบถ้วนของไฟล์ ไม่ใช่ลายเซ็นอิสระแบบ Tauri; Release ที่ไม่มีไฟล์ .sha256 คู่กับ native EXE ยังติดตั้งผ่านตัวอัปเดตไม่ได้ ทดสอบสคริปต์ด้วย `powershell.exe -NoProfile -ExecutionPolicy Bypass -File desktop/tests/updater.ps1` (mock เครือข่าย)

เมื่อมีรุ่นใหม่ native Windows จะแสดงแถบแจ้งเตือนด้านบนทุกหน้า พร้อมปุ่ม “ดูอัปเดต” ตรวจตอนเปิดแอปและทุก 1 ชั่วโมง ปุ่ม “ไว้ภายหลัง” ซ่อนเฉพาะรุ่นนั้นจนปิดแอป โดยยังแจ้งรุ่นที่ใหม่กว่าได้ การดาวน์โหลดและติดตั้งยังต้องกดเอง


รุ่นนี้บิลด์และเผยแพร่เฉพาะ Windows EXE เท่านั้น หยุดบิลด์ Linux/macOS เพิ่มปุ่มย่อ/แสดงบอทแยกรายเซิร์ฟเวอร์และจำสถานะข้ามเปิดแอป


การสำรองเก็บเซิร์ฟเวอร์ ชื่อบอท รุ่น Minecraft การต่อใหม่และการเก็บแชต หากต้องการรหัสผ่านให้เลือก checkbox ก่อนเลือกไฟล์ (JSON ไม่เข้ารหัส) ไฟล์ต้องไม่เกิน 5 MiB และ 1000 โปรไฟล์ จะตรวจทั้งไฟล์ก่อนนำเข้า และให้ยืนยันจำนวนที่จะเพิ่ม/ข้ามรายการซ้ำ ไม่เปลี่ยนโปรไฟล์ที่ใช้อยู่และไม่เริ่มบอทอัตโนมัติ

การจำแนกเหตุผลหลุดอาศัยข้อความจากเซิร์ฟเวอร์/เครือข่าย ข้อความเฉพาะปลั๊กอินอาจถูกจัดเป็นไม่ทราบสาเหตุและหยุดต่อใหม่เพื่อให้ผู้ใช้ตรวจสอบเอง เหตุผลล่าสุดที่แสดงจะซ่อนรหัสผ่านที่แอปรู้จัก แต่บันทึกข้อความจากเซิร์ฟเวอร์อาจมีข้อมูลอื่นที่ควรตรวจสอบก่อนแชร์
