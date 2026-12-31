# DisIsCraft • Windows x64 และเว็บ LAN

ฐาน main / v2.1.0 `509c3d1ae1ce0a0363660c8546d3b0c3ccc650b2` → `improvement/v2.2` ชื่อ branch ไม่เปลี่ยนเลขแอปหรือ protocol
[ ] ยังไม่เริ่ม · [~] อยู่ระหว่างทำ/รอหลักฐาน · [x] ตรวจผ่านตามขอบเขต ทำ P0 → P1 → P2 → P3 → P4 ตามลำดับ ตัวเลขย่อยเรียงตาม dependency
คำสั่งล่าสุดยกเลิกการ push ต่อจาก ba9586b ห้าม push/tag/publish จนกว่าสั่งใหม่ งานต่อจากนี้ local เท่านั้น
คำสั่งก่อนหน้านี้ให้ push และใช้ของล่าสุด จึงรวมเฉพาะชุด LAN เดิมที่เกี่ยวข้องเป็น commit ฐานแยกบน feature branch ใช้ git status และ git log ปัจจุบันเป็นหลัก
ก่อนเริ่มมี diff ของเจ้าของใน .gitignore, PROGRESS.md (ท้าย), README.md (LAN), desktop/src/{mobile.html,mobile.rs,mobile/{frame.rs,mobile.js,panel.rs,tests.rs},operations.rs,pages.rs,profiles.rs,session.rs} ครอบคลุม LAN หลายแท็บโดยไม่อนุมัติและ draft แยกจอ ห้าม stage ทั้งไฟล์ ตรวจ staged patch กับ HEAD และ working tree แยกกัน ภาพต้นฉบับ local อยู่ .git/disiscraft/original บนเครื่องนี้เท่านั้น
ย้อนงานโดยตรวจ dependency แล้วเสนอ git revert <hash> ไม่ reset หรือแก้ประวัติ ห้าม push, tag, เผยแพร่หรือ bump รุ่น

## P0 • เริ่มต่อได้
- [x] 0.1 ตรวจประวัติ เอกสาร โครงสร้าง baseline และ dirty files แยก branch
- [x] 0.2 วาง checklist, checkpoint, AGENTS และตรวจ staged diff/commit
- [x] 0.3 เก็บ baseline Windows ของ working tree แยกจากรายงาน Debian

## P1 • ความปลอดภัยและบั๊ก
- [x] 1.1 แยก auth จาก chat ปิดบัง manual, auto, echo, log, diagnostics และ LAN ทดสอบ retention
- [x] 1.2 legacy TCP อ่านต่อหลัง cancel ทดสอบ split header/body ขณะเขียน และขอบเขตเฟรม
- [x] 1.3 restart เก็บ preference แยก stop, reconnect race, terminal, cooldown และ retry limit
- [x] 1.4 layout ทุกหน้า 360/480/810/1440 points เน้น Control, Inventory, Automation, Connect, LAN, Maintenance ตรวจ Windows และเว็บ
- [x] 1.5a ขอบเขตล่าสุดแทนที่ 4508293 ใช้ URL เดียวพอร์ตเดียว ไม่จับคู่ ไม่กำหนดสิทธิ์รายคนหรือรายแท็บ ตรวจ Host/Origin, private bind, replay, input/rate/queue และตัดทุกแท็บเมื่อปิด
- [x] 1.5b ให้ส่งออกรหัส เปิดปิดเว็บ และติดตั้งอัปเดตเฉพาะเครื่องหลัก แยก UI ต่อแท็บ รักษา shared bots
- [x] 1.5c ตรวจพร้อมกันหลาย browser สั่งบอท พอร์ต 1–65535 พอร์ตชน ปิดและเปิดใหม่ ต้อง local commit แยก
- [x] 1.6a updater ตรวจ SHA256 และลายเซ็นกับ trusted public key แจ้งวิธีตั้งค่า owner ไม่สร้าง key
- [~] 1.6b รักษา confirmation, rollback และตรวจแอปใหม่พร้อมก่อนทิ้ง backup

