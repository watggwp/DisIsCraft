# DisIsCraft

## Windows native (egui)

เปิด `DisIsCraft.exe` เพื่อเช็กสถานะเซิร์ฟเวอร์โดยตรง หรือใช้ `DisIsCraft.cmd` เพื่อรันจากซอร์สด้วย Cargo ตัว native ใช้ OpenGL และไม่ต้องมี WebView2 บิลด์ด้วย `cargo build --locked --release --manifest-path desktop/Cargo.toml` ไฟล์ผลลัพธ์อยู่ที่ `desktop/target/release/disiscraft-native.exe` ใน Actions ให้เลือก artifact `DisIsCraft-native-windows-x64` สำหรับเซิร์ฟเวอร์ Java ที่เปิด offline-mode ให้กรอกที่อยู่ พอร์ต และชื่อ แล้วกด **เริ่มบอท** เพิ่มบอทได้ด้วยชื่ออื่นในหน้าต่างเดียว กด **หยุด** ที่แถวของบอทเพื่อปิดเซสชัน การลงชื่อเข้าใช้ Microsoft ยังไม่พร้อม

ในหน้า **เพิ่มบอท → รุ่น Minecraft** เลือก Auto, 1.21.11, 26.2, 26.4 หรือ 26.4.1 ได้ Auto อ่านเลขโปรโตคอลจาก Status และถ้าล็อบบี้ปฏิเสธพร้อมระบุรุ่นอื่นที่รองรับ จะเว้นช่วงแล้วลองรุ่นนั้นอีกหนึ่งครั้ง หากรู้ว่าล็อบบี้ใช้ 26.2 ให้เลือกรุ่นนี้โดยตรงเพื่อเริ่มด้วยโปรโตคอล 776 โหมด 1.21.11 รองรับการล็อกอินและคงเซสชัน ส่วนเครื่องมือควบคุมในเกม กระเป๋า และคำสั่งอัตโนมัติใช้กับ 26.2 และ 26.4.x

## รุ่นเดิม Tauri (WebView2)

เปิด `src-tauri/target/release/disiscraft-desktop.exe` หลังบิลด์ เครื่องที่เปิดต้องมี Microsoft Edge WebView2 Runtime

หากต้องการสร้างไฟล์นี้ใหม่หลังแก้ซอร์ส ให้รันจากรากโปรเจกต์ใน PowerShell

```powershell
npm.cmd install
npm.cmd run build
if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed' }
cargo build --release --manifest-path src-tauri/Cargo.toml --features custom-protocol
if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed' }

```

โครงการระหว่างพัฒนา รุ่นแอป 0.1.0 สำหรับ Windows x64 ตรวจสถานะ Minecraft Java ได้จาก CLI ส่วนการเข้าเกมยังอยู่ระหว่างพัฒนา ดูผลทดสอบใน PROGRESS.md

## เปิดบน Windows

ติดตั้ง Rust stable แบบ MSVC, Visual Studio Build Tools พร้อม Desktop development with C++, WebView2 และ Node.js 22 แล้วเปิด PowerShell ในโฟลเดอร์นี้

```powershell
cargo test --manifest-path core/Cargo.toml
cargo install --path core
disiscraft status play.amorycraft.com 25565
npm.cmd install
npm.cmd run tauri dev
```

## ตั้งค่า GitHub และกุญแจ

สร้าง public repository สำหรับแจกโปรแกรม กรอก OWNER/REPO ของคุณในคำสั่งด้านล่าง Workflow อ่านชื่อ repository จาก GitHub โดยตรง เก็บไฟล์กุญแจและรหัสผ่านสำรองนอก repository ใช้กุญแจเดิมทุกเวอร์ชัน

```powershell
$repo = 'OWNER/REPO'
git init -b main
git remote add origin "https://github.com/$repo.git"
gh auth login
$key = "$env:USERPROFILE/disiscraft-release.key"
npm.cmd run tauri signer generate -- -w $key
Get-Content -Raw $key | gh secret set TAURI_SIGNING_PRIVATE_KEY -R $repo
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD -R $repo
Get-Content -Raw "$key.pub" | gh variable set TAURI_PUBLIC_KEY -R $repo
```

กรอกรหัสผ่านกุญแจที่ prompt ของ gh จากนั้น commit และ push โค้ดไปยัง main เลือก Actions → DisIsCraft → Run workflow เพื่อดาวน์โหลด artifact จากหน้าผลรัน เมื่อต้องการเผยแพร่จริง ตั้ง version ใน package.json, Cargo.toml ทั้งสองไฟล์ และ src-tauri/tauri.conf.json ให้ตรงกัน ใส่รายละเอียดการเปลี่ยนแปลงในข้อความ commit สุดท้าย แล้วเจ้าของโครงการรัน

