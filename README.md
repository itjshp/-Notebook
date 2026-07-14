# Notebook Valuation Desktop v0.2

ระบบประเมินราคารับซื้อ/รับจำนำ Notebook สำหรับทดลองใช้งานในร้าน รองรับทั้งเว็บและโปรแกรมติดตั้ง Windows

## ความสามารถในรุ่นนี้

- ตรวจจับหมวดจาก CPU, GPU, ยี่ห้อ และรุ่น
- รองรับเครื่องสเปกต่ำโดยลดเพดานตาม RAM, HDD/eMMC, อายุ และการรองรับ OS
- กรณีรุ่นใหม่หรือไม่พบในฐาน ต้องกรอกราคาตลาด 3–5 รายการ
- ใช้ค่ากลางแบบตัดราคาสูง/ต่ำผิดปกติเมื่อกรอกครบ 5 รายการ
- ระบบหยุดรับเมื่อเปิดทดสอบไม่ได้ ติดล็อก ยืนยันเจ้าของไม่ได้ หรือน้ำเข้า
- รายการเสี่ยงต้องมีชื่อผู้จัดการและการอนุมัติ
- บันทึกรุ่นที่พบใหม่ไว้ในฐานข้อมูล
- Desktop ใช้ SQLite; เปิดผ่านเว็บจะใช้ Browser Storage เป็น fallback
- ส่งออก CSV และสำรอง JSON

## ทดลองแบบเว็บ

```bash
npm install
npm run dev
```

เปิด `http://localhost:1420`

## ทดลองแบบโปรแกรม Desktop

เครื่อง Windows สำหรับพัฒนาต้องมี Node.js, Rust, Microsoft C++ Build Tools และ WebView2

```bash
npm install
npm run desktop:dev
```

## สร้าง Installer บน Windows

```bash
npm run desktop:build
```

ไฟล์จะอยู่ใน:

- `src-tauri/target/release/bundle/nsis/` สำหรับ `.exe`
- `src-tauri/target/release/bundle/msi/` สำหรับ `.msi`

## ให้ GitHub สร้าง Installer อัตโนมัติ

1. อัปโหลดโปรเจกต์ขึ้น GitHub
2. รัน Actions > Build Windows Installer > Run workflow แล้วดาวน์โหลดไฟล์จาก Artifacts เพื่อทดสอบ
3. สำหรับสร้าง Release ให้แก้เวอร์ชันใน `package.json` และ `src-tauri/tauri.conf.json` ให้ตรงกัน
4. สร้าง Git tag เช่น `v0.2.0` แล้ว Push
5. Workflow Release Windows Installer จะสร้าง Draft Release พร้อม `.exe` และ `.msi`

## หมายเหตุการใช้งานจริง

ราคาฐานเป็นราคาเริ่มต้น ไม่ควรใช้แทนการตรวจตลาดและตรวจเครื่องจริง ควรเพิ่มระบบบัญชีผู้ใช้ รูปสินค้า เอกสารลูกค้า Audit Log และ Backup กลางก่อนใช้งานหลายเครื่องหรือหลายสาขา

## ไฟล์ช่วยรันบน Windows

- `RUN_WEB_TEST.bat` เปิดโหมดเว็บสำหรับทดสอบ
- `BUILD_WINDOWS_INSTALLER.bat` สร้าง `.exe` และ `.msi` ในเครื่อง Windows ที่ติดตั้งเครื่องมือครบแล้ว
- `docs/GITHUB_UPLOAD_TH.md` ขั้นตอนนำขึ้น GitHub แบบย่อ
