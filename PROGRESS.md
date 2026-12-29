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

## จุดรับงานต่อ 29 ธันวาคม 2026 — แดชบอร์ดและเว็บมือถือ

- หน้าแดชบอร์ดจัดกลุ่มตามเซิร์ฟเวอร์ มีเริ่ม/หยุดทั้งหมดและเริ่ม/หยุด/เริ่มใหม่รายตัว โปรไฟล์บอทบันทึกข้ามการเปิดโปรแกรม มีสวิตช์เริ่มโปรไฟล์อัตโนมัติ เลือด อาหาร และ XYZ อ่านจาก Ghast เมื่อเข้า Play
- หน้าเว็บมือถืออยู่ใน desktop/src/mobile.rs และ mobile.html เปิดจากเมนู “ควบคุมผ่านเว็บ” แล้วใช้ URL และรหัสบน Wi-Fi เดียวกัน ค่าเริ่มต้นปิด รหัสใหม่ทุกครั้งที่เปิด เว็บเป็น HTTP สำหรับ LAN ยังไม่มี HTTPS หรือ relay ผ่านอินเทอร์เน็ต
- เมนูกระเป๋าแสดงช่อง/รหัสไอเทม/จำนวน คำสั่งตามรอบและโจมตีม็อบตรงเป้าตั้งค่ารายเซสชัน ตัวเลือกป้องกันอุปกรณ์พักการโจมตีเมื่อของในมือเหลือ 5 หน่วย รายได้เป็นสมุดบันทึกเหรียญด้วยมือ ตารางเวลาสั่งเริ่ม/หยุดทุกโปรไฟล์ขณะเปิดแอป หน้าอัปเดตลิงก์ไป Releases
- ธีมบันทึกสีพื้น สีเน้น ฉาก และสภาพอากาศได้ ภาพตกแต่งเป็นภาพนิ่งของ DisIsCraft เอง ระบบบันทึกในหน้าต่างแสดงการเปลี่ยนสถานะล่าสุด
- ผลทดสอบก่อน checkpoint: HTTP loopback ยืนยันหน้าเว็บ รหัสผิด 401 รหัสถูกดูรายการได้ สั่งเริ่ม/หยุดถึงคิว และปิดพอร์ตได้; Minecraft mock ตรวจ handshake 779, Login Hello และเหตุผลปฏิเสธผ่าน ยังไม่ได้ยืนยันว่ามือถือจริงเข้าผ่านไฟร์วอลล์ได้ หรือทดสอบ Play กระเป๋า โจมตี และค่าพลังบนเซิร์ฟเวอร์จริง
- งานถัดไป: ทดสอบมือถือจริงบน Wi-Fi และบอทบนเซิร์ฟเวอร์ offline ที่อนุญาต ตรวจการคืนโปรไฟล์/ธีมหลังปิดเปิด ทดสอบตารางเวลาและวัด RAM หลายบอท ยังขาด ViaProxy lifecycle, ระบบสิทธิ์บัญชี, Microsoft login, การอัปเดต native อัตโนมัติ และรายละเอียดรายได้จากปลั๊กอินเซิร์ฟเวอร์ รูปอ้างอิงไม่ได้แสดงการทำงานภายในเมนูเหล่านี้
- ยืนยัน checkpoint ล่าสุด: เปิด EXE บน Windows จริงผ่าน core 3/3, desktop 2/2, npm build ผ่าน ณ จุดนี้

## จุดรับงานต่อ — การควบคุมและประสิทธิภาพหลังเทียบ TrafficerMC

เทียบรายการฟีเจอร์กับ https://github.com/TrafficerMC-Development/TrafficerMC และทำบน egui/Ghast สำหรับ 26.4.1 เพิ่มหน้าควบคุมรายบอท เดิน 4 ทิศ กระโดด เลือก hotbar ใช้ของในมือ ชุดคำสั่งตามลำดับสูงสุด 32 ขั้นตอน ตรวจทุกบรรทัดก่อนเริ่ม สั่งหยุดได้ หน้า inventory อ่านช่องหน้าต่างปัจจุบันและส่งคลิกซ้าย/ขวาได้ เพิ่มสร้างชื่อและต่อใหม่เมื่อหลุดแบบ opt-in สูงสุด 3 ครั้งหลัง 5/10/20 วินาที แยกเมนูเป็นหมวด ใช้เมนูย่อเมื่อหน้าต่างแคบ แอนิเมชันเปลี่ยนหน้า 280 ms ขอวาดห่าง 33 ms เฉพาะช่วงเปลี่ยนหน้า ปิดได้ในหน้าตกแต่งธีม

