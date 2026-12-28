# สถานะ DisIsCraft

Windows ใน workspace นี้คอมไพล์แกน Rust ได้ มี CLI status และ GUI เรียกฟังก์ชันเดียวกัน เทสต์ mock TCP เปิด listener ได้แต่เชื่อมต่อ loopback ไม่สำเร็จ ยังไม่ได้ตรวจเซิร์ฟเวอร์ Minecraft จริง

minecraft-data ยืนยันเลข 779 สำหรับ 26.4.1 ใน data/pc/common/protocolVersions.json แต่ยังยืนยัน schema รายแพ็กเก็ตไม่ได้ งานถัดไปคือ login, compression, configuration, Play, chat, keep-alive และ shutdown พร้อมเหตุผลตัดการเชื่อมต่อ ทั้ง offline-mode และ Microsoft online-mode ยังไม่เสร็จ ปุ่มเชื่อมต่อและหยุดจึงยังปิดอยู่

มีซอร์ส Tauri/React และ updater แต่ npm registry ถูกปฏิเสธและแพ็กเกจ Tauri ไม่มีใน cache ยังไม่ได้เปิด GUI บิลด์ NSIS หรือยืนยันการอัปเดตจริง การเตือนและหยุดบอทก่อนติดตั้งยังรอ session manager

รอ repository, public key, Actions Secrets และเซิร์ฟเวอร์ทดสอบจากเจ้าของ ใช้ README สำหรับ Run workflow และทดสอบสองรุ่น ยังไม่ได้สร้าง tag หรือ Release
ลอง CLI status กับ play.amorycraft.com:25565 จาก workspace แล้ว เชื่อมต่อ TCP ไม่สำเร็จ ยังยืนยันสถานะหรือการเข้า Play ไม่ได้

ผลจากเครื่อง Windows ของผู้ใช้ (PowerShell 5.1): disiscraft.exe status play.amorycraft.com 25565 ได้รับ Status Response จริง ชื่อ Velocity 1.7.2-26.4.1 โปรโตคอล 779 ผู้เล่น 366/367 ณ เวลาทดสอบ ยืนยันขั้น Status แล้ว ส่วน Login และ Play ยังไม่ได้ทดสอบ
เพิ่มตัวเปิด DisIsCraft.cmd และหน้าผล Status ภาษาไทยแสดงชื่อรุ่น โปรโตคอล และจำนวนผู้เล่น เพิ่มเทสต์แพ็กเก็ต Status ในหน่วยความจำ การติดตั้ง npm ยังถูกปฏิเสธ (EACCES) จึงยังรัน UI ไม่ได้ใน workspace นี้
บิลด์ React/Vite และ Tauri release พร้อม custom-protocol ผ่านแล้ว ไฟล์ DisIsCraft.exe ที่รากโปรเจกต์เป็น Windows x64 GUI ขนาด 12330496 ไบต์ ยังไม่ได้ทดสอบเปิดหน้าต่างและระบบอัปเดตของไฟล์นี้
เพิ่ม portable/Build.ps1 และ launcher สำหรับแพ็ก Fixed Version Runtime พร้อมแอปลง EXE เดียว ทดสอบบิลด์ด้วย CAB จำลองบน Windows และตรวจ embedded payload.zip ผ่าน ยังขาด Fixed Version x64 CAB จริงใน workspace การเชื่อมต่อดาวน์โหลด Microsoft ถูกปฏิเสธ ยังไม่ได้สร้าง portable สำหรับแจกหรือทดสอบบน Windows สะอาด
เพิ่ม GitHub matrix สำหรับ Windows x64, macOS universal, Linux x64 พร้อมตรวจ latest.json และ assets ก่อน publish ทดสอบ manifest จำลองผ่านและ npm run build ผ่าน เทสต์ Rust ผ่าน 2/3 ใน workspace เทสต์ TCP loopback ยังไม่ผ่าน ยังไม่ได้รัน GitHub Actions หรือทดสอบอัปเดตบนเครื่องปลายทาง และไม่มีการเผยแพร่
