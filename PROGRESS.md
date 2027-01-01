# CURRENT CHECKPOINT

- Phase R231a–c เสร็จแล้ว · [v2.3.1](https://github.com/watggwp/DisIsCraft/releases/tag/v2.3.1) เผยแพร่เป็น Latest เมื่อ 1 ม.ค. 2027 เวลา 15:15 น. ไทย แบบ Windows x64 portable EXE ไม่เซ็น Authenticode พร้อม SHA256 ตามวิธีเดิม เลือก patch สำหรับตัวแก้อัปเดต คงเลขโปรโตคอลเกม
- main · Git HEAD ตอนบันทึกและ tag ตรงกันที่ f1473619ebadc0ab3b02f29daa7299641039a9b5 หลัง push แบบ atomic จาก 8e5e133 เหลือ main สาขาเดียว ก่อน commit เอกสารมี README.md, PROGRESS.md, WORK_PLAN.md เท่านั้น ดู commit เอกสารหลังเผยแพร่ด้วย `git log -1 --oneline -- PROGRESS.md` แล้วตรวจ `git status --short --branch`
- e7d55b0 กติกา AGENTS.md · e3112fe นโยบายอัปเดตใน desktop/src/updater.rs, view และ PowerShell · 4d80255 เทสต์ in_app_update และ CI · f753ad5 เอกสาร · f147361 ปรับ manifest, lockfile, release.yml, upgrade_210.ps1, release notes และ CHANGELOG
- [EXE จริงจาก GitHub](https://github.com/watggwp/DisIsCraft/releases/download/v2.3.1/DisIsCraft-2.3.1-Windows-x64-Native-Portable.exe) 26,159,104 ไบต์ SHA256 `997a6a03587377e925aec6b4ebe6c15dd45941f14e917d331daa85672fed1903` ยืนยันทั้ง 6 assets และตรวจสคริปต์ที่ฝัง 5 ไฟล์ตรง tag · บิลด์ local ในโฟลเดอร์โปรเจกต์มี SHA256 `88e4af2495c1de1230be5a34dfe7c5c982522c606de9f95a63760e47d5046290` แยกจากไฟล์แจก
- Windows x64 ในเครื่อง cargo fmt, clippy -D warnings, check, test --locked ผ่าน core 4 และ desktop 80 ข้าม 6, src-tauri check, npm.cmd run build, audit, notices, build_font, updater, release ผ่าน [Windows CI](https://github.com/watggwp/DisIsCraft/actions/runs/53110551478) รวม Playwright LAN และ RustSec พร้อม [งานสร้าง EXE](https://github.com/watggwp/DisIsCraft/actions/runs/53110551582) ผ่านที่ tag
- ผลจริงบน Windows · upgrade_210.ps1 เรียกสคริปต์ของ 509c3d1 และ in_app_update.ps1 แบบ -Live ดาวน์โหลดสาธารณะ ตรวจ SHA256 และแทนที่สำเนา EXE ผ่านทั้งคู่ จำลองการสั่งเปิด DisIsCraft ใหม่ ไม่ได้คลิกอัปเดตผ่าน GUI จริง windows_restart.ps1 ใช้โปรแกรมตัวอย่างเปิดหน้าต่างจริงสองรุ่นและกู้ไฟล์เดิมเมื่อรุ่นที่สามออกก่อนกำหนดผ่าน
- ข้อจำกัด · EXE สาธารณะรุ่น 2.2.0 และ 2.3.0 ต้องเปลี่ยนไฟล์เองหนึ่งครั้ง อ่าน AGENTS.md ทุก session รักษาการอัปเดตในแอปที่เครื่องหลักสำหรับรุ่นไม่ฝังคีย์ บิลด์มี pin ต้องตรวจลายเซ็นต่อไป
- ไม่มี blocker หรืองานเผยแพร่ v2.3.1 ค้าง ขั้นถัดไปตรวจ main และ CI เอกสารหลัง push เมื่อต้องทำงานต่ออ่าน WORK_PLAN.md และ Git จริง ห้ามปล่อยซ้ำหรือเปลี่ยนเลขรุ่นใหม่เอง

<!-- checkpoint end -->

## ประวัติ checkpoint การแก้ตัวอัปเดต U1–U4


- **U1–U4 เสร็จในเครื่อง** สาขา fix/in-app-updates แยกจาก main 8e5e133 · HEAD ก่อน commit เอกสารปิดงาน 4d80255 ค้างเฉพาะ README.md, CHANGELOG.md, WORK_PLAN.md, PROGRESS.md ตอนบันทึก ตรวจรหัส commit ปิดงานด้วย `git log -1 --oneline -- PROGRESS.md` และยืนยัน `git status --short --branch` ทุกครั้ง
- **อ่าน AGENTS.md ก่อนทำงานทุก session** คำสั่งเจ้าของให้คงการอัปเดตจากในแอปโดยวิธีเดิมแบบ 2.1.0 ทั้งรุ่นไม่เซ็น บันทึกข้อกำหนดใน e7d55b0 ห้ามปล่อยรุ่นใหม่จนกว่าจะได้รับคำสั่งเฉพาะ
- e3112fe แก้ desktop/src/updater.rs, updater/view.rs และ update_*.ps1 เนื่องจาก signer_pin เดิมบังคับใช้กับทุกบิลด์จนดาวน์โหลดไม่ได้ คืนการตรวจ GitHub HTTPS, SHA256, ขนาด, ชื่อ รุ่นและสถาปัตยกรรมของ EXE ทั้งสองขั้นในบิลด์ไม่ฝังคีย์ เก็บ hash ไว้ในโปรเซสจนยืนยันติดตั้ง บิลด์มีคีย์ยังบังคับ Authenticode และไม่ยอมลดระดับเมื่อพบข้อผิดพลาด ยืนยันและติดตั้งที่เครื่องหลักเท่านั้น
- 4d80255 เพิ่ม desktop/tests/in_app_update.ps1 ให้ .github/workflows/windows-ci.yml และ release.yml ตรวจสอบ EXE หลังบิลด์ ทดสอบคำสั่งใน Windows และตรวจ YAML แล้ว ยังไม่ได้รัน Actions บน GitHub ในรอบนี้ งาน publish เดิมคงเดิม
- ก่อนแก้ `cargo test --locked --manifest-path desktop/Cargo.toml unpinned_build_reaches` ล้มเหลวก่อนตรวจ asset หลังแก้ผ่าน เทสต์ updater 12 ผ่าน ชุดรวม core 4 desktop 80 ข้าม 6, clippy desktop --all-targets -D warnings, cargo fmt, npm.cmd run build และ build Windows debug/release ผ่าน
- PowerShell updater.ps1, release.ps1 และ upgrade_210.ps1 ผ่านแบบจำลอง Windows จริงรัน windows_restart.ps1 ใช้ EXE ตัวอย่าง x64 ไม่เซ็น เปิดหน้าต่างสำเร็จสองครั้งและกู้ไฟล์เดิมตรงทุกไบต์เมื่อรุ่นที่สามปิดทันที ไม่ใช้ลายเซ็นจำลองในเทสต์เปิดหน้าต่างนี้
- in_app_update.ps1 ผ่านกับ debug/release จาก GitHub จำลอง และ -Live ผ่านสคริปต์ปัจจุบันด้วย public latest v2.3.0 ตรวจ SHA256 d517f03b… และแทนที่สำเนา EXE 2.2.0 ในที่ชั่วคราว จำลองการสั่งเปิดใหม่ ต้นฉบับไม่เปลี่ยน นี่ทดสอบสคริปต์ใหม่แยกจากแอปเก่าที่แจกไปแล้ว ยังไม่ได้กดปุ่มอัปเดตผ่าน GUI ไปยังรุ่นใหม่กว่าบน GitHub
- ไฟล์ใช้งานในเครื่อง `DisIsCraft-InAppUpdate-Windows-x64-Native-Portable.exe` อยู่ในรากพร้อม .sha256 ตรวจ SHA256 ef310f58472e4ca4aa1343e8231aa240d96a22f65a2c4ac7c43a54272a1de5cc ไม่ทับ EXE เดิม ไม่ใส่ binary ใน Git เลขแอปยังเป็น 2.3.0 จะแสดงปุ่มดาวน์โหลดเมื่อ GitHub มีรุ่นใหม่กว่า
- ยังไม่ได้ push, tag หรือเผยแพร่ ตัว 2.2.0 และ 2.3.0 ที่แจกไปแล้วต้องเปลี่ยน EXE หนึ่งครั้งเพื่อรับตัวแก้ จากนั้นใช้การอัปเดตในแอปได้ตามเดิม ครั้งถัดไปถ้าเจ้าของสั่งปล่อย ให้ตรวจว่าใช้สาขาที่มี e3112fe และ 4d80255 และทดสอบจากบิลด์นี้ไปยังรุ่นใหม่ก่อนเผยแพร่ ดูวิธีทำใน README



## ประวัติ checkpoint เมื่อเผยแพร่ Phase A


- **Phase A เสร็จและเผยแพร่แล้ว** สาขา main ฐาน 804289b → Git HEAD ตอนบันทึก 016ef5057f6216bb2f88c245ffda2b10c605e564 ตรง tag v2.3.0 และ source ของ [Release](https://github.com/watggwp/DisIsCraft/releases/tag/v2.3.0) สาขา feature/phase-a รวมและลบแล้ว เหลือ main
- Commit ปิดงานเปลี่ยนเฉพาะ README.md, WORK_PLAN.md, PROGRESS.md ซึ่งเป็นสามไฟล์ค้างก่อน commit นี้ ตรวจรหัสเอกสารล่าสุดด้วย `git log -1 --oneline -- PROGRESS.md` และตรวจสถานะจริงด้วย `git status --short --branch` ไม่ต้องสร้าง tag หรือออก Release ซ้ำ
- 9708608 เพิ่มทะเบียนรุ่นใน core/src/version.rs และ Ghast 775/777 รวม Auto, profile, desktop และ LAN, 1fbce32 เพิ่มตารางจาก minecraft-data และ Wire 763–774 ใน desktop/src/legacy พร้อมทดสอบการเข้าเกม แชต คำสั่ง การบีบอัดและตำแหน่ง
- bbbfc79 เชื่อม Driver, Reporter และตัวอ่าน world กับระบบควบคุม, bcae3e5 เพิ่ม items และ windows เชื่อม BagSnapshot กับข้อมูลจากเซิร์ฟเวอร์, bcfa951 เพิ่ม dialogs และการยืนยันคำสั่ง, 5c53811 เพิ่ม replay กับตัวตรวจแพ็กเก็ตอิสระ, 7790959 ตรวจ UTF-16 ก่อนเข้าคิว, c6df1e1 เพิ่มประกาศ MIT ของ minecraft-data, 016ef50 ปรับรุ่นและ workflow ตามอนุมัติ
- **Windows x64 ที่ทดสอบจริง** cargo fmt, clippy --all-targets -D warnings, check/test --locked จาก core 4 และ desktop 72 ข้าม 5 หลัง A1–A2 เป็น core 4 และ desktop 78 ข้าม 6 หลัง A6, cargo build --locked --release, cargo check --locked src-tauri, npm.cmd run build, npm.cmd audit --audit-level=high ผ่าน ตรวจฟอนต์และ updater แล้ว สร้างภาพตัวอย่าง native เพิ่ม 56 ภาพใน desktop/target/phase-a-native และภาพ Playwright ใน desktop/target/phase-a-lan ที่ 360, 480, 810, 1440 พร้อมสองแท็บบนเครื่องเดียวกัน ภาพและ binary ไม่เข้า Git
- **Mock และ replay** ทดสอบ TCP 763–774 ตรวจ 9 แพ็กเก็ตต่อกลุ่มด้วย node desktop/tests/check_protocols.cjs รวม 108 รายการ ทดสอบ inventory, เมนูและการยืนยันคำสั่งแยกต่างหาก รัน replay_26_sessions เพิ่มในเครื่องผ่าน 775–779 ถึง play และส่งคำสั่งทดสอบ โดย 779 ใช้ capture ของ 778 ไม่มีการติดต่อเกมเซิร์ฟเวอร์ภายนอก ขั้นตอนทำซ้ำใน README
- [Windows CI](https://github.com/watggwp/DisIsCraft/actions/runs/53040665427) และ [Release build](https://github.com/watggwp/DisIsCraft/actions/runs/53040665082) ผ่านที่ 016ef50 ตรวจ digest ZIP และ 6 assets ตรวจ PE, version, SHA256 และเอกสารสิทธิ์ 150 ชุดก่อนเผยแพร่ ตรวจ /releases/latest และดาวน์โหลดทุกไฟล์จริงโดยไม่ใช้ token รวมลิงก์ใน README
- EXE ที่แจก SHA256 `d517f03b904782d90032be01a5918af3ed687fa0c14522d29fa1b17267a43602` อยู่ใน desktop/target/release-2.3.0-gh53040665082 ด้วย ส่วน EXE บิลด์ในเครื่องชื่อ DisIsCraft-2.3.0-Windows-x64-Native-Portable.exe ในรากโครงการมี SHA256 `eb3ba4826eabced174cb1474c403444bc71db29c718d86ea96756c1a76be78a4` ทั้งคู่มี .sha256 กำกับ ไม่แตะ DisIsCraft.exe เดิม
- ทดสอบสคริปต์ 2.1.0 ผ่าน desktop/tests/upgrade_210.ps1 ด้วยสำเนา EXE 2.1.0 จริง ตรวจรุ่น ดาวน์โหลดจาก GitHub ตรวจ SHA256 และแทนที่ไฟล์ในโฟลเดอร์ชั่วคราว จำลองการเปิดแอปใหม่ แยกทดสอบ windows_restart.ps1 ด้วยแอป Windows ตัวอย่างและการตรวจลายเซ็นจำลอง เปิดหน้าต่างตอบสนองได้สองรอบ รอบที่ปิดทันทีคืนไฟล์เดิมตรงทุกไบต์
- **ข้อจำกัด** รุ่น 2.2.0 และ 2.3.0 ไม่มีลายเซ็น ต้องดาวน์โหลด EXE รุ่นถัดไปด้วยตนเอง ยังคงบังคับตรวจลายเซ็นในตัวติดตั้งของสองรุ่นนี้ ข้อยกเว้น workflow จำกัดเฉพาะ tag ที่อนุมัติ ยังไม่ยืนยันการเล่นกับเซิร์ฟเวอร์จริงทุกเวอร์ชันหรือมือถือข้ามเครื่อง การชนของ 763–774 จำลองระดับบล็อก มิติที่ดัดแปลง พื้นต่างระดับ ของเหลวและเมนูเฉพาะทางอาจคลาดเคลื่อน ยังไม่รองรับฟอร์มที่ต้องกรอกข้อมูล
- **ขั้นถัดไป** ไม่มีงานปล่อย v2.3.0 ค้าง ถ้ามีรอบต่อไปให้ตรวจสถานะ Git และประวัติก่อน ทดสอบเพิ่มบนเซิร์ฟเวอร์ที่เจ้าของอนุญาตและโทรศัพท์จริง ตรวจสิทธิ์ต้นฉบับโลโก้และตั้งค่าการลงนามก่อนรุ่นถัดไป ดูงานเก่าแยกใน WORK_PLAN.md



## Release 2.2.0 บน Windows x64

- รุ่นแอป 4fc3209 และขั้นจัดไฟล์ 02abddf รวมอยู่ใน tag v2.2.0 โดยไม่แก้โปรโตคอลเกม [Windows CI และ RustSec](https://github.com/watggwp/DisIsCraft/actions/runs/52994098154) ผ่าน [งานสร้าง EXE](https://github.com/watggwp/DisIsCraft/actions/runs/52994098506) ผ่าน ส่วนงานลงนามอัตโนมัติถูกข้ามเฉพาะ tag นี้ตามคำสั่งเจ้าของ
- [EXE ที่เผยแพร่](https://github.com/watggwp/DisIsCraft/releases/download/v2.2.0/DisIsCraft-2.2.0-Windows-x64-Native-Portable.exe) และ DisIsCraft.exe มีข้อมูลตรงกัน ขนาด 19,499,520 ไบต์ ไม่มีลายเซ็น Authenticode [SHA256](https://github.com/watggwp/DisIsCraft/releases/download/v2.2.0/DisIsCraft-2.2.0-Windows-x64-Native-Portable.exe.sha256) คือ `477f3ac6ddb0e32ebc5fc5c78f322e12b5d3c9418a1d730e97fc029e2c578330` ค่า hash ของ build ในเครื่องที่ปรากฏในประวัติใช้ตรวจเฉพาะชุดทดสอบ
- ทดลองจากสคริปต์เดิมของ 509c3d1 กับ API releases/latest จริงแบบไม่ใช้ token ตรวจไฟล์และแทนที่สำเนาของ EXE ที่ดาวน์โหลดจาก v2.1.0 จริงในโฟลเดอร์แยก ตรวจ metadata และบันทึกคำขอเปิดซ้ำโดยไม่รัน EXE กับโปรไฟล์ผู้ใช้ สคริปต์ตรวจและติดตั้งใน v1.0.2, v1.1.0 และ v2.0.0 ตรงกับ v2.1.0 แต่ไม่ได้เปิดใช้งาน GUI ของแต่ละรุ่น
- ทวนการดาวน์โหลดได้ด้วย `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File desktop/tests/upgrade_210.ps1 -Live -ExpectedSha256 477f3ac6ddb0e32ebc5fc5c78f322e12b5d3c9418a1d730e97fc029e2c578330` ขณะที่ Latest ยังเป็น v2.2.0 การทดสอบมาตรฐานใช้ไฟล์เดิมจำลองและจำลองการเปิดซ้ำ
- แอป 2.2.0 ชุดนี้ไม่ฝัง pin ของผู้เผยแพร่ ผู้ใช้จึงต้องดาวน์โหลดรุ่นถัดไปด้วยตนเองจาก GitHub ข้อกำหนดตรวจลายเซ็นของตัวติดตั้งยังคงเดิม


## ผลตรวจรอบ Windows x64 และเว็บ LAN ใน branch ปรับปรุง

ฐาน main v2.1.0 ที่ 509c3d1 รายการไฟล์และ commit ดู [บันทึกงาน](WORK_PLAN.md) กับ [การเปลี่ยนแปลง](CHANGELOG.md) ส่วนด้านล่างเป็นประวัติเดิมตามเวลา หากผลต่างกันให้ตรวจจาก HEAD และคำสั่งจริง

| หัวข้อ | หลักฐานและขอบเขต |
| --- | --- |
| ก่อนแก้บน Windows | จาก working tree ที่มีการแก้ LAN อยู่แล้ว core ผ่าน 3 รายการ desktop ผ่าน 48 ข้าม 3 และ npm build ผ่าน พบ layout ล้นเมื่อใช้ฟอนต์สำรองที่ 360, 480 และ 810 จุดในการตรวจแยก |
| โค้ดและโครงสร้าง | แก้ session, legacy TCP, reconnect และ mobile แยกงานใน desktop/src/session, inventory_ui และ profiles ออกจากการวาดหน้าจอ อ่านรายละเอียดคำสั่งและการป้องกันรหัสผ่านใน [README](README.md) |
| หลังแก้บน Windows | cargo test --locked ผ่าน core 3/3 และ desktop 71 ข้าม 5 ทั้ง debug และ release ของ desktop การตรวจ fmt, clippy -D warnings, check, build, npm ci ในโฟลเดอร์แยก และ npm.cmd run build ผ่าน การทดสอบที่ต้องเปิดหน้าต่างหรือเริ่ม listener รันแยกตาม WORK_PLAN.md |
| Windows จริงพร้อมข้อมูลจำลอง | เปิดหน้าต่าง egui และทดสอบยกเลิก dialog เปิดและบันทึกไฟล์ ภาพ native ก่อนและหลังรอบละ 56 ภาพที่จอ 125% ครบ 7 หน้า 4 ความกว้างทั้ง Pine และ Cloud ตรวจ layout แยกที่สเกล 100%, 125%, 150%, 200% |
| เว็บ LAN บนเครื่องเดียวกัน | Playwright Chromium ใช้ 360@2, 480@1.5, 810@1.25 และ 1440@1 รวมสองแท็บสั่งบอทเดียวผ่าน TCP จำลอง ตรวจการแยกร่างข้อความ คีย์บอร์ด Shift ลากและคลิกขวา ทดสอบพอร์ตชน ปิดและเปิดใหม่ด้วย socket ในเครื่อง |
| ภาพหน้าจอ | เปิด [หน้าเทียบภาพก่อนและหลัง](desktop/tests/review.html) บนเครื่องนี้ รูปอยู่ใน desktop/target/review-before, review-after และ review-cloud ภาพก่อนแก้ของเว็บมีเฉพาะ Pine ไม่มีภาพหรือไฟล์ผู้ใช้ใน commit |
| ประสิทธิภาพ | [ตารางรายกรณี](BENCHMARK.md) ใน 0f0d2d3 และ 7c73673 ใช้หน้าต่างจริงและ TCP loopback จำลอง 0, 1, 5, 10 บอท ทดสอบเปิดและย่อ 10 วินาทีต่อกรณี ตรวจครบ 3,200 คำตอบต่อชุด ยังไม่มีผลระยะยาว |
| Dependencies และสิทธิ์ | [LICENSE](LICENSE) จำกัดการใช้เชิงพาณิชย์เฉพาะส่วนของเจ้าของ ตรวจ [ข้อกำหนดบุคคลอื่น](THIRD_PARTY.md) ด้วย cargo tree และ metadata รวมประกาศ 205 แพ็กเกจกับ Noto ในชุด Windows หลังแพตช์ ghast-auth ที่ 8c37f44 ผล cargo audit ทั้ง 3 lockfiles และ npm audit ไม่พบช่องโหว่ที่รายงาน ยังมีคำเตือน unmaintained สำหรับ paste และ ttf-parser |
| การอัปเดต | updater.ps1 ใช้เครือข่ายจำลอง release.ps1 ตรวจการปฏิเสธไฟล์ที่ไม่ผ่าน windows_restart.ps1 เปิด Windows EXE ทดสอบผ่านสองรุ่นและคืนไฟล์เดิมเมื่อเปิดล้มเหลว จำลองการยืนยันผู้ลงนาม |
| ชุดทดสอบในเครื่อง | บิลด์จาก c6c2473 เป็น PE AMD64 รุ่น 2.1.0 ยังไม่ได้เซ็น ZIP อยู่ใน desktop/target/DisIsCraft-Windows-x64-local-unsigned-c6c2473.zip พร้อม checksum, LICENSE และ THIRD-PARTY-NOTICES ค่า SHA256 ของ EXE คือ `39ab51f6f4ffd41b9a68d0d419724df9aad816c9f9bc219f93fcff5cbbd1f90c` |

ไม่ได้เปิด EXE ใน ZIP กับโปรไฟล์จริงของผู้ใช้ เพราะ eframe ใช้โฟลเดอร์ Roaming ของ Windows และแอปอาจเริ่มบอทที่ตั้งไว้โดยอัตโนมัติ

ก่อนแจกยังต้องยืนยันสิทธิ์โลโก้และชุดประกาศ ทดสอบไฟล์จริงที่เจ้าของลงนามพร้อม pin ตรงกันตาม [วิธีตั้งค่า](README.md) ยังไม่ได้ทดลองโทรศัพท์ข้ามเครื่องหรือเชื่อมต่อเซิร์ฟเวอร์เกมจริง ห้ามนำ ZIP ทดสอบนี้ไปใช้แทน release ที่เซ็นแล้ว

---

## ประวัติเดิม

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
- Push main commit dbabbe5 และ tag v1.1.0 สำเร็จ GitHub Actions run 52560886947 ผ่านทั้งบิลด์และเผยแพร่ Release จริง ยืนยันว่า latest ชี้ v1.1.0 และมี EXE/SHA256 ครบทั้งสองคู่
- ตัวอัปเดตจาก v1.0.2 อ่าน Release จริง ดาวน์โหลด EXE 18,050,048 ไบต์ ตรวจ SHA256 ผ่าน และอ่าน ProductVersion ได้ 1.1.0 โดยไม่ติดตั้งหรือเปิดไฟล์ทดสอบ DisIsCraft-Updated.exe ที่รากยังเป็น 1.0.2 สำหรับลองอัปเดตจากหน้าต่างจริง

## หน้ารุ่นและอัปเดต Windows native (30 ธันวาคม 2026)

- กดเลขรุ่นในแถบข้างเพื่อเปิดหน้ารุ่นและอัปเดตได้ แสดงเลขรุ่นที่ใช้กับเลขรุ่นใหม่เมื่อพบอัปเดต แม้ปิดแถบแจ้งเตือนแล้ว แยกสถานะตรวจไม่สำเร็จและผลตรวจครั้งก่อน ป้องกันการเสนอดาวน์เกรด และคงขั้นยืนยันก่อนปิดบอทเพื่อติดตั้ง
- แยกข้อมูล Minecraft Java และโปรโตคอลออกจากรุ่นแอป สรุปหัวข้อจากบันทึกรุ่นและขยายอ่านรายละเอียดได้ ใช้โลโก้เดิมบนแท่นภาพนิ่งไอโซเมตริกใน egui หยุดการวาดฉากทุก 33 ms เฉพาะหน้านี้หลังเปลี่ยนหน้า
- ผลจริงในเครื่องและ GitHub สาธารณะ สคริปต์ตรวจอัปเดตอ่าน latest ได้ v1.1.0 พร้อม 4 assets บิลด์ Windows release แบบ locked ผ่าน คัดลอกเป็น DisIsCraft-UI.exe ที่ราก (18,412,032 ไบต์ ProductVersion 1.1.0) และตรวจ SHA256 ตรงกับไฟล์ที่บิลด์ เก็บ DisIsCraft.exe รุ่น 0.2.0 กับ DisIsCraft-Updated.exe รุ่น 1.0.2 ไว้เดิม ไม่เปลี่ยนเลขรุ่นหรือโปรโตคอล ไม่ push/tag/เผยแพร่
- ผลทดสอบอัตโนมัติ core 3/3 และ desktop 29/29 ผ่านเมื่ออนุญาต TCP loopback หลัง sandbox บล็อก core local_status เครือข่ายในเทสต์เป็น mock รวมถึง GitHub และ Minecraft สคริปต์ PowerShell updater แบบ mock และ npm.cmd run build ผ่าน
- ภาพทดสอบจากหน้าต่าง native แยกโปรไฟล์ ใช้ข้อมูลจำลอง v1.1.0 และ v1.2.0 ตรวจหน้ากว้าง 1250 และ 360 จุด ภาพอยู่ใน desktop/target/update-ui-{current,upgrade,phone}.png รุ่น v1.2.0 ใช้ประกอบการทดสอบเท่านั้น
- การวัดจริงบน Windows ด้วยหน้าต่างทดสอบแบบซ่อน เปิดตัวเลือกอนิเมชัน ใช้ข้อมูลรุ่นจำลอง ไม่มีบอท วัดทั้งโปรเซสครั้งละ 10 วินาทีบน 8 logical processors ครั้งแรก CPU 4.797% และ working set ตอนจบ 154.8 MiB ยังไม่ทราบสาเหตุที่สูงกว่ารอบอื่น สองรอบที่เพิ่มตัวนับเฟรมได้ 0.059% และ 0.078% กับ 145.0 และ 145.1 MiB หลังนิ่งวาดประมาณ 1 ครั้งต่อ 2 วินาที ไม่ได้วัด GPU หรือหลายบอท และไม่ได้ติดตั้งอัปเดตจากหน้าต่างจริงในรอบนี้

## กระเป๋าและปุ่มใช้มือ (30 ธันวาคม 2026)

- ปรับพื้นที่แสดงกระเป๋าตามขนาดหน้าต่าง แยกช่องเก็บของและ Hotbar ออกจากเกราะ มือซ้าย คราฟต์ หรือกล่องที่เปิดอยู่ จอแคบจัดเป็นแนวตั้ง ช่องคงตำแหน่งเมื่อมีของติดเมาส์ แยกตำแหน่งเลื่อนของแต่ละหน้าและหยุดวาดฉากต่อเนื่องในหน้ากระเป๋า
- เลือกช่องถือด้วยปุ่ม 1–9 แล้วสั่งใช้งาน (คลิกขวา) หรือคลิกซ้ายหนึ่งครั้งตรงเป้าบอทที่เลือก ใช้คิวเดิมและ API ของ Ghast เปิด ENTITY_TRACKING ตั้งแต่เข้าเกมสำหรับการเล็งเมื่อไม่ได้เปิดต่อสู้อัตโนมัติ อาจเพิ่มภาระตามจำนวนเอนทิตี ปิดเฉพาะกระเป๋าผู้เล่นในเกมเมื่อพร้อม รับคำสั่งใช้มือหลังวางของที่ติดเมาส์ เก็บวัตถุดิบคราฟต์ ปิดหน้าต่างเซิร์ฟเวอร์ และซิงค์เสร็จ คลิกในช่องยังใช้จัดของตามเดิม
- ผลจริงในเครื่อง บิลด์ Windows native release --locked และ npm.cmd run build ผ่าน คัดลอก DisIsCraft-Bag.exe (18,398,208 ไบต์) ตรวจ SHA256 ตรงกับไฟล์บิลด์ เก็บไฟล์รุ่นก่อนทุกตัวไว้ ไม่หยุดโปรเซสเดิม ไม่เปลี่ยนรุ่น 1.1.0 โปรโตคอล หรือ packet ID ไม่มีการ push/tag/เผยแพร่
- ผลจำลองและเทสต์ core 3/3 และ desktop 33/33 ผ่าน เครือข่ายเป็น mock/loopback เทสต์ egui ตรวจการส่งคำสั่งลงคิว ตำแหน่งและเลขช่อง Hotbar จำนวนไอเทม และการป้องกันเมื่อถือของที่เมาส์ ตรวจภาพหน้าต่าง Windows ด้วยบอทจำลอง 1450×780, 960×620, 360×740 และกล่อง 6 แถวที่ 1100×650 ใน desktop/target/bag-ui-*.png ยังไม่ได้ทดสอบการใช้ของ การคลิกที่เป้าหรือการย้ายของกับเซิร์ฟเวอร์ Minecraft จริงในรอบนี้


## รูปไอเทมในกระเป๋า (30 ธันวาคม 2026)

- หน้ากระเป๋า native ใช้รหัสไอเทมและ item_model สำหรับรูปในทุกช่องรวมถึงของติดเมาส์ เก็บชื่อที่เซิร์ฟเวอร์ตั้งไว้ตรงคำอธิบายเมื่อชี้เมาส์และรายการที่ถืออยู่ ยังคงจำนวน แถบความทนทาน และชื่อย่อสำรอง
- อ่านภาพและข้อมูลโมเดลใน ZIP จาก DisIsCraft-items.zip ข้าง EXE ก่อน จากนั้นใช้ไฟล์เกม Java ใน %APPDATA%\.minecraft\versions โดยเลือก 26.4.1 ก่อน อ่านเฉพาะในหน่วยความจำผ่านเธรดเบื้องหลัง แคชสูงสุด 512 รายการที่ขนาดไม่เกิน 64×64 ต่อภาพ ปล่อยไฟล์เมื่อไม่มีคำขอใหม่ 15 วินาที ไม่ดาวน์โหลดหรือฝังภาพจากเกมใน EXE
- ผลจริงในเครื่อง รันเทสต์ที่ต้องมีไฟล์เกมแยก 2/2 ผ่าน ตรวจไอเทมจาก Fabric 26.4.1.jar พบภาพที่มีพิกเซลมองเห็นได้ 1,685/1,685 รายการเมื่อยกเว้น air การนับนี้ไม่ได้ตรวจว่าภาพตรงกับเกมทุกพิกเซล ใช้ภาพนิ่ง รูปทรงบางอย่างประกอบแบบย่อ สี สกินและโมเดลพิเศษอาจต่างจากเกม ตรวจการวาดภาพจริงร่วมกับข้อมูลช่องจำลอง 5 ชนิดที่ตั้งชื่อเดียวกัน
- ผลบิลด์จริง cargo build --locked --release ของ desktop และ npm.cmd run build ผ่าน คัดลอก DisIsCraft-Items.exe (18,680,832 ไบต์ รุ่น 1.1.0) ตรวจ SHA256 ตรงกับไฟล์บิลด์ 06682C4F8D553597DD0BB51A5D02C79EDF3865CF76579CCD0CBFCDAA5C291D2E เก็บ EXE เดิมไว้ ไม่เปลี่ยนโปรโตคอลหรือ packet ID ไม่ push/tag/เผยแพร่
- ผลเทสต์ทั่วไปและจำลอง core ผ่าน 3/3 และ desktop release ผ่าน 37/37 (อีก 2 รายการรันแยกตามข้างต้น) ใช้ ZIP จำลองตรวจลำดับแพ็ก การเลือกโมเดล เฟรมแรก การวาดบล็อก และกรณีภาพเสียหรือขนาดเกิน เครือข่ายใช้ mock/loopback ตรวจภาพหน้าต่าง Windows ด้วยบอทจำลองและรูปจากเกมในเครื่อง 1450×780, 960×620, 360×740 และกล่อง 6 แถวที่ 1100×650 ใน desktop/target/item-ui-*.png ไม่ได้ทดสอบกับเซิร์ฟเวอร์ Minecraft จริงในรอบนี้


## เมนูเซิร์ฟเวอร์จากหน้ากระเป๋า (30 ธันวาคม 2026)

- เปิดรับกล่องโต้ตอบของเกมด้วย Interests::DIALOGS และใช้ API ของ Ghast แยกจากหน้าต่างช่องไอเทม เมื่อเซิร์ฟเวอร์เปิดหน้าต่างให้บอทที่เลือกจะแสดงเมนูกลางหน้ากระเป๋า กดไอเทมหรือปุ่มได้ ย่อเพื่อจัดของ ขยายหรือปิดในเกมได้ คำสั่งที่เกมขอให้ยืนยันต้องกดส่งอีกครั้ง รองรับปุ่มทั่วไป ยังไม่รองรับการกรอกฟอร์มหรือเปิดลิงก์
- ใช้เข็มทิศที่ตั้งชื่อพิเศษด้วยปุ่มใช้งาน หากเป้าตรงหน้าเป็นบล็อกหรือเอนทิตี บอทพยายามเงยหาที่ว่างก่อนกดหนึ่งครั้งแล้วคืนมุมเมื่อปิดหน้าต่าง ตรวจชนิดไอเทมกับช่องถือก่อนใช้ ทิ้งคลิกในคิวที่เป็นของหน้าต่างก่อนหน้า รับสถานะจาก TickView::outbound ของไคลเอนต์ แจ้งเมื่อผ่าน 80 ติ๊กแล้วยังไม่ได้รับเมนู โดยไม่คลิกซ้ำอัตโนมัติ
- ผลจริงในเครื่อง บิลด์ Windows release แบบ locked และ npm.cmd run build ผ่าน คัดลอก DisIsCraft-Menu.exe (18,804,736 ไบต์ รุ่น 1.1.0) ตรวจ SHA256 ตรงกับไฟล์บิลด์ 4297D419FD13F921FA784363CF9290E26806A2105D73AEBE68838A39FD862EEA เทสต์ที่ใช้ไฟล์เกมจริงผ่าน 2/2 โหลดรูปได้ 1,685/1,685 รายการ เก็บโปรแกรมเดิมและเซสชันที่เปิดอยู่ไว้ ไม่เพิ่ม packet ID ไม่เปลี่ยนโปรโตคอล ไม่ push/tag/เผยแพร่
- ผลจำลองและเทสต์ทั่วไป core ผ่าน 3/3 desktop ผ่าน 40/40 (อีก 2 เทสต์ใช้ไฟล์เกมรันแยกด้านบน) เทสต์ egui และ Ghast จำลองหน้าต่าง 7 สถานะ 21 คลิกซ้ายช่อง 13 สร้าง ContainerClick ที่ตรงกัน ทดสอบคลิกเมนูแบบปุ่ม การยืนยันและยกเลิก และสถานะคำสั่งขาออก ภาพทดสอบ Windows ด้วยบอทจำลองอยู่ใน desktop/target/menu-ui-{wide,small,phone,chest}.png ยังไม่ได้ทดสอบกับเซิร์ฟเวอร์ Chocolate-MC จริง ยังไม่ยืนยันชนิดเมนูและสาเหตุเฉพาะเซิร์ฟเวอร์นั้น


## ปรับหน้าจอและการนำทางทั้งแอป (30 ธันวาคม 2026)

- ปรับ 11 เมนู native และแถบข้างให้มีส่วนหัวร่วมกัน รองรับหน้าต่างแคบและการจำสถานะย่อเมนู เพิ่ม Pine และ Cloud รวม 6 ชุดสี ฉากพิกเซลเฉพาะส่วนหัว 6 แบบรวมแบบเรียบ มีสภาพอากาศ 6 แบบ วาดสภาพอากาศต่อเนื่องเฉพาะเมื่อเปิดเอฟเฟกต์และเห็นฉาก ยกเว้นหน้ากระเป๋าและรุ่นแอป
- แดชบอร์ดกดกรองสถานะและค้นหาบอทได้ แยกปุ่มรายตัวออกจากการสั่งทั้งเซิร์ฟเวอร์ เปิดควบคุมหรือกระเป๋าโดยเลือกชื่อพร้อมเซิร์ฟเวอร์เสมอ เพิ่มค้นหาบันทึกและเวลานับถอยหลัง ซ่อนรหัส LAN จนกดแสดง ปรับเว็บมือถือและหน้าตรวจสถานะ Tauri ใช้ CSS ร่วมกัน
- ผลจริงในเครื่อง บิลด์ cargo build --locked --release --manifest-path desktop/Cargo.toml และ npm.cmd run build ผ่าน คัดลอก DisIsCraft-Modern.exe ขนาด 18,853,376 ไบต์ รุ่น 1.1.0 ตรวจ SHA256 ตรงกับไฟล์บิลด์ 88DCB81E0067D07C0168027D00A5CB69C174CDB59D39C27CC5A65031C6A6D3E2 เทสต์ที่ต้องใช้เกมในเครื่องผ่าน 2/2 พบไอคอน 1,685/1,685 รายการ ไม่แก้เลขรุ่น โปรโตคอล หรือ packet ID เก็บ EXE เดิมและโปรไฟล์จริงไว้ ไม่ push/tag/เผยแพร่
- เทสต์ทั่วไปและจำลอง cargo test --manifest-path core/Cargo.toml ผ่าน 3/3 และ cargo test --locked --release --manifest-path desktop/Cargo.toml ผ่าน 44/44 อีก 2 รายการใช้ไฟล์เกมทดสอบแยกตามด้านบน เครือข่ายในเทสต์เป็น mock และ TCP loopback ตรวจความกว้างทุกเมนูที่ 360, 480, 760, 810, 960, 1120 และ 1440 จุด พบแดชบอร์ดล้นที่ 360 ในรอบแรก แก้แล้วผ่านครบ ตรวจคลิกตัวกรอง เมนูเล็ก แถบข้าง ธีมและการเลือกบอทชื่อซ้ำต่างเซิร์ฟเวอร์
- ภาพทดสอบจาก Windows ด้วยข้อมูลจำลอง 1250×790, 960×620 และ 360×740 อยู่ใน desktop/target/modern-preview.html รวมภาพจาก Edge ในกรอบ 360 พิกเซล เว็บมือถือใช้ fetch จำลองทดสอบเชื่อมต่อ ค้นหา สั่งเริ่มและตัดการเชื่อมต่อ หน้าตรวจสถานะใช้ไฟล์จาก Vite build ยังไม่ได้เชื่อมต่อเซิร์ฟเวอร์ Minecraft จริงหรือโทรศัพท์จริงในรอบนี้


## รุ่น 2.0.0 ก่อนเปลี่ยนระบบ LAN (30 ธันวาคม 2026)

- ผู้ใช้สั่ง push แท็ก 2.0.0 เป็นจุดเก็บ UI ก่อนพัฒนา LAN ใหม่ ใช้ชื่อ v2.0.0 ตามรูปแบบของ workflow และตัวอัปเดต เปลี่ยนเลขแอปใน manifest และ lockfile ไม่มีการเปลี่ยนเลขโปรโตคอล รุ่นนี้ยังใช้รหัสเชื่อมต่อเว็บแบบเดิม
- ผลในเครื่อง npm.cmd run build ผ่าน เทสต์ใช้ไฟล์เกมในเครื่องผ่าน 2/2 พบรูป 1,685/1,685 รายการ
- ผลอัตโนมัติและจำลอง core 3/3 และ desktop release 44/44 ผ่าน รวม loopback และการทดสอบ UI สคริปต์ updater.ps1 ผ่านด้วยข้อมูลและการเปิดโปรแกรมจำลอง ไม่ได้ทดสอบกับเซิร์ฟเวอร์เกมจริง


- ส่งแท็ก v2.0.0 แล้วที่ commit 7b2e7417e9c986fe417edd4a1359146d03ec2595 การตรวจอนุมัติอัตโนมัติปฏิเสธการส่ง main พร้อมแท็กเพราะผู้ใช้สั่งเฉพาะแท็ก จึงส่งเฉพาะแท็ก ตรวจสอบ GitHub Actions 52783998627 สำเร็จ พบ EXE สองชื่อและไฟล์ SHA256 คู่กันบน https://github.com/watggwp/DisIsCraft/releases/tag/v2.0.0

## เว็บควบคุม LAN หลังแท็ก v2.0.0 (31 ธันวาคม 2026)

- เปลี่ยนเว็บสั่งเริ่มและหยุดเป็นการวาด UI จาก Dashboard เดียวกันทั้ง 11 เมนูผ่าน WebGL 2 แยกหน้าจอ การเลือกบอท ฟอร์มเพิ่มบอท ตัวกรอง ไฟล์สำรอง และการลากของ ใช้บอทและการตั้งค่าร่วมกัน รองรับเมาส์ คีย์บอร์ด และสัมผัสบนจอแคบ อุปกรณ์เปิดไฟล์หรือรับไฟล์สำรองในเบราว์เซอร์ และยืนยันก่อนนำเข้า
- เปิดด้วยพอร์ตที่กำหนด ค่าเริ่มต้น 8765 เลือก IPv4 ของเครื่องเองได้ ใช้ HTTP บนเครือข่ายส่วนตัวที่เชื่อถือได้ เครื่องหลักต้องอนุญาต IP ภายใน 45 วินาทีโดยไม่กรอกรหัสผ่าน เชื่อมต่อทีละอุปกรณ์ ตัดสิทธิ์เมื่อขาดการติดต่อ 90 วินาที เครื่องหลักปิดเว็บหรือถอนสิทธิ์ได้และไม่เปิดเว็บอัตโนมัติเมื่อเริ่มแอป ข้อมูล HTTP ไม่เข้ารหัส และผู้ได้รับอนุญาตสำรองรหัสเกมได้หากเลือกให้รวมรหัส
- ผลจริงในเครื่อง npm.cmd run build และ cargo build --locked --release --manifest-path desktop/Cargo.toml ผ่าน คัดลอกไฟล์ DisIsCraft-LAN.exe ขนาด 18,734,080 ไบต์ รุ่น 2.0.0 ตรวจ SHA256 ตรงกับไฟล์บิลด์ DC1A6339EEAFE1E59070FE011F20730A1ED2C2C9C02CDD69B827D109EE283D92 พบไฟล์หน้าเว็บและส่วนอนุญาตใน EXE ตรวจ installed_icons กับไฟล์เกมจริงผ่าน 2/2 พบ 1,685/1,685 รายการ
- อัตโนมัติและจำลอง cargo test --manifest-path core/Cargo.toml ผ่าน 3/3 และ cargo test --locked --release --manifest-path desktop/Cargo.toml ผ่าน 48 รายการ อีก 3 รายการรันแยก คือไอคอน 2 รายการและเว็บทดสอบ loopback 1 รายการ ตรวจสิทธิ์ IP และ Origin การปฏิเสธ การหมดเวลา การส่งเฟรมซ้ำ การถอนสิทธิ์ การปิดพอร์ต การนำเข้าไฟล์ และการวาดทั้ง 11 หน้าในขนาด 360 กับ 1250 จุด
- เปิด Edge headless บน 127.0.0.1 ด้วยโปรไฟล์ทดสอบและบอทจำลอง อนุมัติอัตโนมัติเฉพาะใน test fixture ตรวจแดชบอร์ด กระเป๋า ควบคุมผ่านเว็บ บันทึกระบบ เมนูมือถือ การแตะ พิมพ์คำค้นไทย และตัดการเชื่อมต่อ ผ่านที่ 1250×830 และจำลองจอ 390×800 ภาพอยู่ใน desktop/target/lan-*.png ยังไม่ได้ทดสอบข้ามอุปกรณ์จริงผ่าน LAN หรือเชื่อมเซิร์ฟเวอร์ Minecraft จริงในรอบนี้
- คงเลขแอปและโปรโตคอลเดิม ไม่มีการแก้ packet ID ไม่ได้ push หรือติดแท็กงาน LAN หลัง v2.0.0

## เตรียมเผยแพร่ v2.1.0 (31 ธันวาคม 2026)

- ผู้ใช้สั่ง git push และ git tag สำหรับงาน LAN เลือกเลขแอป 2.1.0 ให้แท็กเดิม v2.0.0 คงอยู่ ปรับ manifest, lockfile, README และรายละเอียด Release เฉพาะรุ่นแอป ไม่เปลี่ยนเลขโปรโตคอล Minecraft
- ผลในเครื่อง npm.cmd run build ผ่าน ตรวจ metadata ของ desktop เป็น 2.1.0 และทดสอบ installed_icons ผ่าน 2/2 พบไอคอนจากไฟล์เกมที่ติดตั้ง 1,685/1,685 รายการ
- ผลอัตโนมัติและจำลอง cargo test --manifest-path core/Cargo.toml ผ่าน 3/3 และ cargo test --locked --release --manifest-path desktop/Cargo.toml ผ่าน 48 รายการ ข้ามตามค่าเริ่มต้น 3 รายการ (ไอคอน 2 รายการรันแยกข้างต้น และ Edge loopback ที่ตรวจไว้ก่อนเปลี่ยนเลขรุ่น) เทสต์ updater.ps1 ผ่านด้วยเครือข่ายและการเปิดโปรแกรมจำลอง ยังไม่ได้ทดสอบกับมือถือผ่าน LAN หรือเซิร์ฟเวอร์ Minecraft จริง

- เมื่อผู้ใช้ยืนยันการส่ง main และแท็ก v2.1.0 แล้ว ตรวจ refs บน GitHub ตรงกับ 509c3d1 ทั้งคู่ งาน GitHub Actions 52873281281 สำเร็จ เผยแพร่ไฟล์ Windows และตรวจไฟล์ SHA256 ทั้งสองชื่อตรงกับ digest บน GitHub

## เปิด LAN หลายเครื่องโดยไม่ต้องขออนุญาต (31 ธันวาคม 2026 หลัง v2.1.0)

- ผู้ใช้ขอให้เปิด URL แล้วเข้าได้ทันทีหลายเครื่อง แอปยังปิดเว็บเมื่อเริ่มใหม่ เมื่อเปิดเว็บจะแยกเซสชันตามแท็บแม้ IP เดียวกัน จำกัด 16 แท็บพร้อมกันเพื่อจำกัดหน่วยความจำที่ใช้เก็บภาพของแต่ละหน้า แยกคิวคำสั่ง ร่างแชต คำสั่งตามรอบที่ยังไม่ส่ง และค่าเวลาที่ยังไม่ได้ยืนยัน ดู IP กับเลขแท็บและตัดแยกได้ที่เครื่องหลัก ตัดแล้วเปิด URL ใหม่ได้ ปิดเว็บเพื่อหยุดทั้งหมด
- ทุกเครื่องที่เข้าถึงพอร์ต LAN สามารถสั่งบอทได้ผ่าน HTTP ไม่เข้ารหัส ใช้เฉพาะ LAN ที่ไว้ใจได้ ปิดการส่งออกรหัสเกมจากเว็บเป็นค่าเริ่มต้น เครื่องหลักเลือกเปิดสำหรับรอบนั้นได้ ไม่เปลี่ยนรุ่นแอปหรือเลขโปรโตคอล ไม่ push/tag งานนี้
- ผลในเครื่อง npm.cmd run build และ cargo build --locked --release --manifest-path desktop/Cargo.toml ผ่าน ไฟล์ DisIsCraft-LAN-Multi.exe ขนาด 18,743,808 ไบต์ เลขแอป 2.1.0 SHA256 ตรงกับไฟล์บิลด์ 2477233845D6E328FB274FA9C725B74772CABD92AEDB2246070622D0D4C1E9E1 ทดสอบ installed_icons ผ่าน 2/2 พบรูปจากเกมที่ติดตั้ง 1,685/1,685 รายการ
- ผลอัตโนมัติและจำลอง พบข้อจำกัดเดิม HTTP 409 ที่แท็บที่สองก่อนแก้ หลังแก้ cargo test --manifest-path core/Cargo.toml ผ่าน 3/3 และ cargo test --locked --release --manifest-path desktop/Cargo.toml ผ่าน 48 รายการ ข้าม 3 รายการที่รันแยก (ไอคอน 2 และ Edge loopback 1) ทดสอบขอบเขต 16 เซสชัน การหมดเวลา การส่งเฟรมพร้อมกัน และการตัดเฉพาะแท็บรวมถึงคำสั่งที่รอคิว
- ทดสอบ Edge แยกสองแท็บพร้อมกันบน 127.0.0.1 ในเครื่องเดียวด้วยบอทจำลอง เปิด URL โดยไม่ต้องคลิกทั้งสองแท็บ หนึ่งแท็บหน้า LAN 1250×830 อีกแท็บหน้าบันทึกระบบจำลองจอมือถือ 390×800 ตัดแท็บหลังแล้วแท็บแรกทำงานต่อ ตัวนับเปลี่ยนจาก 2 เป็น 1 ภาพอยู่ใน desktop/target/lan-multi-*.png ยังไม่ได้ทดสอบข้ามเครื่องจริงหรือเชื่อมต่อเซิร์ฟเวอร์ Minecraft จริง