ผลจริง Windows: EXE 13709312 ไบต์ หน้าต่างตอบสนอง รอบวัด idle ที่เริ่มแบบ hidden ไม่มีบอท เวลา 5.004 วินาที CPU time เพิ่ม 0 ms ตามตัวนับ Windows, working set 123.7 MiB เป็นการวัดหนึ่งรอบ ไม่ใช่ผลขณะเล่นเกมจริง ผลทดสอบ core 3/3 และ desktop 3/3 (รวม parser ชุดคำสั่ง, Minecraft mock และ HTTP loopback) npm build ผ่าน งานต่อ: ใช้เซิร์ฟเวอร์ทดสอบจริงตรวจคำสั่งเคลื่อนไหว ของในมือ การคลิกในกระเป๋า และการ reconnect ทั้งหมด รวมถึงวัด CPU/GPU และ RAM ตอนเปิดหลายบอท ฟีเจอร์ไม่ได้เทียบเท่า TrafficerMC ทั้งชุด
หลายเวอร์ชัน: เลือก Auto/1.21.11 (774)/26.4 (778)/26.4.1 (779) ต่อโปรไฟล์ บันทึกโหมดข้ามเปิดแอป โปรไฟล์เก่าใช้ Auto ตัวเชื่อมต่อ 774 ยืนยัน schema Login/Configuration/Play ของ minecraft-data รับ zlib, configuration, teleport และ keep-alive ยังไม่มีเครื่องมือในเกมสำหรับ 774 ผลจำลอง: Auto สลับ wire handshake 779 → 774 เมื่ออ่านข้อความปฏิเสธตามรายงาน AmoryCraft และ mock 774 รับ compressed login/config/play/keep-alive ผ่าน Core 3/3, desktop 6/6 และ npm build ผ่าน ยังไม่ได้ล็อกอินเข้า AmoryCraft จริงด้วยรุ่นนี้
ข้อความจริงจากผู้ใช้ “You are logging in too fast, try again later.” ระบุการจำกัดความถี่ ไม่ได้ยืนยันการแบน แอปเว้น 3 วินาทีระหว่างเริ่มเชื่อมต่อปลายทางเดียวกัน รวมการเปลี่ยนเวอร์ชัน Auto เมื่อได้รับข้อความนี้แอปพักปลายทางนั้น 60 วินาทีในโปรเซสและยกเลิก reconnect ของเซสชันที่ได้รับแจ้ง 60 วินาทีเป็นค่าของแอป ผล mock/core 3/3, desktop 7/7 และ npm build ผ่าน ไม่ได้ทดสอบล็อกอินจริงหลังแก้ EXE หลักใหม่ในเครื่อง ส่วน alias DisIsCraft-Offline.exe ในเครื่องยังถูกเปิดอยู่ จัดเก็บไฟล์รุ่นใหม่ทั้งสองชื่อบน Git

## ออกแบบ UX/UI ใหม่ (Obsidian Emerald & Amethyst)

- ปรับโฉมหน้าต่างหลัก egui (`desktop/src/theme.rs`, `main.rs`, `session.rs`, `operations.rs`), หน้าควบคุมผ่านเว็บ (`desktop/src/mobile.html`) และสไตล์ฝั่งเว็บ (`src/style.css`) ด้วยโทนสีหลัก Obsidian Emerald (`#0B0E17` / `#22E6A8`) คู่สีม่วง Amethyst (`#9D7CFF`) พร้อมชุดธีมสำเร็จรูป 4 แบบ (`Obsidian Emerald`, `Cyber Amethyst`, `Solar Amber`, `Sakura Twilight`) และการคำนวณสีพื้นผิว/ขอบ/คอนทราสต์ตามสีที่ผู้ใช้เลือก
- ปรับปรุง UX: แถบนำทางด้านข้างพร้อมโลโก้เวกเตอร์ สถานะรวมบอท และตัวนับรายการ; หน้าภาพรวมมีแบนเนอร์สกายไลน์ การ์ดสรุป 4 ช่อง คู่มือเริ่มต้น 3 ขั้นตอนสำหรับหน้าว่าง และการ์ดรายบอทพร้อมป้าย HP/อาหาร/XYZ และปุ่มกระโดดไปหน้าควบคุม; หน้าเพิ่มบอทแบ่ง 2 คอลัมน์พร้อมปุ่มเลือกเซิร์ฟเวอร์ที่มีอยู่และผลตรวจสถานะ; หน้าควบคุมบอทเป็น D-Pad + Hotbar 1–9 + ตัวอย่างชุดคำสั่ง; หน้ากระเป๋าแสดงตารางช่องไอเทมที่คลิกเลือกได้; ตารางเวลามีตัวเลือกเวลาด่วนและหน้าบันทึกรายได้มียอดรวมและปุ่มลบรายรายการ
- ผลจริง Windows: บิลด์ release (`desktop/Cargo.toml`) ผ่านไร้ warning อัปเดต `DisIsCraft.exe` และ `DisIsCraft-Offline.exe` (17251840 ไบต์) ทดสอบเปิดหน้าต่าง `DisIsCraft.exe` จริงตอบสนองปกติ (`Responding=True`, Title `DisIsCraft`)
- ผลทดสอบหลังแก้โค้ดครั้งสุดท้าย: core 3/3, desktop 7/7 (mock/loopback) และ `npm.cmd run build` ผ่าน ยังไม่ได้ทดสอบเชื่อมต่อเซิร์ฟเวอร์ Minecraft จริงหรือเปิดหน้าต่างดูผ่านมือถือจริงในรอบนี้

## หน้ากระเป๋าแบบ Minecraft ที่เลือกบอทและย้ายช่อง/ซิงค์จำนวนตรง

