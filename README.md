# IT Helpdesk · Leptos + Axum + PostgreSQL

Fondasi aplikasi ticketing IT helpdesk: login lokal, navbar berdasarkan role,
Master User, Master Role, Master Menu, dan izin Tampil/Baca/Edit.
Master Aplikasi dan pencatatan TS Helpdesk tersedia setelah SQL modul dijalankan.
Knowledge menyediakan judul, isi panjang dengan bold, serta pencatatan pembuat,
pengubah dan waktunya. Jalankan [sql/05_knowledge.sql](sql/05_knowledge.sql) pada
database Helpdesk setelah SQL 04; [panduan Knowledge](docs/KNOWLEDGE.md).
Pengajuan tiket, approval SPV → Manajer IT, penanganan dan riwayat selesai
tersedia setelah [sql/06_ticket_workflow.sql](sql/06_ticket_workflow.sql)
dijalankan sendiri. [Panduan role dan alur tiket](docs/TICKETS.md).

Template dasar: [leptos-rs/start-axum](https://github.com/leptos-rs/start-axum).
Layout dan modul RBAC ditambahkan di proyek ini; bukan fitur bawaan template.
Revisi upstream: `TEMPLATE_SOURCE.txt`, lisensi: `LICENSE`, adaptasi: `THIRD_PARTY.md`.

## Query database dan tabel

File yang dapat langsung dibuka di DBeaver, pgAdmin, atau psql:

1. [sql/01_create_database.sql](sql/01_create_database.sql): membuat database
   **Helpdesk**, hanya jika belum ada. Jalankan dari database postgres, di luar transaksi.
2. [sql/02_helpdesk_schema.sql](sql/02_helpdesk_schema.sql): jalankan seluruhnya
   pada koneksi ke database **Helpdesk**. Membuat schema `helpdesk`, dua belas tabel,
   enam role awal, dan sepuluh menu awal.
3. Untuk database yang sudah ada, jalankan hanya
   [sql/04_master_aplikasi_ts_helpdesk.sql](sql/04_master_aplikasi_ts_helpdesk.sql)
   untuk menambahkan Master Aplikasi dan TS Helpdesk. SQL ini belum diterapkan
   pada schema development `helpdesk`. Petunjuk: [docs/TS_HELPDESK.md](docs/TS_HELPDESK.md).

Untuk salinan database lama yang dikhususkan bagi proyek login lokal, lihat [migrasi penghapusan SSO](sql/README.md#menghapus-tabel-sso-dari-database-lama).

Penjelasan setiap tabel: [sql/README.md](sql/README.md).

## Koneksi development

Salin `.env.example` menjadi `.env` dan isi `PGPASSWORD` dengan password
PostgreSQL lokal. Konfigurasi default memakai `127.0.0.1:5432`, user
`postgres`, dan database `Helpdesk`. Variabel lingkungan yang sudah ada
memiliki prioritas saat startup.

| Variabel | Kegunaan |
| --- | --- |
| `PGHOST`, `PGPORT` | Host dan port PostgreSQL. |
| `PGUSER`, `PGPASSWORD` | Kredensial koneksi database. |
| `PGDATABASE` | Nama database; development memakai `Helpdesk`, huruf H besar. |
| `PGSCHEMA` | Schema tabel aplikasi, default `helpdesk`. |
| `PGSSLMODE` | `disable`, `require`, atau `verify-full`. Validasi sertifikat aktif secara default. |
| `PGSSL_TRUST_SERVER_CERTIFICATE` | Default `false`. `true` dengan mode `require` mengenkripsi koneksi tanpa memverifikasi sertifikat atau hostname. |
| `PGSSLROOTCERT` | Lokasi sertifikat CA privat dalam format PEM, jika diperlukan. |
| `APP_ADDR` | Default `127.0.0.1:3000`. |
| `COOKIE_SECURE` | `true` ketika aplikasi dilayani melalui HTTPS. |
| `ADMIN_EMAIL` | Default `admin@helpdesk.local` untuk bootstrap pertama. |
| `ADMIN_PASSWORD` | Password awal opsional, 12–128 byte; jika kosong dibuat acak. |

Buat database dari koneksi ke `postgres` dengan
[sql/01_create_database.sql](sql/01_create_database.sql), lalu jalankan
[sql/02_helpdesk_schema.sql](sql/02_helpdesk_schema.sql) pada database
`Helpdesk`.

```powershell
.\run.ps1 db-check
```

## Menjalankan aplikasi

Toolchain Rust dan compiler portable tersedia di `.tools/` pada komputer ini.

```powershell
.\run.ps1
```

Buka **http://127.0.0.1:3000** setelah koneksi PostgreSQL berhasil.
Saat startup, aplikasi memastikan migrasi/schema dan data awal tersedia secara
transaksional. Query SQL manual dapat dijalankan lebih dahulu. Bootstrap tetap
bisa berjalan setelah role/menu awal dibuat oleh file SQL.

Jika tabel users masih kosong, akun admin dibuat sekali. Kredensialnya ditulis
ke **`.local/bootstrap-postgres-admin.txt`** ketika password acak digunakan.
Ganti password lewat Profil & password, kemudian hapus file kredensial tersebut.
Password koneksi PostgreSQL berbeda dari password login aplikasi.

Untuk migrasi/bootstrap tanpa menjalankan HTTP server, setelah koneksi siap:

```powershell
.\run.ps1 migrate
```

Untuk komputer lain, pasang Rust stable dan compiler C yang sesuai platform.
Windows MSVC memerlukan C++ Build Tools + Windows SDK. Linux dengan native-tls
memerlukan OpenSSL development headers. Kemudian gunakan `cargo run`.
Node.js hanya dibutuhkan oleh tes browser, bukan runtime aplikasi.

## Role dan izin

1. Master Role → Tambah role → Atur akses.
2. Pilih Tampil/Baca/Edit per menu dan simpan.
3. Master User → Tambah user → pilih role dan password awal.

| Izin | Perilaku |
| --- | --- |
| Tampil | Menu muncul di sidebar. Memerlukan Baca. |
| Baca | Halaman dan datanya boleh dibuka, termasuk lewat URL langsung. |
| Edit | Menambah, mengubah, dan menghapus data. Memerlukan Baca. |

Baca boleh aktif tanpa Tampil. Server memeriksa izin pada GET dan POST, bukan
hanya menyembunyikan kontrol. Perubahan izin berlaku pada permintaan berikutnya.
Role baru tidak memiliki akses sampai izin diberikan. Super Admin adalah role
sistem dengan akses penuh yang dilindungi. Akun sendiri tidak boleh dihapus,
dinonaktifkan, atau diganti role sendiri; Super Admin aktif terakhir tetap dijaga.

Menu tambahan memakai `/workspace/nama-menu`. Halaman baru secara terbuka
menunjukkan bahwa konten modul belum dibuat. Menambah menu tidak otomatis
membuat modul bisnis baru. Menu sistem dilindungi dari penghapusan/nonaktif.

## Arsitektur dan lingkup

- Leptos 0.8 untuk komponen UI Rust dengan SSR, form HTML, dan redirect.
- Axum 0.8 untuk routing, validasi, autentikasi, dan otorisasi.
- PostgreSQL dengan pool maksimal 8 koneksi; transaksi per permintaan.
- Argon2id untuk password; token sesi acak disimpan sebagai hash; CSRF per sesi.
- CSS/JavaScript lokal untuk navigasi mobile, konfirmasi hapus, dan umpan balik submit.

Belum memakai hydration/WASM atau server functions Leptos. Modul tiket, komentar
tiket, lampiran, SLA, notifikasi email, dan audit log belum dibuat.
SQLite dari iterasi sebelumnya tidak lagi dipakai; file lokal lama tidak dihapus
atau dipindahkan otomatis ke PostgreSQL.

## Pemeriksaan

```powershell
.\run.ps1 check
.\run.ps1 fmt --check
.\run.ps1 clippy
.\run.ps1 test
```

Tes integrasi PostgreSQL memerlukan koneksi terpercaya dan schema tes tersendiri:

```powershell
.\run.ps1 test-db
```

Tes ini membuat schema UUID berawalan `test_helpdesk_db_` dan menghapus schema
yang dibuatnya setelah selesai. Tidak memakai tabel aplikasi utama.

Tes browser menggunakan schema `test_helpdesk_<timestamp>` terpisah. Jalankan
hanya setelah koneksi development siap. Schema browser dipertahankan untuk
pemeriksaan, bukan mengubah data utama.

```powershell
npm install
$env:PLAYWRIGHT_CHANNEL = 'chrome'
npm test
```

Hentikan server pengembangan sebelum tes browser di Windows agar executable
dapat dibangun ulang.
Catatan koneksi database: [VALIDATION_POSTGRES.md](VALIDATION_POSTGRES.md).
Laporan `VALIDATION.md` adalah laporan historis versi SQLite, bukan bukti
keberhasilan integrasi PostgreSQL.