## P2 • โครงสร้างและประสิทธิภาพ
- [ ] 2.1 แยก BotState, lifecycle enum, SessionManager, event API ออกจาก egui และข้อความแสดงผล
- [ ] 2.2 ย้าย reconnect, auto-login, AutomationScheduler ออกจาก UI loop และ graceful shutdown ใน desktop
- [ ] 2.3 CommandQueue จำกัด chat/action และ rate, backpressure และ feedback
- [ ] 2.4 แยก InventoryService, inventory_ui, session และ ProfileRepository ให้เหมาะสม รักษาข้อมูลและ migration ย้อนกลับได้
- [ ] 2.5 ตรวจ Windows dialogs, font, metrics, updater, สถานะ React/Tauri และ regression เดิมทุกโหมด

## P3 • Pine UI
- [ ] 3.1 เก็บภาพก่อนแก้ วาง tokens, navy/mint, ลด motion, contrast WCAG ≥4.5 presets และ RGB 135
- [ ] 3.2 ฟอนต์ไทยพร้อม license ทั้งสองจอ scaling 100/125/150/200%
- [ ] 3.3 dashboard แบบตาราง ค้นหา/กรอง multi-select คำสั่งกลุ่มและรายละเอียด HP/food/connection/uptime/reason
- [ ] 3.4 Control จัดกลุ่ม states และ queued/sent/confirmed, inventory คงรูปแบบ feedback ตามเซิร์ฟเวอร์
- [ ] 3.5 มือถือ touch 44pt, action sheet, keyboard/drag/shift/แนวตั้ง ประเมิน DOM
- [ ] 3.6 ภาพหลังแก้เทียบก่อน Windows และ Playwright LAN 360/480/810/1440 มืด/สว่าง ไทย และ DPI

## P4 • หลักฐานก่อนแจก
- [ ] 4.1 ทดสอบ failure/limits/races, fmt, clippy, locked check/test/build, npm และ Windows x64 CI PR/main
- [ ] 4.2 ตรวจ audit/deny, lockfiles, licenses dependencies/assets เสนอ MIT/Apache-2.0 รอเจ้าของเลือก
- [ ] 4.3 benchmark workload เดียว 0/1/5/10 บอท เปิด/ย่อ RSS CPU latency network memory growth (mock ที่ควบคุมเอง)
- [ ] 4.4 ตรวจ Windows workflow, checksum, ดาวน์โหลดไม่ฝัง token ทดสอบอัปเดตข้ามสองรุ่นและ rollback แยกจำลอง/จริง
- [ ] 4.5 README, PROGRESS, WORK_PLAN, CHANGELOG สรุปไฟล์ hashes tests screenshots benchmark ข้อจำกัดและสิ่งค้าง