- เพิ่ม [desktop/src/inventory_ui.rs](file:///D:/DisIsCraft/desktop/src/inventory_ui.rs) และปุ่มเลือกบอทในหน้า `กระเป๋า` ([desktop/src/main.rs](file:///D:/DisIsCraft/desktop/src/main.rs)) รวมถึงปุ่มลัด `กระเป๋า` ในแถวบอทออนไลน์
- แสดงโครงกระเป๋าผู้เล่นแบบ Minecraft จริง (เกราะ 4 ช่อง, มือซ้าย/Off-hand, ช่องคราฟต์ 2×2 + ผลลัพธ์, ช่องเก็บของ 3×9 และ Hotbar 1–9 พร้อมตัวเลขสลับช่องถือ) และหน้าต่าง Container ที่เปิดอยู่ (Chest, Crafting, Furnace, Hopper, Generic3x3, Crafter ฯลฯ)
- รองรับการคลิกซ้าย (หยิบ/วางทั้งกอง), คลิกขวา (แบ่งครึ่ง/วาง 1 ชิ้น), Shift+คลิก (QuickMove ย้ายด่วน), ลากข้ามช่อง (หยิบแล้ววางตามลำดับ tick), ทิ้งของนอกหน้าต่าง, ภาพไอเทมติดเมาส์ และแถบความทนทาน
- ปรับ `Driver` ใน [desktop/src/control.rs](file:///D:/DisIsCraft/desktop/src/control.rs) ให้เปิด inventory (`open_inventory()`) และรอ tick ถัดไปอัตโนมัติเมื่อ `Pending`/`SameTick`/`Resyncing` เพื่อให้คำสั่งคลิกและย้ายช่องส่งถึงเซิร์ฟเวอร์และซิงค์จำนวนจาก `ghast-inventory` ตรงกัน
- ผลจริง Windows: บิลด์ release (`desktop/Cargo.toml`) ผ่านไร้ warning อัปเดต `DisIsCraft.exe` และ `DisIsCraft-Offline.exe` (`17315328` ไบต์) และเปิดหน้าต่าง `DisIsCraft.exe` จริงตอบสนองปกติ (`Responding=True`, Title `DisIsCraft`)
- ผลทดสอบหลังแก้โค้ด: `core` 3/3, `desktop` 8/8 (รวมเทสต์จำลองแบ่งครึ่งและย้ายจำนวน 32 ชิ้นบน `Inventory::new(Version::V26_4)`), `npm.cmd run build` ผ่าน ยังไม่ได้ทดสอบย้ายของบนเซิร์ฟเวอร์ Minecraft จริงในรอบนี้

## โฉมใหม่ Neon Prism Command Hub พร้อมอนิเมชันเคลื่อนไหวรอบทิศทาง

- เปลี่ยนโครงสร้าง UI ใหม่ทั้งหมด ([desktop/src/main.rs](file:///D:/DisIsCraft/desktop/src/main.rs), [desktop/src/theme.rs](file:///D:/DisIsCraft/desktop/src/theme.rs)) จากแถบข้างเดิมเป็น **Floating Glass Top Command Bar + 4 Hub Tabs** (`ศูนย์บัญชาการ`, `กระเป๋า & ควบคุม`, `อัตโนมัติ & รายได้`, `สตูดิโอ & ระบบ`) พร้อมแถบ pill ย่อย, ปุ่ม `สลับธีม` ทันที และแถบ Toast แจ้งเตือนมุมขวาล่าง
- เพิ่มอนิเมชันเคลื่อนไหวเมื่อเปิด `motion` (หยุดอัตโนมัติเมื่อย่อหน้าต่าง): พื้นหลังออโรร่า + จุดเมทริกซ์เคลื่อนที่, โลโก้ Isometric Prism ลอยตัวและเปลี่ยนเฉดสี, วงแหวน KPI 4 ช่องที่มีการไล่ระดับแบบ smooth, ไฟโซนาร์กระพริบที่จุดสถานะออนไลน์, แบนเนอร์สกายไลน์ที่ดวงดาวกระพริบ ลำแสง Beacon เคลื่อนไหว พลุปีใหม่แตกตัว และอนุภาคหิมะ/ฝน/แดด/ใบไม้ร่วง/กลีบซากุระเคลื่อนที่จริง รวมถึงเส้นเลเซอร์ + slide-in เมื่อสลับหน้า และแสงกระพริบที่ช่อง Hotbar ที่ถืออยู่ ([desktop/src/inventory_ui.rs](file:///D:/DisIsCraft/desktop/src/inventory_ui.rs), [desktop/src/session.rs](file:///D:/DisIsCraft/desktop/src/session.rs))
- อัปเกรดอนิเมชัน CSS บน [desktop/src/mobile.html](file:///D:/DisIsCraft/desktop/src/mobile.html) และ [src/style.css](file:///D:/DisIsCraft/src/style.css) (พื้นหลังออโรร่าเคลื่อนที่, การ์ด glassmorphism fade-up, จุดสถานะออนไลน์แบบ pulse ring)
- ผลจริง Windows: บิลด์ release (`desktop/Cargo.toml`) ผ่านไร้ warning อัปเดต `DisIsCraft.exe` และ `DisIsCraft-Offline.exe` (`17312256` ไบต์) และทดสอบเปิดหน้าต่าง `DisIsCraft.exe` จริงตอบสนองปกติ (`Responding=True`, Title `DisIsCraft`)
- ผลทดสอบหลังแก้โค้ดครั้งสุดท้าย: `core` 3/3, `desktop` 8/8, `npm.cmd run build` ผ่าน ยังไม่ได้ทดสอบเชื่อมต่อเซิร์ฟเวอร์ Minecraft จริงหรือวัด CPU/GPU ขณะแสดงอนิเมชันต่อเนื่องบนเครื่องผู้ใช้

## โฉมใหม่แนว Festive & Illustrated Command UI ตามภาพตัวอย่าง

- ออกแบบแถบข้างแบบย่อ/ขยายได้ (`<` / `>`) ใน [desktop/src/main.rs](file:///D:/DisIsCraft/desktop/src/main.rs) พร้อมมาสคอต `DisIsCraft` (`brand_mascot` สวมหมวกซานต้า/มงกุฎ/คริสตัลตามธีม), ไอคอนเวกเตอร์ครบทุกเมนู (`draw_icon`), กรอบไฮไลต์สีทอง และกล่องสถานะด้านล่าง (หลอดแคนดี้เคน/สีเน้น, ตัวนับเวลา `เปิดมาแล้ว HH:MM:SS`, เวอร์ชัน)
- เพิ่มการตกแต่งรอบโปรแกรม ([desktop/src/theme.rs](file:///D:/DisIsCraft/desktop/src/theme.rs)): สายไฟประดับกระพริบด้านบน, ดวงจันทร์, ซานต้าเลื่อนหิมะ+กวางเรนเดียร์เคลื่อนที่, พลุปีใหม่, คลื่นทะเล Sunset City, แสงนีออน Walking Street, หมู่บ้านหิมะด้านล่างพร้อมบ้านมีควันปล่องไฟ + รถไฟของขวัญวิ่งผ่าน + ต้นคริสต์มาสกระพริบ, หิมะเกาะขอบบนของการ์ด KPI/เซิร์ฟเวอร์ (`paint_card_snow_cap`) และอนุภาคสภาพอากาศลอยทั่วหน้าต่าง
- ปรับแถวบอทใน [desktop/src/session.rs](file:///D:/DisIsCraft/desktop/src/session.rs) เป็นตารางพร้อมหัวตัวละครพิกเซลเฉพาะชื่อ (`bot_avatar` ใส่หมวกซานต้าในธีมคริสต์มาส), ป้ายสถานะ, แถบพลังเลือด/อาหาร, พิกัด และปุ่มควบคุมรายตัว
- ปรับหน้า `ตกแต่งธีม` ให้แสดงการ์ดภาพประกอบขนาดใหญ่เลือกธีมพิเศษ (`ไม่ใช้`, `คริสต์มาส`, `ปีใหม่`, `Sunset City`, `Walking Street`) และสภาพอากาศ 6 แบบพร้อมเครื่องหมายถูก
- ผลจริง Windows: บิลด์ release (`desktop/Cargo.toml`) ผ่านไร้ warning อัปเดต `DisIsCraft.exe` และ `DisIsCraft-Offline.exe` (`17371648` ไบต์) และทดสอบเปิดหน้าต่าง `DisIsCraft.exe` จริงตอบสนองปกติ (`Responding=True`, Title `DisIsCraft`)
- ผลทดสอบหลังแก้โค้ดครั้งสุดท้าย: `core` 3/3, `desktop` 8/8, `npm.cmd run build` ผ่าน ยังไม่ได้ทดสอบเชื่อมต่อเซิร์ฟเวอร์ Minecraft จริงในรอบนี้

## ส่งแชต, `/login`, และเผยแพร่

- เพิ่มระบบรับ-ส่งแชตและคำสั่ง `/login` สำหรับทั้ง 26.2–26.4.1 (`ghast-client` `Interests::CHAT` + `ctx.chat`) และ 1.21.11 (`legacy.rs` `0x06` `chat_command`, `0x08` `chat_message`, `0x77` `system_chat`, `0x21` `profileless_chat`) พร้อมช่องกรอก `/login` อัตโนมัติเมื่อเข้าเกม, ช่องแชตสด และส่งข้อความถึงทุกบอทที่ออนไลน์
- ผลทดสอบ: `core` 3/3, `desktop` 8/8 (รวมเทสต์ `legacy::tests::offline_774_compressed_login_configuration_and_play` ส่ง `/login pass` และ `hello world` หลังรับ `system_chat`), `npm.cmd run build` ผ่าน และเปิด `DisIsCraft.exe` บน Windows ตอบสนองปกติ

## โลโก้และไอคอน EXE ใหม่ (2026-12-29)

- สร้างโลโก้ต้นฉบับตัว D แบบ voxel สีเขียวมรกต/ทอง พื้นโปร่งใสที่ assets/logo.png และชุดไอคอนหลายขนาดใน src-tauri/icons ใช้ assets/Generate-Icons.ps1 สร้างซ้ำ
- desktop/build.rs ฝัง ICO เป็น Windows resource และ desktop/src/main.rs ใช้ RGBA 256×256 เป็นไอคอนหน้าต่าง; Tauri และ portable ใช้ icon.ico เดียวกัน
- ผลจริง: cargo build --release --manifest-path desktop/Cargo.toml ผ่าน อัปเดต DisIsCraft.exe และ DisIsCraft-Offline.exe ขนาด 17800192 ไบต์ ตรวจดึงไอคอนจาก EXE ด้วย Windows ExtractAssociatedIcon แล้วเห็นโลโก้ใหม่ (assets/exe-icon-check.png) ยังไม่ได้ตรวจหน้าต่างหรือ taskbar ด้วยสายตา
- ผลทดสอบ: npm.cmd run build ผ่าน; core 3/3 และ desktop 8/8 ผ่านเมื่ออนุญาต local TCP หลัง sandbox ทำให้เทสต์ mock เชื่อมต่อไม่ได้ เทสต์เครือข่ายนี้เป็น mock ไม่ใช่เซิร์ฟเวอร์ Minecraft จริง
- ไม่เปลี่ยนเลขรุ่น/โปรโตคอล และไม่ได้ push, tag หรือเผยแพร่

## แดชบอร์ดแบบ 3 ธีมเทศกาล (2026-12-29)
- อ่าน HTML ตัวอย่างของผู้ใช้และถอดแบบส่วนแบบ 3: พื้นหลังไล่สีม่วง–ทอง, การ์ดขอบมน, แถบข้างมืด, สายไฟสามสี, อนุภาคและฉากเมือง/ของขวัญท้ายหน้าจอ ปุ่มเลือกปีใหม่/คริสต์มาส/ซันเซ็ตบนแดชบอร์ด ใช้ข้อมูลบอทจริงและคงคำสั่งเดิม
- ตั้งหน้าต่างเริ่มต้น 1440×900 และย้ายค่าธีมเดิมเป็นปีใหม่ครั้งเดียวโดยไม่แก้โปรไฟล์บอท หลังจากนั้นบันทึกธีมที่ผู้ใช้เลือกตามเดิม การวาดเป็น native egui ดัดแปลงจาก HTML ไม่ใช่การฝังหน้า mock
- ผลจริง: release build ผ่าน อัปเดต DisIsCraft.exe และ DisIsCraft-Offline.exe; npm.cmd run build ผ่าน; core 3/3 และ desktop 8/8 ผ่าน (การเชื่อมต่อในเทสต์เป็น mock) ยังไม่ได้ตรวจภาพหน้าต่างจริงหรือเชื่อมต่อ Minecraft จริงรอบนี้
- ไม่เปลี่ยนเลขรุ่น/โปรโตคอล ไม่ push/tag/เผยแพร่

## เลือกบอทแบบ dropdown และควบคุมการเก็บแชต (2026-12-29)
- หน้าควบคุมเลือกเซิร์ฟเวอร์/บอทแยก dropdown เลือกทั้งหมดในเซิร์ฟเวอร์ที่กรองได้ แสดงแผงรายตัวเมื่อเลือกหนึ่งตัว กลุ่มใช้ปุ่มร่วมเริ่ม/หยุด ส่งแชต เคลื่อนไหวและใช้ไอเทม พร้อมจำนวนส่งคำสั่งสำเร็จ
- เปิดกระเป๋าจากหน้าควบคุม ใช้ dropdown เลือกบอทตัวเดียวพร้อมปุ่มกลับ รองรับคลิกซ้าย/ขวาบนช่องไอเทมด้วยระบบเดิม (26.2–26.4.1; 1.21.11 ยังไม่รองรับกระเป๋า/การเคลื่อนไหว)
- เอาหน้ารายได้และเมนูออก เก็บข้อมูลรายได้เก่าใน storage เพื่อไม่ทำลายข้อมูลเดิม แต่ไม่มี UI รายได้
- แชตตั้งค่าเริ่มต้นไม่เก็บ เลือกเก็บรายบอทได้หลายตัวใน dropdown checkbox ปรับ 1–500 ข้อความต่อตัว บันทึกค่าข้ามเปิดแอป/reconnect ปิดแล้วล้าง log; gate ฝั่งรับหยุดส่งข้อความเข้าคิวเมื่อไม่เก็บ คิวรับจำกัด 64 ใช้ try_send ไม่บล็อกเครือข่าย ตัดข้อความที่เกิน 2048 ตัวอักษร (ยังต้องรับ/ประมวลผลแพ็กเก็ตเครือข่ายตามปกติ)
- ผลทดสอบจริง: core 3/3, desktop 10/10 รวมเทสต์ชื่อบอทซ้ำคนละเซิร์ฟเวอร์และการจำกัด/ล้างข้อความ; npm.cmd run build และ release build ผ่าน ไม่มี warning ในบิลด์สุดท้าย เทสต์เครือข่ายเป็น mock ไม่ได้ทดสอบคลิกกระเป๋าบนเซิร์ฟเวอร์จริงหรือหน้าต่าง UI จริง
- สร้าง DisIsCraft-Updated.exe และอัปเดต DisIsCraft-Offline.exe แล้ว รอปิด DisIsCraft.exe ที่กำลังทำงานก่อนแทนที่ ไม่หยุดโปรเซสอัตโนมัติเพื่อไม่ตัดบอทที่เชื่อมอยู่
- ผู้ใช้ปิดแอปแล้ว: แทนที่ DisIsCraft.exe ด้วย DisIsCraft-Updated.exe สำเร็จ ขนาด 17808384 ไบต์ ตรวจ SHA256 ตรงกัน ไม่เปิดแอปอัตโนมัติ

## เตรียม Release 0.2.0 ตามคำสั่งผู้ใช้ (2026-12-29)
- อัปเดตเวอร์ชันแอปและ lockfile ทุกชุดเป็น 0.2.0 ไม่เปลี่ยนโปรโตคอล Minecraft
- เขียน README ใหม่: วิธีใช้ dropdown/กระเป๋า/เก็บแชต, ข้อจำกัดแต่ละโปรโตคอล, แยก native จาก Tauri, วิธีบิลด์และ push tag เพื่อเผยแพร่รุ่นถัดไป
- ผลจริงหลัง bump: core 3/3, desktop 10/10, npm.cmd run build และ native release build --locked ผ่าน เครือข่ายในเทสต์เป็น mock; ยังไม่ได้ทดสอบกระเป๋าบนเซิร์ฟเวอร์จริง
- เลิกเก็บ EXE ที่รากใน Git ให้รับไฟล์บิลด์จาก Release (ไฟล์ในเครื่องยังอยู่); บิลด์ใหม่เก็บเป็น DisIsCraft-Updated.exe เพราะ DisIsCraft.exe เปิดใช้งานอยู่ ไม่หยุดบอทอัตโนมัติ
- ตรวจ GitHub พบ v0.1.0 เผยแพร่แล้วและ workflow ล่าสุดสำเร็จ เตรียม push main และ tag v0.2.0 โดยผู้ใช้อนุญาตในแชตนี้

## อัปเดต native จากในแอป (2026-12-29)
- ศึกษา updater ของ D:\DisIsCord\DisIsCord แล้วเพิ่มระบบ native Windows: ตรวจ GitHub Release เมื่อเปิด/กดตรวจเอง ดาวน์โหลดเบื้องหลัง ตรวจ SHA256 แสดง release notes และให้ยืนยันปิดบอทก่อนแทนที่ EXE/เปิดใหม่ มี backup และพยายามคืนไฟล์เดิมเมื่อแทนที่หรือเปิดใหม่ล้มเหลว
- workflow แนบ DisIsCraft.exe.sha256 คู่กับ EXE; ใช้ HTTPS/checksum ไม่ใช่ลายเซ็นแยกแบบ Tauri ไม่เปลี่ยนเลขแอปหรือโปรโตคอล
- ผลจริง: core tests 3/3, desktop tests 11/11 ผ่านนอก sandbox หลัง sandbox จำกัด mock loopback; npm.cmd run build และ native release build --locked ผ่าน สร้าง DisIsCraft-Updated.exe แล้ว ไม่แทนที่ DisIsCraft.exe ที่ผู้ใช้อาจเปิดอยู่
- ผล mock updater: parse PowerShell, ตรวจ release, ดาวน์โหลดไฟล์ถูกต้อง, ปฏิเสธ SHA256 ผิดและ URL นอก repository ผ่าน เครือข่ายในเทสต์เป็น mock ไม่ใช่ Minecraft หรือ GitHub download จริง ยังไม่ได้ทดลองวงจรติดตั้ง/เปิดใหม่หรือ UI ด้วยสายตา
- Release รุ่นเก่าที่ไม่มี checksum ยังติดตั้งในแอปไม่ได้ ต้องรับรุ่นที่มี updater ครั้งแรกด้วยการเปลี่ยน EXE เอง ไม่มี push/tag/เผยแพร่

## แจ้งเตือนรุ่นใหม่ในแอป (2026-12-29)
- ตรวจอัปเดตตอนเปิดและทุก 1 ชั่วโมง แสดงแถบแจ้งเตือนด้านบนทุกหน้าเมื่อพบรุ่นใหม่ พร้อมปุ่มดูอัปเดตที่พาไปหน้ารุ่นและอัปเดต ไม่ดาวน์โหลด/ติดตั้งหรือปิดบอทเอง
- ปุ่มไว้ภายหลังซ่อนแจ้งเตือนเฉพาะรุ่นนั้นจนปิดแอป รุ่นใหม่กว่ายังแจ้งได้ ไม่ตรวจอัตโนมัติซ้อนงานดาวน์โหลดหรือขณะรอติดตั้ง และเก็บข้อมูลรุ่นที่พบไว้เมื่อการตรวจครั้งถัดไปล้มเหลว
- ผลจริง: core 3/3 และ desktop 12/12 ผ่าน (เครือข่ายเป็น mock), npm.cmd run build และ native release build --locked ผ่าน อัปเดต DisIsCraft-Updated.exe แล้ว ไม่แทนที่ไฟล์แอปที่กำลังใช้งาน
- เทสต์การแจ้งเตือนใช้ข้อมูล release จำลอง ยืนยันการแสดง/ซ่อนรายรุ่น ยังไม่ได้ตรวจแถบแจ้งเตือนบนหน้าต่างจริงหรือรอครบชั่วโมงกับ GitHub จริง ไม่เปลี่ยนรุ่น/โปรโตคอล ไม่ push/tag/เผยแพร่

## Release 0.3.0 — updater และชื่อแพ็กเกจชัดเจน (2026-12-29)
- ผู้ใช้สั่ง push เพื่อทดสอบ พร้อมเปลี่ยนเวอร์ชันและชื่อไฟล์ให้บอก OS/วิธีติดตั้ง จึงเพิ่มเวอร์ชันแอปทุก manifest/lockfile เป็น 0.3.0 ไม่เปลี่ยนโปรโตคอล Minecraft
- เพิ่มระบบอัปเดต/แจ้งเตือน native ที่ทำไว้ในรอบก่อนเข้า Release; native EXE ใช้ชื่อ DisIsCraft-0.3.0-Windows-x64-Native-Portable.exe พร้อม .sha256; Tauri แยก Windows Setup, Linux Portable.AppImage, macOS Installer.dmg และ Update.app.tar.gz รวมถึงไฟล์ .sig ชื่อคู่กัน
- publish เปลี่ยนชื่อ assets และ URL ใน latest.json ก่อนตรวจความครบถ้วนและเผยแพร่ มีคู่มือเลือกไฟล์/วิธีติดตั้งใน Release notes; native updater ใช้ชื่อไฟล์ตามเวอร์ชันใหม่
- ผลจริงก่อน push: core 3/3, desktop 12/12, frontend build ผ่าน; เทสต์ naming/manifest 2/2 และ PowerShell updater ผ่าน เครือข่ายทดสอบเป็น mock ยังไม่ได้ยืนยันติดตั้ง/เปิดใหม่จาก Release จริง รุ่น 0.2.0 ที่บิลด์ในเครื่องใช้ชื่อ asset เก่า จึงอาจต้องเปลี่ยน EXE เองครั้งนี้
- native release build --locked รุ่น 0.3.0 ผ่าน อัปเดต DisIsCraft-Updated.exe แล้ว ไม่ปิดแอป/บอทที่ผู้ใช้กำลังใช้งาน
- Push สำเร็จ: main commit 00edb7b และ tag v0.3.0 ไป origin แล้ว GitHub Actions run 52538224337 เริ่ม native-windows และ Tauri Windows; Linux/macOS ยังเข้าคิว ณ เวลาตรวจ ยังไม่ยืนยันการเผยแพร่/ดาวน์โหลดจริง (workflow รุ่นก่อนใช้เวลารวมประมาณ 18 นาที)

## ย่อ/ขยายรายชื่อบอทรายเซิร์ฟเวอร์ (2026-12-29)
- แดชบอร์ดเพิ่มปุ่มย่อ/แสดงบอทบนหัวการ์ดแต่ละเซิร์ฟเวอร์ ย่อแล้วซ่อนรายชื่อและแถวบอท เหลือหัวเซิร์ฟเวอร์ จำนวนออนไลน์ และปุ่มเริ่ม/หยุดทั้งหมด สถานะแยกตาม address รวมพอร์ตและบันทึกข้ามเปิดแอปใน collapsed_servers
- การย่อไม่หยุดเซสชันบอท ไม่เปลี่ยนโปรโตคอลหรือเลขแอป และไม่แตะ tag v0.3.0 ที่ push แล้ว
- ผลจริง: core 3/3 และ desktop 12/12 ผ่าน (เครือข่ายเป็น mock), native release build --locked ผ่านและอัปเดต DisIsCraft-Updated.exe ไม่แทนที่แอปที่ผู้ใช้เปิดอยู่ ยังไม่ได้ตรวจปุ่มในหน้าต่างจริง ไม่ push/tag/เผยแพร่การเปลี่ยนแปลงนี้

## Windows EXE เท่านั้น — 0.3.1 (2026-12-29)
- ผู้ใช้สั่งหยุด Linux/macOS และบิลด์ Windows EXE ให้เร็ว ตัด matrix/งาน Linux/macOS ออกทั้งหมด ทั้ง build/native/publish ใช้ Windows runner ตรวจ manifest เฉพาะ windows-x86_64 ไม่ต้องรอไฟล์ DMG/AppImage
- สาเหตุ workflow v0.3.0 ไม่ผ่านจริง: macOS runner ไม่รับงาน (annotation: The job was not acquired by Runner of type hosted even after multiple attempts; capacity constraints macOS arm64) ขณะที่ Windows ทั้งสองงานและ Linux ผ่านแล้ว ทำให้ publish ถูก skip
- เพิ่มเวอร์ชันแอป/lockfiles เป็น 0.3.1 รวมปุ่มย่อ/แสดงรายชื่อบอทที่ทำไว้ อัปเดต Release notes ให้แสดงเฉพาะ Windows EXE ไม่เปลี่ยนโปรโตคอล Minecraft
- ผลจริง: core 3/3, desktop 12/12, npm.cmd run build, naming/Windows-only manifest 2/2 และ PowerShell updater ผ่าน การทดสอบเครือข่ายเป็น mock ยังไม่ได้ยืนยันติดตั้งจาก Release จริง
- native release build --locked 0.3.1 ผ่าน อัปเดต DisIsCraft-Updated.exe แล้ว เตรียม push main และ tag v0.3.1 ตามคำสั่งให้บิลด์ใหม่เฉพาะ Windows

## 1.0.0 — เหตุผลหลุด / retry / สำรองโปรไฟล์ / ทรัพยากร (2026-12-29)
- ผู้ใช้สั่งเพิ่มข้อ 1–4 และขึ้นเวอร์ชัน 1.0.0 อัปเดต app manifests/lockfiles ทุกชุด ไม่เพิ่ม/เปลี่ยน packet ID หรือโปรโตคอล Minecraft; ยังคงบิลด์ Windows EXE เท่านั้น
- แสดงหมวดและรายละเอียดเหตุผลหลุดในแถวบอทและบันทึกระบบ แยกแบน/บัญชีผิด/whitelist/รุ่นไม่ตรง/throttle/เซิร์ฟเวอร์เต็ม/เครือข่าย ข้อความที่ไม่รู้จักหยุดลองและแจ้งว่าไม่ทราบสาเหตุ ซ่อนรหัสผ่านที่ตั้งไว้จากรายละเอียดเหตุผล
- ต่อใหม่รายบอท: exponential backoff 5–160 วินาที + jitter 0–3 วินาที สูงสุด 6 ครั้ง รีเซ็ตงบ retry หลังออนไลน์ต่อเนื่อง 60 วินาที หยุดเมื่อเหตุผลไม่ควรลองซ้ำ ยกเลิกเวลารอด้วยปุ่มหยุด จำค่าต่อใหม่ข้ามเปิดแอป
- สำรอง/นำเข้า JSON ผ่าน native file dialog ในเมนูสำรอง/ดูแลโปรแกรม ใช้ schema=1 ตรวจทั้งไฟล์ก่อนนำเข้า จำกัด 5 MiB / 1000 โปรไฟล์ preview จำนวนเพิ่ม/ซ้ำก่อนยืนยัน ข้ามโปรไฟล์เดิม ไม่เชื่อมต่อเอง; รวมรหัสผ่านเฉพาะเมื่อเลือก opt-in (ไฟล์ไม่เข้ารหัส) บันทึกแบบ temporary+rename
- แถบข้างแสดง RAM working set และ CPU ของโปรเซสจริงผ่าน Win32 APIs อัปเดตทุก 2 วินาที CPU normalize ตาม logical processors ทั้งหมด รวมจำนวนออนไลน์/ทั้งหมดตามเดิม
- ผู้ใช้ส่ง log v0.3.1: gh Not Found HTTP404 ในขั้น publish จึงเปลี่ยน pipeline ให้ส่ง Release ID จาก tauri-action ไปใช้ GitHub API โดยตรงกับ draft/asset IDs แทนการ resolve tag และตรวจ checksum/manifest ก่อนเผยแพร่; ไม่มีการดึง credential ส่วนตัวมาใช้ การอ่าน log ผ่าน git credential ถูก auto-review ปฏิเสธและไม่ได้ดำเนินการ ผู้ใช้ให้ข้อความ error แทนแล้ว
- ผลจริง: core 3/3, desktop 21/21 (รวมอ่านค่า process memory/CPU บน Windows จริงและเขียน/แทนที่ไฟล์สำรองจริง), npm.cmd run build และ native release build --locked 1.0.0 ผ่าน; updater PowerShell ผ่าน; publish/naming mock 5/5 ผ่าน รวม draft ID, checksum ผิด, เปลี่ยนชื่อ assets/URL และ rerun หลังชื่อถูกเปลี่ยนแล้ว
- การเชื่อมต่อ Minecraft/GitHub ในเทสต์เป็น mock ไม่ใช่เซิร์ฟเวอร์จริง ยังไม่ได้กด native file dialog/ตรวจ UI ด้วยสายตาหรือทดสอบติดตั้งจาก Release จริง อัปเดต DisIsCraft-Updated.exe แล้ว ไม่ปิดหรือแทนที่แอปที่ผู้ใช้ใช้อยู่
- ขั้น commit/tag/push v1.0.0 ถูก auto-review ปฏิเสธก่อนรัน เพราะคำสั่งล่าสุดอนุญาต implementation/version bump แต่ยังไม่ถือเป็นการอนุญาตเผยแพร่รุ่นใหม่ จึงยังไม่ commit/tag/push รอผู้ใช้ยืนยันเผยแพร่; งานเพิ่มฟีเจอร์/ทดสอบ/ไฟล์ EXE ในเครื่องเสร็จแล้ว
- ผู้ใช้ยืนยันชัดเจนแล้วว่า “ทำเลย push/tag” อนุญาต commit/push main และสร้าง tag v1.0.0 เพื่อเผยแพร่ผ่าน Windows-only workflow
- GitHub Actions v1.0.0 run 52551261113: งาน `build` และ `native-windows` สำเร็จ งาน `publish` ล้มที่ `Publish Windows release by ID` (job 162597835741) ด้วย exit code 1 ข้อความ Node.js 20 เป็น warning แยกจาก failure ยังไม่เห็นข้อความต้นเหตุใน step log จึงยังไม่สรุปสาเหตุหรือแก้ workflow โดยเดา
- ผู้ใช้ส่ง log ยืนยันว่า verifier ปฏิเสธคีย์ platform เพิ่มเติมของ Tauri โดย upstream สร้างทั้ง `windows-x86_64` และ `windows-x86_64-nsis` สำหรับ NSIS ตัวเดิม แก้ verifier ให้รับทั้งสองคีย์ ตรวจ URL และไฟล์ Setup/.sig ทุก entry และเพิ่มทั้งสองคีย์ใน publish mock รวมกรณี draft ที่เปลี่ยนชื่อ assets แล้ว ผล mock 5/5, core 3/3 และ npm.cmd run build ผ่าน ยังไม่ได้ทดสอบ workflow ที่แก้บน GitHub เพราะ tag v1.0.0 ชี้ commit เดิม
- เตรียม v1.0.1 ตามที่ผู้ใช้ยืนยันให้ push/tag แก้ขั้นเผยแพร่ Windows NSIS อัปเดตเวอร์ชันแอปและ lockfiles เทสต์ core 3/3, desktop 21/21 (เครือข่าย mock), publish mock 5/5 และ npm.cmd run build ผ่าน

## 1.0.2 — อัปเดต native โดยไม่ตั้ง signing key
- ยืนยัน Release v1.0.1 จริงมี native EXE และ SHA256 ชื่อระบุรุ่น แต่ไม่มีชื่อ DisIsCraft.exe ที่ตัวอัปเดตเก่าร้องขอ ลบ BOM จากสคริปต์ PowerShell และตัด BOM ก่อนส่งคำสั่งไปยัง PowerShell
- อ้างอิงแนวทาง DisIsCord: ตัวอัปเดตอ่าน GitHub Release สาธารณะและตรวจ SHA256 งานเผยแพร่ Windows native ใช้ token อัตโนมัติจาก GitHub Actions แนบ EXE และ SHA256 ทั้งชื่อระบุรุ่นและชื่อเดิมสำหรับตัวอัปเดตเก่า ไม่ต้องใช้ Tauri signing secrets ใน workflow นี้
- ผลจริง: ดาวน์โหลด EXE v1.0.1 ขนาด 18049024 ไบต์จาก GitHub ด้วยสคริปต์ที่แก้แล้วและตรวจ SHA256 ผ่าน ไม่ได้รัน EXE ที่ดาวน์โหลด บิลด์ 1.0.2 ผ่านและคัดลอกเป็น DisIsCraft-Updated.exe
- ผลทดสอบ: core 3/3, desktop 22/22, npm.cmd run build, PowerShell updater mock ผ่าน ยังไม่ได้รัน workflow ใหม่บน GitHub หรือทดสอบการแทน EXE ผ่านหน้าต่างจริง ไม่มีการ push/tag รุ่นนี้
- รองรับผู้ใช้ตั้งชื่อ EXE เอง ใช้ path ของโปรเซสที่กำลังเปิดตามเดิม ปรับ installer ให้ใช้ path แบบ literal ตอนตรวจ SHA256/แทนที่/คืนไฟล์ และส่งชื่อเดิมให้ตัวเปิดแอป เทสต์ Windows PowerShell เขียนทับไฟล์ทดสอบที่ชื่อมีช่องว่าง วงเล็บเหลี่ยม และอักษรไทยจริง แล้วตรวจ path สำหรับเปิดใหม่ด้วย mock launcher ผ่าน Core 3/3 (mock loopback) และ npm.cmd run build ผ่าน
- บิลด์ native release 1.0.2 หลังแก้ชื่อไฟล์ผ่าน อัปเดต DisIsCraft-Updated.exe ในเครื่องแล้ว ยังไม่ได้เปิดใหม่ผ่าน updater จริงหรือ push/tag
- ถอดระบบ signing/อัปเดต Tauri ที่เลิกใช้งาน: ลบปลั๊กอิน updater/process และ UI อัปเดตเก่า ล้าง capabilities/schema และ lockfiles ลบสคริปต์เผยแพร่ latest.json ของ workflow เดิม ตัวอัปเดต Windows native และ SHA256 ใช้ได้ตามเดิม งานเผยแพร่ใช้ token อัตโนมัติของ GitHub Actions
- ผลจริง: core 3/3 (mock TCP), npm.cmd run build, native release build และสคริปต์ updater แบบ mock ผ่าน
- cargo check --offline --manifest-path src-tauri/Cargo.toml ผ่านและสร้าง schemas ใหม่ ตรวจแล้วไม่มี updater/process permissions เก่า ไม่มี push/tag

## เปิดทางเผยแพร่ Release จากหน้า Actions
- เพิ่ม checkbox Publish a Windows Release from main ใน Run workflow ค่าเริ่มต้นปิดและได้ artifact เท่านั้น เมื่อเปิดใช้ต้องเลือก main และใช้เลขรุ่นจาก desktop/Cargo.toml หาก tag มีอยู่แล้วให้หยุดก่อนบิลด์
- งาน publish ตรวจ SHA256 ก่อนสร้าง tag ที่ commit ของ run ผ่าน GitHub API แบบสร้างใหม่เท่านั้น จากนั้นเผยแพร่ Windows EXE และ checksum ผ่าน token อัตโนมัติ เส้นทาง push tag เดิมยังใช้ได้
- ผล mock PowerShell ผ่านสำหรับ build-only, tag ซ้ำ, สาขาผิด, เลข tag ไม่ตรง, checksum เสีย, สร้าง tag ชน, publish จาก commit ที่บิลด์ และ publish จาก push tag; core 3/3 (mock loopback) และ npm.cmd run build ผ่าน ยังไม่ได้ push workflow หรือสั่งเผยแพร่จริง

## Release 1.1.0 สำหรับลองอัปเดตจาก 1.0.2
- ผู้ใช้สั่งออก 1.1.0 เพื่อทดสอบอัปเดตในแอป เพิ่มเลขเวอร์ชันใน manifest/lockfiles รวมตัวเลือก Run workflow สำหรับเผยแพร่ Windows Release ไม่เปลี่ยนเลขโปรโตคอล Minecraft
- ยืนยัน GitHub Release v1.0.2 มี Windows EXE และ SHA256 ทั้งชื่อปัจจุบันและชื่อเดิม ผลทดสอบ 1.1.0 ก่อน push: core 3/3, desktop 22/22, npm.cmd run build และ PowerShell updater mock ผ่าน
