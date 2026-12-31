# ขอบเขตลิขสิทธิ์และรายการตรวจสำหรับ Windows

[LICENSE](LICENSE) ใช้เฉพาะส่วนของเจ้าของ DisIsCraft การตรวจนี้อ่านข้อมูลกำกับ dependency และตรวจแหล่งที่มาของไฟล์ในโครงการ การตรวจสิทธิ์และประกาศที่ต้องแนบกับชุดแจกจริงยังค้างอยู่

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

ก่อนเผยแพร่ ให้ตรวจแพ็กเกจที่ถูกลิงก์จริงและรวบรวมข้อความลิขสิทธิ์ ใบอนุญาตและ NOTICE ที่เกี่ยวข้องให้ครบ รวมฟอนต์ใน epaint_default_fonts ด้วย ช่องไฟล์ว่างหมายถึงตัวตรวจไม่พบไฟล์ประกาศในตำแหน่งที่สแกน ต้องตรวจซอร์สของรุ่นที่ล็อกไว้เพิ่มเติม ห้ามใช้ CSV แทนข้อความใบอนุญาตฉบับเต็ม
