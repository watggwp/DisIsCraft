# DisIsCraft • Windows x64 และเว็บ LAN

ฐาน main / v2.1.0 `509c3d1ae1ce0a0363660c8546d3b0c3ccc650b2` → `improvement/v2.2` ชื่อ branch ไม่เปลี่ยนเลขแอปหรือ protocol
[ ] ยังไม่เริ่ม · [~] อยู่ระหว่างทำ/รอหลักฐาน · [x] ตรวจผ่านตามขอบเขต ทำ P0 → P1 → P2 → P3 → P4 ตามลำดับ ตัวเลขย่อยเรียงตาม dependency
คำสั่งต่อมาให้ push และใช้ของล่าสุด จึงรวมเฉพาะชุด LAN เดิมที่เกี่ยวข้องเป็น commit ฐานแยกบน feature branch ใช้ git status และ git log ปัจจุบันเป็นหลัก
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
- [~] 1.4 layout ทุกหน้า 360/480/810/1440 points เน้น Control, Inventory, Automation, Connect, LAN, Maintenance ตรวจ Windows และเว็บ
- [ ] 1.5a ตรวจ LAN default off, private bind, authorization, expiry, revocation, replay, input bounds และสิทธิ์ viewer/controller/admin
- [ ] 1.5b ตรวจ credentials, export/import, OS store เมื่อจำเป็น และการแสดงผลข้ามอุปกรณ์
- [ ] 1.6a updater ตรวจ SHA256 และลายเซ็นกับ trusted public key แจ้งวิธีตั้งค่า owner ไม่สร้าง key
- [ ] 1.6b รักษา confirmation, rollback และตรวจแอปใหม่พร้อมก่อนทิ้ง backup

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
