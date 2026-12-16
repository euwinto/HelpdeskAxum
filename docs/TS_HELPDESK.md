# Master Aplikasi dan TS Helpdesk

## Tampilan dan filter

Pembaruan tampilan tidak memerlukan SQL atau tabel tambahan. TS Helpdesk memiliki
tiga tab bila modul tiket sudah dipasang: Catatan TS, Tiket aktif, Riwayat selesai.

- Catatan TS menampilkan total catatan, troubleshooting yang sudah diisi,
  troubleshooting yang belum diisi, dan jumlah aplikasi dalam hasil pencarian.
  Kelengkapan catatan manual tidak dianggap status selesai tiket.
- Tiket aktif menghitung tiket approved/in_progress yang boleh dilihat pengguna,
  menampilkan jumlah menunggu penanganan, sedang ditangani, dan aplikasinya.
- Riwayat selesai menghitung tiket resolved, aplikasi, dan tiket yang diselesaikan
  oleh pengguna saat ini. Urutan mengikuti waktu penyelesaian terbaru.

Filter aplikasi dan pencarian dapat digabungkan dengan Dari tanggal/Sampai
tanggal. Pada catatan dan tiket aktif, periode memakai waktu dibuat. Pada
riwayat, periode memakai resolved_at. Tanggal akhir mencakup seluruh hari hingga
sebelum tengah malam berikutnya. Zona sama dengan tampilan waktu, UTC+7
(Asia/Bangkok). Rentang terbalik dan tanggal kalender tidak valid ditolak 422.

Export CSV catatan memakai pencarian, aplikasi, dan periode yang sama dengan
daftar. Pagination mempertahankan filter. Semua ringkasan memakai hasil filter,
bukan hanya baris pada halaman yang sedang dibuka. Ringkasan tiket tetap mengikuti
pembatasan tiket milik sendiri bagi pengguna yang bukan petugas.

Form catatan membagi referensi aplikasi, kendala, dan hasil pemeriksaan menjadi
bagian terpisah. Detail mendahulukan trouble/troubleshooting, lalu jejak pembuat
dan pengubah. Catatan tanpa troubleshooting mempunyai tautan Lengkapi hanya bagi
pengguna yang boleh mengedit. Tampilan ponsel menumpuk form dan panduan; tabel
mempunyai wilayah scroll berlabel.

## Instalasi awal modul

Pada koneksi DBX ke database **Helpdesk**, buka dan jalankan seluruh
`sql/04_master_aplikasi_ts_helpdesk.sql`. Script menggunakan transaksi dan schema
`helpdesk`; jangan jalankan per baris. Tidak perlu membuat database baru.
SQL modul ini belum dijalankan pada schema development oleh agen.

Tabel baru:

| Tabel | Isi |
| --- | --- |
| `helpdesk.applications` | ID, kode aplikasi unik, nama, aktif, waktu dibuat/diubah. |
| `helpdesk.ts_helpdesk` | ID, referensi aplikasi, trouble, troubleshooting, user pembuat/pengubah, waktu dibuat/diubah. |

SQL juga mendaftarkan menu Master Aplikasi dan TS Helpdesk. Setelah selesai,
hentikan aplikasi lama dengan Ctrl+C lalu jalankan `./run.ps1` kembali.
Login sebagai Super Admin. Buat data di Master Aplikasi, kemudian buka
TS Helpdesk → Tambah catatan TS dan pilih aplikasi.

Kode aplikasi disimpan dalam huruf besar, panjang 1–30 karakter, dengan huruf,
angka, titik, garis bawah atau tanda minus. Nama wajib 2–120 karakter.
Trouble wajib diisi, maksimal 10.000 karakter. Troubleshooting opsional,
maksimal 20.000 karakter; dapat dilengkapi melalui Edit setelah penanganan.
Pembuat, pengubah dan waktunya dicatat otomatis. Tampilan waktu memakai UTC+7.

Aplikasi yang sudah dipakai tidak dapat dihapus. Nonaktifkan jika tidak dipakai
lagi: riwayat tetap tersedia dan aplikasi tidak bisa dipilih untuk catatan baru.
Catatan lama tetap dapat diedit dengan aplikasi yang sama meski nonaktif.
Daftar TS menyediakan pencarian trouble/solusi/kode/nama aplikasi, filter aplikasi,
dan halaman berisi maksimal 50 catatan.

Tombol **Export laporan (CSV)** mengunduh semua catatan sesuai pencarian dan
filter aplikasi yang sedang diterapkan, termasuk catatan di halaman lain.
CSV dapat dibuka di Excel dan berisi ID TS, kode/nama aplikasi, trouble dan
troubleshooting lengkap, pembuat, pengubah dan waktu UTC+7. File kosong tetap
berisi header kolom. Izin Baca TS Helpdesk cukup untuk export. Tidak perlu SQL
atau tabel baru. Nilai yang berpotensi dianggap formula oleh spreadsheet diberi
awalan apostrof; baris baru dan tanda kutip di dalam catatan tetap disertakan.

Super Admin mendapatkan akses penuh. Untuk role lain, buka Master Role → Edit
dan atur izin kedua menu. Tampil menentukan menu di navigasi; Baca mengizinkan
daftar/detail; Edit mengizinkan tambah, ubah dan hapus. Pemeriksaan juga dilakukan
di server.

Catatan manual menyimpan trouble dan penanganannya. Assignment dan status tiket
tersedia melalui modul tiket (SQL 06), terpisah dari catatan manual; lihat
docs/TICKETS.md. Prioritas, lampiran dan SLA belum ditambahkan ke catatan manual.

Untuk memeriksa tabel sesudah menjalankan SQL:

```sql
SELECT table_schema, table_name
FROM information_schema.tables
WHERE table_schema = 'helpdesk'
  AND table_name IN ('applications', 'ts_helpdesk');
```
