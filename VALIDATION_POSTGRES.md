# Status PostgreSQL

Tanggal: 17 November 2026.

Pembaruan SSO: implementasi Keycloak, migrasi tabel ke-9, tes integrasi database,
dan 11 skenario browser telah selesai. Lihat `VALIDATION_SSO.md` untuk hasil
terbaru serta batas verifikasi akun perusahaan. Catatan di bawah berasal dari
fase koneksi PostgreSQL sebelum implementasi SSO.

## Pembaruan: Trust server certificate untuk development

Pengguna mengonfirmasi bahwa koneksi DBX memakai Trust server certificate /
verifikasi sertifikat dimatikan. Konfigurasi aplikasi development kini disamakan
secara eksplisit melalui `PGSSLMODE=require` dan
`PGSSL_TRUST_SERVER_CERTIFICATE=true` pada `.env` lokal. TLS tetap digunakan.
Default pada contoh konfigurasi tetap false; `verify-full` menolak flag trust.

- Clippy dengan `-D warnings`: lulus.
- Tes unit: 2 lulus, mencakup password/CSRF dan aturan konfigurasi TLS.
- Build aplikasi: lulus.
- `--check-db` di luar sandbox: koneksi ke database Helpdesk berhasil.
- Startup aplikasi: berhasil pada `http://127.0.0.1:3000`.
- Bootstrap admin PostgreSQL: berhasil; kredensial acak tersimpan di
  `.local/bootstrap-postgres-admin.txt`.
- Pengujian HTTP dengan cookie dan CSRF: login admin berhasil; GET Ringkasan,
  Master User, Master Role, Master Menu, dan Profil menghasilkan HTTP 200.
- Logout: berhasil; sesi pemeriksaan diakhiri.
- Ditemukan dan diperbaiki panic saat shutdown: connection pool PostgreSQL sinkron
  kini dipertahankan sampai runtime Tokio selesai, lalu ditutup di luar runtime.
  Startup ulang, GET `/login` HTTP 200, dan penghentian Ctrl+C diuji kembali;
  tidak ada panic/backtrace pada penghentian sesudah perbaikan.
- Tes integrasi database terisolasi dan suite browser lengkap pada PostgreSQL
  belum dijalankan; pemeriksaan kali ini berfokus pada TLS, startup, dan login.

Tidak ada perubahan ke trust store Windows. Koneksi dengan identitas server
terverifikasi tetap tersedia melalui flag trust false serta CA/hostname valid.

## Riwayat sebelum pengaturan DBX disamakan

- Kompilasi driver PostgreSQL, pool, handler, model, dan UI: berhasil.
- Clippy seluruh target dengan `-D warnings`: berhasil.
- Format Rust: diperiksa dengan rustfmt.
- Tes password/CSRF: 1 lulus, 0 gagal.
- Tes integrasi PostgreSQL: tersedia di `tests/postgres.rs`, belum dijalankan;
  secara default diabaikan sampai koneksi server dipercaya.
- Tes browser pada PostgreSQL: belum dijalankan. Hasil versi SQLite di
  `VALIDATION.md` adalah bukti historis, bukan hasil PostgreSQL.
- Script mandiri tabel: `sql/02_helpdesk_schema.sql`, diekspor dari migrasi
  001 dan 002. Ditinjau sebagai PostgreSQL SQL, belum diterapkan pada server.
- Script database: `sql/01_create_database.sql`; jalankan hanya jika Helpdesk
  belum ada dan di luar transaksi.
- Jangkauan TCP `192.168.200.123:5000`: berhasil.
- Server menolak koneksi tanpa TLS dengan pesan `SSL required`.
- Koneksi TLS di luar sandbox mencapai pemeriksaan sertifikat, lalu ditolak
  karena rantai CA belum dipercaya oleh Windows.
- `PGSSLROOTCERT` sudah didukung untuk memasok CA PEM. Sertifikat dan hostname
  tetap diverifikasi; validasi tidak dinonaktifkan.
- Tidak ada CREATE/INSERT/UPDATE/DELETE yang dijalankan pada server development
  dalam sesi ini. Tidak ada database, schema, tabel, atau akun remote yang dibuat.

Tindakan berikutnya: pengguna dapat menjalankan SQL dari editor PostgreSQL yang
sudah terhubung. Untuk menguji aplikasi, konfigurasi file CA dan hostname yang
sesuai sertifikat terlebih dahulu, lalu `./run.ps1 db-check`. Setelah koneksi
siap, `./run.ps1 migrate` atau startup aplikasi akan menerapkan schema/bootstrap.

Layout tetap menggunakan arah visual yang sebelumnya disetujui. Perubahan UI
hanya menambahkan pilihan role wajib pada form user; desain dan hasil pengujian
layout historis tercatat di DESIGN.md dan VALIDATION.md. Koneksi PostgreSQL serta
SSO tidak dinyatakan selesai atau lulus end-to-end.
