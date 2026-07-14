# วิธี Build โปรแกรมติดตั้ง Windows

## ทางที่แนะนำ: GitHub Actions

อัปโหลดโปรเจกต์ขึ้น GitHub จากนั้นเปิดแท็บ Actions และรัน workflow `Build Windows Installer` เมื่อสร้าง tag `v0.2.0` ระบบจะสร้าง Draft Release พร้อมไฟล์ `.exe` และ `.msi`

## Build ในเครื่อง

ติดตั้ง Node.js 20+, Rust, Microsoft C++ Build Tools (Desktop development with C++) และ WebView2 จากนั้นรัน:

```powershell
npm install
npm run desktop:build
```

หาก MSI แจ้งปัญหา VBSCRIPT ให้เปิด Windows Optional Features และเปิด VBSCRIPT หรือ Build เฉพาะ NSIS:

```powershell
npm run tauri build -- --bundles nsis
```

## SmartScreen

Installer ที่ยังไม่ได้ Code Sign อาจแสดงคำเตือน Windows SmartScreen การทดลองภายในร้านสามารถกด More info > Run anyway ได้ แต่เมื่อนำไปแจกภายนอกควรซื้อ Code Signing Certificate
