# Membuat database dan tabel PostgreSQL

1. Jika database belum ada, jalankan `01_create_database.sql` dari koneksi ke
   database `postgres`. Aktifkan autocommit; `CREATE DATABASE` tidak boleh berada
   di transaction block. Nama **Helpdesk** memakai huruf H besar.
2. Ganti koneksi/query editor ke database **Helpdesk**.
3. Jalankan **seluruh** `02_helpdesk_schema.sql` sebagai satu script. Script
   membuat schema `helpdesk`, dua belas tabel, enam role awal, dan sepuluh menu.

Untuk database yang sudah dipakai, cukup jalankan seluruh
**04_master_aplikasi_ts_helpdesk.sql** pada database **Helpdesk**. Script ini
membuat dua tabel dan mendaftarkan kedua menu tanpa menghapus data lama.
Migrasi modul ini tidak dijalankan otomatis saat aplikasi dinyalakan.

Untuk menambahkan Knowledge pada database yang sudah memiliki Master Aplikasi,
jalankan seluruh **05_knowledge.sql**. Tabel `helpdesk.knowledge` menyimpan
referensi aplikasi, judul, isi panjang dengan format bold, pembuat/pengubah dan
waktu dibuat/diubah. Menu ikut didaftarkan. Lihat `docs/KNOWLEDGE.md`.

| Tabel | Kegunaan |
| --- | --- |
| `helpdesk.users` | Master pengguna, hash password lokal, status aktif, dan role. |
| `helpdesk.roles` | Master role: Super Admin, Teknisi, Pembaca, dan role tambahan. |
| `helpdesk.menus` | Master nama/alamat menu, grup, urutan, dan status aktif. |
| `helpdesk.permissions` | Izin Tampil, Baca, dan Edit per pasangan role/menu. |
| `helpdesk.sessions` | Hash token login, token CSRF, dan waktu kedaluwarsa. |
| `helpdesk.login_attempts` | Pembatasan percobaan login gagal per email. |
| `helpdesk.schema_migrations` | Versi migrasi database yang sudah diterapkan. |
| `helpdesk.applications` | Master kode unik, nama, dan status aktif aplikasi. |
| `helpdesk.ts_helpdesk` | Aplikasi, trouble, troubleshooting, pembuat/pengubah, dan waktu pencatatan. |
| `helpdesk.knowledge` | Judul dan isi knowledge berdasarkan aplikasi, pembuat/pengubah, serta waktunya. |
| `helpdesk.tickets` | Pengajuan permintaan/keluhan, status approval, penanggung jawab dan penyelesaian. |
| `helpdesk.ticket_events` | Jejak pelaku, catatan dan waktu setiap transisi tiket. |

Untuk menambahkan tiket dan approval pada database yang sudah ada, jalankan
seluruh **06_ticket_workflow.sql**, setelah Master Aplikasi (SQL 04) tersedia.
Script menambahkan dua tabel, tiga menu, role SPV IT Helpdesk, Manajer IT dan
Pemohon Helpdesk. Lihat `docs/TICKETS.md` untuk pengaturan pengguna dan izin.
SQL modul ini tidak berjalan otomatis pada startup.

Relasi: satu role memiliki banyak user; role dan menu terhubung melalui
permissions; sesi merujuk ke user. Izin Edit/Tampil
memerlukan Baca dan ditegakkan dengan CHECK constraint. Role yang masih
digunakan user tidak dapat dihapus karena foreign key RESTRICT.

Untuk melihat tabel:

```sql
SELECT table_schema, table_name
FROM information_schema.tables
WHERE table_schema = 'helpdesk' AND table_type = 'BASE TABLE'
ORDER BY table_name;
```

Contoh membaca master:

```sql
SELECT id, name, description FROM helpdesk.roles ORDER BY id;
SELECT id, name, path, section, position FROM helpdesk.menus ORDER BY position;
```

Super Admin (role ID 1) mendapatkan akses penuh dari aturan aplikasi. Role ini
tidak membutuhkan baris izin per menu. Teknisi dan Pembaca awalnya hanya
memiliki izin Tampil/Baca pada Ringkasan.

SQL tidak memasukkan password plaintext atau akun admin dengan password tetap.
Aplikasi akan membuat akun admin saat pertama dijalankan ketika tabel users
masih kosong. Kredensial awal PostgreSQL ditulis ke
`.local/bootstrap-postgres-admin.txt`. Password yang diminta PostgreSQL untuk
koneksi database berbeda dari password login pengguna aplikasi.

`02_helpdesk_schema.sql` diekspor dari file pada `migrations/`. Setelah
mengubah migrasi, buat ulang dengan `./scripts/export-schema.ps1`.
CREATE IF NOT EXISTS tidak mengubah struktur tabel lama yang berbeda; perubahan
struktur berikutnya memerlukan migrasi ALTER tersendiri.

## Menghapus tabel SSO dari database lama

Jalankan seluruh [11_remove_sso.sql](11_remove_sso.sql) hanya pada database dan
schema yang dikhususkan untuk proyek login lokal. Script menggunakan schema
`helpdesk`. Untuk schema lain, sesuaikan nama schema pada script dengan
`PGSCHEMA` proyek ini. Jika proyek SSO dan proyek login lokal masih memakai
schema yang sama, siapkan schema terpisah lebih dahulu.

Script menghapus enam tabel integrasi dalam satu transaksi dan mengakhiri sesi
yang tercatat sebagai sesi SSO atau terkait dengan akun yang pernah ditautkan.
Data pengguna, role, izin lokal, tiket, dan catatan helpdesk dipertahankan.
Pengguna yang belum punya password lokal memerlukan password dari administrator.
