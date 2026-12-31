อ่าน PROGRESS.md ก่อนเริ่ม รัน cargo test --manifest-path core/Cargo.toml และ npm.cmd run build หลังแก้ส่วนที่เกี่ยวข้อง แยกเลขโปรโตคอลจากเลขรุ่นแอป ยืนยัน schema ของแต่ละสถานะจาก minecraft-data ก่อนเพิ่ม packet ID บันทึกผลจริงแยกจาก mock ผู้ใช้เป็นคนสั่ง push tag และเผยแพร่

## เริ่ม session และทำงานต่อ
อ่าน CURRENT CHECKPOINT ด้านบน PROGRESS.md, WORK_PLAN.md และ README.md ก่อนแก้ ตรวจ git log -5 --oneline --decorate, git status --short --branch, git diff และ git diff --cached เปิดไฟล์จริงและทวนผลเทสต์ก่อนทำต่อ ห้ามเริ่มใหม่หรือทำงานที่ผ่านแล้วซ้ำโดยไม่มีเหตุผล
อัปเดต WORK_PLAN.md และ CURRENT CHECKPOINT หลังแต่ละงาน หลังเทสต์ ก่อนงานยาว และก่อน/หลัง local commit ระบุ HEAD ณ ตอนบันทึกและขั้นถัดไป เก็บประวัติเดิม แยกผล Windows จริง, mock, ยังไม่ทดสอบ
ใช้ feature branch รักษา main และงานค้างเดิม ห้าม stash ลบ ทับ หรือ stage งานผู้อื่น หากซ้อนจนแยกไม่ได้ให้พักเฉพาะส่วนนั้น ตรวจ staged diff ห้ามรวม secret, binary, cache หรือไฟล์ส่วนตัว ทดสอบก่อน commit แยกตามงาน เมื่อขอย้อนให้ตรวจ dependency แล้วเสนอ git revert ห้าม reset --hard เปลี่ยนรุ่น push tag หรือเผยแพร่เอง