## บันทึกการทดสอบและจุดเริ่มต่อ (hash คือ HEAD ตอนบันทึก)
- `509c3d1` Phase 0 · เตรียม branch และ checkpoint — ตรวจ HEAD/README/AGENTS/โครงสร้าง พบงานเดิม LAN 13 ไฟล์ จึงแยก stage เป็น hunk · git status, git log และ git diff --stat ตรง baseline และ index ว่าง · ต่อไป ตรวจ diff เอกสารและรัน baseline Windows
- `509c3d1` Phase 0 · checkpoint พร้อมใช้ — เพิ่ม AGENTS, WORK_PLAN และ CURRENT CHECKPOINT ก่อนประวัติเดิม · git diff --cached --check ผ่าน PROGRESS เพิ่มด้านบน 13 บรรทัด ไม่มี diff เดิมท้ายไฟล์ · ต่อไป เก็บ baseline Windows จาก working tree
- `195b49d` Phase 0 · เริ่ม baseline Windows — ตรวจ HEAD หลัง commit และเริ่มชุดทดสอบก่อนแก้โค้ด · รอ cargo test, cargo check และ npm.cmd run build · ต่อไป ตรวจผล baseline ก่อน 1.1
- `195b49d` Phase 0 · ฐาน LAN หลายแท็บ — ตามคำสั่ง push ใช้ชุด LAN ล่าสุดจากเครื่องซึ่งใหม่กว่า origin/main แยก commit ก่อนแก้ พบทั้ง 13 ไฟล์ตรงต้นฉบับ · Windows x64 cargo test --locked --manifest-path core/Cargo.toml 3/3, desktop/Cargo.toml 48 ผ่าน ข้าม 3 (mock TCP, egui), cargo check --locked --manifest-path desktop/Cargo.toml และ npm.cmd run build ผ่าน ไม่ได้ตรวจ GUI จริง · ต่อไป push branch แล้วทดสอบการรั่วของ auth
- `57d8b90` Phase 1.1 · ทดสอบก่อนแก้ — push 57d8b90 และตรวจ ls-remote ตรงกัน เพิ่ม regression session::tests สำหรับ manual และ auto-login · baseline ผ่าน รอทดสอบซ้ำกรณีรั่ว · ต่อไป แยก auth และกรองข้อความขาเข้า
- `57d8b90` Phase 1.1 · ยืนยันบั๊ก — session::tests::auth_manual_and_auto_never_enter_history_or_diagnostics · ก่อนแก้ cargo test --locked --manifest-path desktop/Cargo.toml auth_manual ล้มเหลว พบข้อมูลจำลองใน history · ต่อไป แก้เส้นทาง auth ทั้ง manual และ auto แล้วรันชุดเต็ม
- `57d8b90` Phase 1.1 · แยกข้อมูลล็อกอิน — session/auth.rs, session.rs และ selection_ui.rs แยก send_auth กรอง echo/status ก่อนเข้า history และซ่อนช่องรหัสของเครื่องหลักจากเว็บ · Windows cargo test --locked core 3/3, desktop 49 ผ่าน ข้าม 3 รวม mock และ npm.cmd run build ผ่าน regression auth_manual ก่อนแก้ล้มเหลว หลังแก้ผ่าน · ต่อไป แก้ legacy Wire::recv กรณีอ่านไม่ครบเมื่อส่งแชต
- `81b74ef` Phase 1.2 · แก้ legacy Wire::recv กรณีอ่านไม่ครบเมื่อส่งแชต — commit ก่อนหน้า แยกข้อมูลล็อกอิน ตรวจ git status หลัง commit · ชุดก่อนผ่าน 49 desktop ข้าม 3 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป แก้ legacy Wire::recv กรณีอ่านไม่ครบเมื่อส่งแชต
- `81b74ef` Phase 1.2 · Wire::recv — legacy.rs เก็บ progress ใน PartialFrame และคง deadline ขณะส่ง ทดสอบ TCP แบ่ง header/body, EOF และความยาวเกิน · เริ่ม full regression บน Windows ไม่มีการเปลี่ยน packet ID · ต่อไป ตรวจผลก่อน commit แล้วแก้ reconnect
- `81b74ef` Phase 1.2 · อ่านเฟรม 774 ต่อได้ — legacy.rs Wire::recv ใช้ PartialFrame และ timeout_at ไม่รีเซ็ตตามแชต ไม่แก้ packet ID · Windows cargo test --locked core 3/3, desktop 51 ผ่าน ข้าม 3 รวม mock และ npm.cmd run build ผ่าน TCP loopback แบ่ง header/body และ EOF/oversize ผ่าน · ต่อไป แยก reconnect preference จากคำสั่งหยุดและเริ่มใหม่
- `f56ac1d` Phase 1.3 · แยก reconnect preference จากคำสั่งหยุดและเริ่มใหม่ — commit ก่อนหน้า อ่านเฟรม 774 ต่อได้ ตรวจ git status หลัง commit · ชุดก่อนผ่าน 51 desktop ข้าม 3 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป แยก reconnect preference จากคำสั่งหยุดและเริ่มใหม่
- `f56ac1d` Phase 1.3 · StopIntent — session.rs เปลี่ยน stop/restart ให้เก็บค่าโปรไฟล์ ทดสอบ race กับ terminal, manual stop และ retry limit · เริ่ม regression Windows หลังแก้ · ต่อไป ตรวจผลแล้วตรวจหน้าต่างจริงและเว็บ
- `f56ac1d` Phase 1.3 · เก็บ reconnect แยกจากการหยุด — session.rs StopIntent ป้องกัน retry หลัง user stop และไม่เริ่มซ้ำเมื่อ terminal/cooldown โปรไฟล์คงเดิม · Windows cargo test --locked core 3/3, desktop 53 ผ่าน ข้าม 3 รวม mock และ npm.cmd run build ผ่าน ทดสอบ race, preference และ loopback · ต่อไป เก็บภาพ Windows และ LAN และตรวจ overflow ทุกหน้า
- `8ba456a` Phase 1.4 · เก็บภาพ Windows และ LAN และตรวจ overflow ทุกหน้า — commit ก่อนหน้า เก็บ reconnect แยกจากการหยุด ตรวจ git status หลัง commit · ชุดก่อนผ่าน 53 desktop ข้าม 3 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป เก็บภาพ Windows และ LAN และตรวจ overflow ทุกหน้า
- `8ba456a` Phase 1.4 · ภาพก่อนปรับ — push 8ba456a ตรง remote เพิ่ม layout_tests::windows_screenshots ด้วย winit ใน dev เท่านั้น และเพิ่ม 4 scales · เริ่มตรวจ 7 ความกว้างและหน้าต่างจริงกับข้อมูลจำลอง · ต่อไป ดูภาพและทดสอบ Playwright LAN โดย loopback
- `8ba456a` Phase 1.4 · Windows layout matrix — layout_tests.rs เพิ่ม scale และเปิดหน้าต่าง eframe สำหรับภาพ 7 หน้า Pine/Cloud dev dependency winit · cargo test --offline --manifest-path desktop/Cargo.toml all_pages_fit ผ่าน Windows 7 ความกว้าง 4 scales ไม่พบ overflow เดิมของ Debian · ต่อไป เก็บภาพ Windows และรัน desktop/tests/lan_layout.py ผ่าน Chromium loopback
- `8ba456a` Phase 1.4 · Playwright ผ่าน — desktop/tests/lan_layout.py ตรวจ Chromium, keyboard input, Shift/drag toggles และตัดการเชื่อมต่อ · Python Playwright loopback 360@2 480@1.5 810@1.25 1440@1 ผ่าน 4/4 ภาพ desktop/target/review-before (mock) ยังไม่ทดสอบมือถือจริง · ต่อไป ตรวจกรณีฟอนต์ Windows หลักหาย
- `8ba456a` Phase 1.4 · เก็บภาพ Windows สำเร็จ — Windows native test ใช้ข้อมูลจำลอง 56 ภาพ รวม LAN 4 ภาพเป็น 60 ที่ desktop/target/review-before · windows_screenshots ผ่าน 66.91 วินาที การลิงก์เทสต์ fallback ระหว่างนั้นติด LNK1104 เนื่องจากใช้ไฟล์เดียวกัน · ต่อไป รัน fallback ซ้ำหลังโปรเซสทดสอบปิดแล้ว
- `8ba456a` Phase 1.4 · ทำซ้ำ overflow บน Windows ได้ — layout_tests.rs กรณีไม่มี Tahoma เกิดตรงกับรายงาน 360 ถึง 78pt, 480 ถึง 65pt, 810 ถึง 71pt · all_pages_fit ล้มเหลวเฉพาะ fallback ไม่ได้ทดสอบ Linux · ต่อไป ปรับขนาด selector และเนื้อหาโดยไม่ลดเกณฑ์ทดสอบ
- `8ba456a` Phase 1.4 · แก้ layout รอบสอง — ปรับคอลัมน์พอร์ตและข้อความ LAN แล้ว เหลือ dropdown และปุ่มดูแล · all_pages_fit fallback ยังเกิน 39.06/35.94 points · ต่อไป วัดความกว้าง label ตามฟอนต์และทดสอบซ้ำ
- `8ba456a` Phase 1.4 · แก้หน้า Maintenance — ปรับปุ่มดูแลโปรแกรมเรียงแนวตั้ง คำนวณขนาดหัวเรื่องกับข้อความตามจริงใน shell · เทสต์ล่าสุดเหลือ Maintenance 360 fallback 35.94 points จึงแก้ทั้งหัวเรื่องและปุ่ม · ต่อไป รันชุดเต็มพร้อมภาพหลังแก้
- `8ba456a` Phase 1.4 · ตรวจหลังแก้ layout — selection_ui.rs วัดความกว้างตามฟอนต์ จัดปุ่ม Connect/Maintenance/LAN และย่อหัวเรื่องตามพื้นที่ · Windows core 3 desktop 53 ผ่านข้าม 4 npm build ผ่าน รวม fallback ทุกขนาด เกณฑ์เดิม 1pt · ต่อไป เก็บภาพหลังแก้ที่ desktop/target/review-layout และทดสอบ Playwright
- `8ba456a` Phase 1.4 · แก้ layout ที่ความกว้างแคบ — selection_ui, main, pages, mobile/panel, profiles, session, shell และ layout_tests วัดฟอนต์จริง winit เป็น dev dependency · Windows cargo test --locked core 3/3, desktop 53 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน Windows egui fallback ก่อนแก้ล้น 360/480/810 หลังแก้ผ่าน Native จริงข้อมูลจำลอง 56 ภาพต่อรอบ 125% และ Playwright 4/4 ต่อรอบ desktop/target/review-before และ review-layout ตรวจภาพตัวอย่าง ไม่มีการทดสอบ Linux · ต่อไป แยกสิทธิ์ LAN และทดสอบ authorization ก่อนส่ง frame
- `d63e1f2` Phase 1.5a · แยกสิทธิ์ LAN และทดสอบ authorization ก่อนส่ง frame — commit ก่อนหน้า แก้ layout ที่ความกว้างแคบ ตรวจ git status หลัง commit · ชุดก่อนผ่าน 53 desktop ข้าม 4 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป แยกสิทธิ์ LAN และทดสอบ authorization ก่อนส่ง frame
- `d63e1f2` Phase 1.5a · LAN per-tab approval — mobile.rs, frame, panel, JS และ pages.rs บังคับอนุมัติต่อแท็บ มี 3 บทบาทและอายุสูงสุด 8 ชม. ไม่อนุญาตให้อัปเดต EXE ผ่านเว็บ · เริ่มชุดทดสอบ role, session expiry, revocation, upload, replay และ input bounds · ต่อไป ตรวจผลและทดสอบ Chromium อีกครั้ง
- `d63e1f2` Phase 1.5a · สิทธิ์ LAN และอายุแท็บ — mobile.rs, frame.rs, mobile.js, panel.rs, pages.rs ตรวจ role ก่อนแสดงหน้าและรับไฟล์ แยก viewer/controller/admin ต้องเทียบรหัสก่อนอนุมัติ คง 16 แท็บ · Windows cargo test --locked core 3/3, desktop 54 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน HTTP loopback และ Playwright ผ่าน 4 ขนาด ใช้ auto-approval เฉพาะ fixture ข้ามเครื่องจริงยังไม่ทดสอบ · ต่อไป ตรวจ secret บนเว็บ ชุดคำสั่งและโปรไฟล์
- `4508293` Phase 1.5b · ตรวจ secret บนเว็บ ชุดคำสั่งและโปรไฟล์ — commit ก่อนหน้า สิทธิ์ LAN และอายุแท็บ ตรวจ git status หลัง commit · ชุดก่อนผ่าน 54 desktop ข้าม 4 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป ตรวจ secret บนเว็บ ชุดคำสั่งและโปรไฟล์
- `4508293` Phase 1.5b · ตรวจ credentials — รหัสไม่มีการบันทึกข้ามการเปิดแอป จึงไม่สร้าง credential store ใหม่ จำกัด auth เฉพาะ desktop แยก script draft ตามจอ จำกัด export ตามสิทธิ์และ opt-in เดิม · เริ่มทดสอบ parser, auth ข้ามจอ, input bounds และ export · ต่อไป ตรวจผลแล้วทำ updater
- `4508293` Phase 1.5b · แยกข้อมูลต่อจอ — session/auth, control, selection_ui, main, pages, mobile/panel จำกัด auth และ export ต้องเลือกเอง ไม่บันทึกรหัสถาวรอัตโนมัติ · Windows cargo test --locked core 3/3, desktop 54 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน ตรวจ profile, script parser และขอบเขตข้อความ · ต่อไป เพิ่มการตรวจลายเซ็น Windows และ pin จากเจ้าของ
- `ba9586b` Phase 1.6a · เพิ่มการตรวจลายเซ็น Windows และ pin จากเจ้าของ — commit ก่อนหน้า แยกข้อมูลต่อจอ ตรวจ git status หลัง commit · ชุดก่อนผ่าน 54 desktop ข้าม 4 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป เพิ่มการตรวจลายเซ็น Windows และ pin จากเจ้าของ
- `ba9586b` Phase 1.6a · ตรวจลายเซ็น — update_verify.ps1 ฝังตอน compile ตรวจ Windows Authenticode, public key pin, product และรุ่นทั้งก่อนและหลัง staging หยุดเมื่อไม่มี pin ไม่สร้าง key · เริ่ม PowerShell Windows และ full regression ยังไม่มีใบรับรองของเจ้าของ · ต่อไป ทวนผล แล้วเพิ่ม readiness และ rollback
- `ba9586b` Phase 1.6a · ตรวจลายเซ็นระหว่างอัปเดต — updater.rs และ update_verify/download/install.ps1 ฝัง pin ตอน build ห้าม trust จาก Release และยืนยัน product/version ตาม README · Windows cargo test --locked core 3/3, desktop 54 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน PowerShell ปฏิเสธไฟล์ unsigned และ Node.exe ที่ลงลายเซ็นจริงแต่ pin/product ผิด ทดสอบการดาวน์โหลดแบบ mock ยังไม่มี signed DisIsCraft จริง · ต่อไป ตรวจหน้าต่างใหม่ก่อนลบ backup และทดสอบ rollback
- `648ebbc` Phase 1.6b · ตรวจหน้าต่างใหม่ก่อนลบ backup และทดสอบ rollback — commit ก่อนหน้า ตรวจลายเซ็นระหว่างอัปเดต ตรวจ git status หลัง commit · ชุดก่อนผ่าน 54 desktop ข้าม 4 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป ตรวจหน้าต่างใหม่ก่อนลบ backup และทดสอบ rollback
- `648ebbc` Phase 1.5 · เปลี่ยนขอบเขตตามคำสั่งล่าสุด — ยกเลิก pairing และ role เท่านั้น บังคับ export รหัส/การตั้งค่าเว็บ/อัปเดตที่เครื่องหลัก ห้าม push/tag/publish ต่อจาก ba9586b คง updater 648ebbc และบั๊กเดิม · เริ่มตรวจ diff 4508293 กับ d63e1f2 และโค้ดปัจจุบันก่อนแก้ · ต่อไป ปรับ LAN URL เดียว ทดสอบหลาย client และ commit เฉพาะเครื่อง แล้วกลับไป 1.6b
- `648ebbc` Phase 1.5 · URL เดียว — ตัดการอนุมัติและ role จาก mobile/frame/panel/JS, pages, selection_ui บังคับไม่ export รหัสใน profiles::export แม้เลือกนำเข้ารหัส คงการตรวจ Host Origin ขอบเขตข้อมูลและ seq · เริ่ม regression ก่อนตรวจปิดพอร์ตทุก connection และคิว · ต่อไป ทดสอบหลายแท็บและการควบคุมพร้อมกัน
- `648ebbc` Phase 1.5b · ยกเลิก pairing และ role — mobile.rs, mobile/*, pages, profiles, selection_ui และ README ใช้ URL เดียวทุกแท็บ ปิด export รหัสและการตั้งค่า host บนเว็บ ไม่ย้อนงานบั๊กอื่น · Windows cargo test --locked core 3/3 desktop 55 ผ่าน 4 ข้าม npm.cmd run build ผ่าน รวม HTTP loopback 2 แท็บและตรวจหน้าเว็บไม่เสนอ host controls · ต่อไป เสริมปิด connection, จำกัดคิวและ rate, ทดสอบหลาย browser จริง
- `99b089d` Phase 1.5a · ปิด listener และจำกัดคิว — commit ยกเลิก role อยู่ในเครื่องเท่านั้น ไม่ push ตามคำสั่งล่าสุด · ชุดก่อนหน้า 55 ผ่าน ข้าม 4 · ต่อไป ตรวจ connection ที่ยังเปิดค้าง, พอร์ตชนและคำสั่งข้ามแท็บ
- `99b089d` Phase 1.5a · ปิด connection เมื่อปิดเว็บ — mobile.rs คุมอายุ socket ด้วย JoinSet จำกัด 64 connection, ต่อแท็บ 45 frame/s burst 12 และ 1 งานค้าง ตรวจ host ซ้ำและคิวไม่เกินจำนวนแท็บ ป้องกันพอร์ตที่ยาวเกินถูกตัดเป็นเลขอื่น · เริ่มทดสอบพอร์ตชน ปิดระหว่าง upload 2 เครื่อง และเปิดพอร์ตเดิมใหม่ · ต่อไป ทดสอบ HTTP และ Playwright พร้อมหลายแท็บ
- `99b089d` Phase 1.5a · ทดสอบ listener — ปิด socket ค้างพร้อมกัน 2 ชุดและเปิดพอร์ตเดิมโดยไม่รับ token เก่า ใช้ hyper และ hyper-util ที่มีใน lockfile · cargo test --offline --manifest-path desktop/Cargo.toml mobile:: ผ่าน 8 ข้าม fixture 1 ทั้งพอร์ตชน Host Origin และ rate · ต่อไป รัน regression และ Playwright แล้วทดสอบคำสั่งพร้อมกัน
- `99b089d` Phase 1.5a · ปิดทุก socket และจำกัดอัตรา LAN — mobile.rs, panel, mobile.js, tests และ Cargo ตรวจ private bind, port, Host, Origin, replay, ขนาด, rate, queue และยกเลิก JoinSet ไม่เหลือ keep-alive · Windows cargo test --locked core 3/3, desktop 57 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน Playwright loopback 4 ขนาดผ่าน desktop/target/review-direct, ปิดระหว่าง 2 upload และเปิดพอร์ตเดิมผ่าน · ต่อไป ทดสอบ browser สองเครื่องสั่งบอทร่วมแบบจำลองและจำกัดคิวที่ตัวบอท
- `d8d9463` Phase 1.5c · ทดสอบ browser สองเครื่องสั่งบอทร่วมแบบจำลองและจำกัดคิวที่ตัวบอท — commit ก่อนหน้า ปิดทุก socket และจำกัดอัตรา LAN ตรวจ git status หลัง commit · ชุดก่อนผ่าน 57 desktop ข้าม 4 ยังไม่ได้เชื่อมต่อ Minecraft จริง · ต่อไป ทดสอบ browser สองเครื่องสั่งบอทร่วมแบบจำลองและจำกัดคิวที่ตัวบอท
- `d8d9463` Phase 1.5c · ขอบเขตคำสั่งร่วม — session, legacy, control จำกัดคิวแชต 16 ต่อบอทและเว้นระยะส่ง จำกัดคิวกระเป๋า 64 ไม่เก็บข้อความที่ถูกปฏิเสธ เพิ่มจุดสังเกตเฉพาะ test fixture สำหรับตรวจคำสั่งจาก browser · เริ่ม regression ในเครื่อง ชุดก่อนผ่าน 57 ข้าม 4 · ต่อไป รัน Playwright เปิด URL เดียวสองหน้าต่างสั่งบอทจำลองพร้อมกัน
- `d8d9463` Phase 1.5c · ตรวจคำสั่งจากสอง browser — desktop/tests/lan_layout.py เปิดสอง browser contexts ส่งข้อความด้วย pointer และ keyboard ไปบอทจำลองตัวเดียว แยก draft และตรวจเครื่องหลัก · cargo test --locked core 3/3 desktop 58 ผ่าน ข้าม 4 npm.cmd run build ผ่าน · ต่อไป ทดสอบ Playwright 4 ขนาดและสองจอพร้อมกัน
- `d8d9463` Phase 1.5c · แก้ Playwright fixture — สคริปต์รอ focus ด้วย locator แทนการประเมิน string คง CSP เดิม · Playwright 4 ขนาดผ่าน ส่วนทดสอบหลายแท็บครั้งแรกติด CSP ใน wait_for_function · ต่อไป รันซ้ำตรวจคำสั่ง 2 ชุด
- `d8d9463` Phase 1.5c · หลาย browser ใช้ URL เดียวและบอทเดียว — session, auth, legacy, control, mobile tests และ lan_layout.py จำกัดคิวและตรวจสองจอ ไม่แตะเซิร์ฟเวอร์ภายนอก · Windows cargo test --locked core 3/3, desktop 58 ผ่าน ข้าม 4 รวม mock และ npm.cmd run build ผ่าน Playwright Chromium 4 ขนาดและ 2 contexts คลิกส่งจากคนละร่างถึงคิวบอทจำลองเดียวกันครบ 2 ข้อความ ตรวจแยกหน้า ภาพ desktop/target/review-multi ยังไม่ทดสอบข้ามอุปกรณ์จริง · ต่อไป ทำ readiness และ rollback ของ Windows updater ต่อจาก 648ebbc