```powershell
git tag v0.1.0
git push origin v0.1.0
```

## ทดสอบอัปเดตก่อนแจกจริง

ใช้ repository ทดสอบและกุญแจทดสอบของตัวเองตั้งแต่บิลด์แรก ติดตั้ง NSIS รุ่น 0.1.0 จากนั้นออก v0.1.1 ที่ repo เดิมโดยใช้กุญแจเดิม เปิดแอป ตรวจเลขรุ่นและข้อความจาก commit กดไว้ภายหลัง ตรวจว่ารุ่นยังเป็น 0.1.0 แล้วกดตรวจสอบอีกครั้ง กดอัปเดตตอนนี้และตรวจว่าโปรแกรมเปิดกลับมาเป็น 0.1.1

ติดตั้ง 0.1.0 ใหม่ ตัดอินเทอร์เน็ตขณะดาวน์โหลด ตรวจว่ามีข้อความผิดพลาดและยังเปิดหน้าควบคุมได้ ต่อเน็ตแล้วลองใหม่ สำหรับกรณีลายเซ็นผิด ให้แทนค่า signature ของ windows-x86_64 ใน latest.json บน Release ทดสอบด้วยลายเซ็นจากอีก build ตรวจว่าปลั๊กอินปฏิเสธไฟล์และยังใช้ 0.1.0 อยู่ แล้วคืน manifest เดิม
เปิด UI รุ่น Tauri สำหรับพัฒนาด้วย `npm.cmd run tauri dev`

## แจกโปรแกรมไฟล์เดียวสำหรับ Windows 10/11 x64

ผู้สร้างดาวน์โหลด WebView2 Fixed Version รุ่น x64 จาก Microsoft (https://developer.microsoft.com/microsoft-edge/webview2/#download) เก็บไฟล์ CAB และบิลด์รุ่น Tauri ก่อน จากนั้นรัน

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File portable/Build.ps1 -RuntimeCab "C:\Downloads\Microsoft.WebView2.FixedVersionRuntime.x64.cab"
```

ส่งเฉพาะ DisIsCraft-Portable.exe ให้ผู้ใช้ เปิดครั้งแรกจะแตกแอปและ runtime ลง LocalAppData ของผู้ใช้ การเปิดครั้งต่อไปใช้ไฟล์เดิม เครื่องปลายทางต้องมีพื้นที่สำหรับไฟล์ที่แตก และอนุญาตให้รันโปรแกรมจาก LocalAppData

สำหรับ Actions ให้ตั้ง repository variables WEBVIEW2_FIXED_X64_URL เป็นลิงก์ดาวน์โหลด CAB รุ่นที่เลือกผ่าน HTTPS และ WEBVIEW2_FIXED_X64_SHA256 เป็นผล Get-FileHash ของ CAB ที่ตรวจแหล่งที่มาแล้ว เปลี่ยนทั้งสองค่าเมื่ออัปเดตรุ่น runtime ตัว portable รุ่นใหม่แจกโดยเปลี่ยนไฟล์ EXE ทั้งไฟล์ ส่วน updater ในแอปใช้งานกับช่องทางตัวติดตั้ง NSIS

## ดาวน์โหลดและอัปเดตบนเดสก์ท็อป

ใน GitHub Releases เลือก setup.exe สำหรับ Windows x64, DMG สำหรับ Mac Intel หรือ Apple Silicon (ลากแอปไปที่ Applications) หรือ AppImage สำหรับ Linux x64 (ให้สิทธิ์รันด้วย chmod +x) หน้า ตั้งค่า → อัปเดตโปรแกรม ใช้ manifest เดียวกันและเลือกรุ่นตามระบบ สำหรับ Windows Portable ให้ดาวน์โหลด EXE ใหม่ทั้งไฟล์

Run workflow ใช้ทดลองบิลด์ทั้งสามระบบในหน้า Actions เมื่อเจ้าของ push tag งานจะสร้าง draft แล้วตรวจรายการแพ็กเกจและลายเซ็นก่อนเผยแพร่ ใช้ public repository, TAURI_PUBLIC_KEY และ signing secrets ตามคู่มือด้านบน ไฟล์ที่บิลด์ก่อนตั้ง endpoint กับ public key ต้องเปลี่ยนมาใช้รุ่นจาก Release ครั้งแรกด้วยตนเอง ตัวเลือก WEBVIEW2_FIXED_X64_URL และ SHA256 ใช้เฉพาะเมื่อจะสร้างไฟล์ Portable เพิ่ม กุญแจ updater ใช้ตรวจไฟล์อัปเดต การเซ็น Developer ID และ notarization สำหรับ macOS ยังไม่ได้ตั้งค่า
