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
Windows native egui/eframe 0.31.1 บิลด์ release แบบ locked และเปิด DisIsCraft.exe จริง (4601856 ไบต์) พบหน้าต่าง DisIsCraft ตอบสนอง ตรวจ status ผ่านแกนเดิม ยังไม่ได้ทดสอบกดเชื่อมต่อจากหน้าต่างใหม่หรือวัด RAM หลายบอท เทสต์ core แบบ mock ผ่าน 3/3 เมื่ออนุญาต loopback และ npm build รุ่นเดิมผ่าน เพิ่ม artifact native ใน workflow แต่ยังไม่ได้รันบน GitHub สำหรับรุ่นนี้ minecraft-data มี 26.4.1 = 779 ใน protocolVersions แต่ไม่มี mapping ของรุ่นใน dataPaths.pc ขณะที่ Azalea 0.17.0 รองรับ 26.4 (778) ยังไม่ได้เพิ่ม Login, offline-mode หรือ Microsoft online-mode
เพิ่ม offline-mode 26.4.1 ผ่าน ghast-client 0.9.4 ใช้ GameVersion::V26_4_1 (779) และตรวจ mc-protocol ตามที่ผู้ใช้อนุญาต เพิ่มหลายเซสชันบน Tokio runtime เดียวและปุ่มหยุด ผลจริง: บิลด์และเปิดหน้าต่าง DisIsCraft-Offline.exe (11840000 ไบต์) ผ่าน ไฟล์ชื่อเดิมเปิดใช้อยู่ ผลจำลอง: mock TCP ตรวจ handshake 779, Login Hello พร้อมชื่อและ UUID, รับเหตุผลปฏิเสธผ่าน เทสต์ core ผ่าน 3/3 และ npm build ผ่าน ยังไม่ได้ยืนยัน Play กับเซิร์ฟเวอร์จริง วัดทรัพยากรหลายบอท หรือทดสอบ Microsoft login
ปรับหน้าต่าง egui ตามแนวทาง frontend-design แยกผลตรวจเซิร์ฟเวอร์จากข้อความเพิ่มบอท ปรับสี ขนาดปุ่ม และพื้นที่เลื่อน ทดสอบเปิด EXE จริงผ่าน เทสต์ core 3/3 และ offline login mock 1/1 ผ่าน npm build ผ่าน ยังไม่ได้ทดสอบเข้าเกมจริงในรอบนี้
ใช้ UI/UX Pro Max design-system สำหรับแดชบอร์ด native ปรับพื้นเข้ม ขนาดปุ่ม ข้อแนะนำชื่อผู้เล่น จำนวนรายการ และสีสถานะพร้อมข้อความ Build Windows release และเปิดหน้าต่างจริงผ่าน เทสต์ core 3/3 login mock 1/1 และ npm build ผ่าน
ออกแบบหน้าต่างใหม่ด้วย UI/UX Pro Max เพิ่มหน้าภาพรวมพร้อมภาพพิกเซลอาร์ต การ์ดสรุปจากเซสชันจริง และหน้าเชื่อมต่อ แถบนำทางปรับตามความกว้าง บิลด์ EXE ผ่าน ตรวจภาพหน้าต่างจาก Windows และเทสต์ core 3/3, login mock 1/1, npm build ผ่าน
