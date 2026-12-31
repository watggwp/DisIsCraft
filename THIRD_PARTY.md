# ขอบเขตลิขสิทธิ์และรายการตรวจสำหรับ Windows

[LICENSE](LICENSE) ใช้เฉพาะส่วนของเจ้าของ DisIsCraft การตรวจนี้อ่านข้อมูลกำกับ dependency และตรวจแหล่งที่มาของไฟล์ในโครงการ เจ้าของยังต้องยืนยันสิทธิ์ของโลโก้และตรวจเอกสารที่แนบมากับชุดแจกจริงก่อนเผยแพร่

| ส่วน | สิ่งที่ตรวจพบ |
| --- | --- |
| core | ไม่มี crate ภายนอก |
| desktop | Cargo metadata สำหรับ Windows x64 มี 286 แพ็กเกจภายนอก รวม build และ test dependencies กลุ่ม ghast ระบุ MIT OR Apache-2.0 มี crate ที่ระบุ BSD, ISC, Unicode-3.0, BSL-1.0, Zlib และ CC0-1.0 ด้วย |
| ฟอนต์ | [Noto Sans Thai](desktop/licenses/NotoSansThai-OFL.txt) ฝังใบอนุญาตในแอปและเปิดผ่านเว็บ LAN ได้ที่ /OFL.txt ส่วน epaint_default_fonts มีไฟล์เงื่อนไขใน fonts สำหรับ Hack, emoji-icon-font, NotoEmoji และ Ubuntu |
| React/Tauri | npm lock มี 84 รายการรวม optional packages ส่วน src-tauri มี 224 แพ็กเกจภายนอกใน Windows metadata รวม cssparser, cssparser-macros, dtoa-short, option-ext และ selectors ที่ระบุ MPL-2.0 ต้นแบบนี้แยกจากแพ็กเกจ native |
| ภาพและไอคอน | assets/Generate-Icons.ps1 ใช้ assets/logo.png สร้าง icon ต้องให้เจ้าของยืนยันสิทธิ์ต้นฉบับก่อนแจก ห้ามถือว่าทุกภาพที่อยู่ใน repo อยู่ภายใต้ LICENSE โดยอัตโนมัติ |
| ไอเทม | item_icons.rs อ่านจากเครื่องผู้ใช้ เช่น JAR หรือ DisIsCraft-items.zip ไม่รวมไฟล์เกมหรือ resource pack ในแพ็กเกจแจก |

นับ ghast-auth 0.9.4 ใน desktop/vendor เป็น dependency ภายนอก [แพตช์ในเครื่อง](desktop/vendor/ghast-auth/PATCH.md) เปลี่ยนไปใช้ rsa 0.10.0 เพื่อจัดการ [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html) โดยคง [MIT](desktop/vendor/ghast-auth/LICENSE-MIT) และ [Apache-2.0](desktop/vendor/ghast-auth/LICENSE-APACHE) ของต้นทางไว้

ผล cargo audit 0.23.0 หลังเปลี่ยน dependency ไม่พบช่องโหว่ใน core, desktop และ src-tauri เมื่อใช้ฐานข้อมูล ccd639aa ยังมีคำเตือนเรื่อง [paste](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) และ [ttf-parser](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) ใน desktop/Cargo.lock โดย cargo tree สำหรับ Windows x64 ไม่พบ paste ในกราฟที่ใช้งาน ส่วน ttf-parser มาจาก ab_glyph และ epaint ให้ติดตามรุ่นที่เป็นทางเลือกของ upstream ต่อไป

รัน `python desktop/tests/licenses.py` เพื่อสร้าง `desktop/target/third-party/dependencies.csv` จาก lockfile ทั้งสามและ npm บนเครื่อง ข้อมูลนี้รวมแพ็กเกจที่อาจไม่ได้ถูกลิงก์เข้า EXE ด้วย ใช้ตรวจชื่อ เวอร์ชัน และใบอนุญาตที่ประกาศ

## เอกสารแนบในชุดแจก

รัน `python desktop/tests/windows_notices.py` เพื่อสร้าง `desktop/target/third-party/THIRD-PARTY-NOTICES.txt` สำหรับ Windows x64 ตาม cargo tree แบบ normal จาก lockfile ปัจจุบัน 205 แพ็กเกจ พร้อมข้อมูล minecraft-data และ Noto Sans Thai รวมข้อความไม่ซ้ำ 150 ชุด ครอบคลุมฟอนต์จาก epaint_default_fonts ด้วย Workflow แนบไฟล์นี้และ DisIsCraft-LICENSE.txt พร้อม EXE เมื่อเจ้าของสั่งเผยแพร่

บางแพ็กเกจไม่ใส่ไฟล์ใบอนุญาตหลักไว้ใน crate จึงคัดลอกข้อความจากต้นทางที่ revision ตรงกับ .cargo_vcs_info.json มาเก็บใน desktop/licenses ได้แก่ [egui และ crate ที่เกี่ยวข้อง](https://github.com/emilk/egui/blob/1669e52a7ccfc3489c1b0999b9ed48894a0b3887/LICENSE-MIT), [profiling](https://github.com/aclysma/profiling/blob/8271551172eb6fa4cba47369aedd93790c623df9/LICENSE-MIT) และ [clipboard-win](https://github.com/DoumanAsh/clipboard-win/blob/f5c82a7986ab40b61fc11969cdc10a243e73c175/LICENSE) ตัวสร้างเอกสารจะหยุดหาก revision ของแพ็กเกจเหล่านี้เปลี่ยน หรือไม่พบข้อความที่ต้องใช้ ให้ตรวจใหม่ก่อนออกชุดแจกเมื่อเปลี่ยน dependency

## ข้อมูลเกมในรุ่น 2.3.0

ตารางแพ็กเก็ตและข้อมูลบล็อก เอนทิตี ไอเทม กับรูปแบบ component ใน desktop/src/legacy สร้างจาก [PrismarineJS minecraft-data](https://github.com/PrismarineJS/minecraft-data#license) ผ่าน [แพ็กเกจ 3.120.0](https://www.npmjs.com/package/minecraft-data/v/3.120.0) ซึ่งระบุ MIT ดู [ข้อความใบอนุญาตและเครดิต](desktop/licenses/minecraft-data-MIT.txt) ที่รวมไว้ใน THIRD-PARTY-NOTICES.txt ตัวอ่านทดสอบ minecraft-protocol และไฟล์ capture สำหรับทดสอบของ Ghast ใช้ในเครื่องพัฒนาเท่านั้น ไม่มีไฟล์เกม เซิร์ฟเวอร์ หรือ texture ของ Minecraft ในตารางที่สร้าง
