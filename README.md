# DisIsCraft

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
