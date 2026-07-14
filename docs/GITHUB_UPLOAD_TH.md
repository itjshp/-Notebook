# วิธีนำขึ้น GitHub และดาวน์โหลด Installer

1. สร้าง Repository ใหม่ใน GitHub
2. แตกไฟล์ ZIP แล้วอัปโหลดไฟล์ทั้งหมด โดยต้องมีโฟลเดอร์ `.github`
3. Commit และ Push เข้า branch `main`
4. เปิดแท็บ **Actions** เลือก **Build Windows Installer**
5. กด **Run workflow**
6. เมื่อ Build ผ่าน ให้เปิดผลการทำงานและดาวน์โหลดไฟล์ในหัวข้อ **Artifacts**

เมื่อพร้อมทำรุ่น Release:

```powershell
git tag v0.2.0
git push origin v0.2.0
```

GitHub จะสร้าง Draft Release พร้อมไฟล์ติดตั้ง `.exe` และ `.msi`
