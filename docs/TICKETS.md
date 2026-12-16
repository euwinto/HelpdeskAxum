# Pengajuan tiket, approval dan penanganan

Jalankan seluruh `sql/06_ticket_workflow.sql` pada database **Helpdesk** melalui
DBX. Master Aplikasi dari SQL 04 harus sudah ada. SQL 06 membuat:

| Tabel | Isi |
| --- | --- |
| `helpdesk.tickets` | Aplikasi, jenis permintaan/keluhan, judul, rincian, pemohon, status, approver, petugas dan hasil penyelesaian beserta waktunya. |
| `helpdesk.ticket_events` | Riwayat pengajuan, keputusan approval, penanganan dan penyelesaian: pelaku, catatan, status serta waktu. |

Script menambahkan menu Pengajuan Tiket, Approval SPV, dan Approval Manajer IT,
serta role Pemohon Helpdesk, SPV dan Manajer. Role Teknisi yang
sudah ada diberi izin menu baru yang diperlukan apabila baris izinnya belum ada.
Konfigurasi izin lama tetap tersimpan. Jalankan juga [SQL organisasi dan approval](../sql/13_organization_and_approval.sql) untuk menambah master dan jalur persetujuan divisi.

Setelah SQL berhasil, restart aplikasi. Di Master User, pilih role untuk setiap
pengguna. Periksa Master Role jika sebelumnya sudah ada role atau izin dengan
nama yang sama. Default akses:

| Role | Pengajuan Tiket | Approval | TS Helpdesk |
| --- | --- | --- | --- |
| Pemohon Helpdesk | Buat dan baca tiket sendiri | Tidak | Tidak |
| Manajer Divisi | Baca tiket yang ditugaskan | Tahap Manajer Divisi | Tidak |
| SPV | Buat dan pantau antrean tim | Tahap SPV | Baca |
| Manajer | Buat dan pantau antrean tim | Tahap Manajer | Baca |
| Teknisi | Buat dan pantau antrean tim | Tidak | Ambil penanganan dan selesaikan |
| Super Admin | Penuh | Kedua menu, tetap mengikuti urutan dan pemisahan approver | Penuh |

Role lain tetap mengikuti izin yang diatur admin. Untuk menyatukan antrean
manajer pada instalasi lama, jalankan [SQL Approval Manajer](../sql/15_manager_approval_queue.sql).

## Alur

1. Di Master User, pilih Divisi dan Jabatan untuk pemohon dan approver.
2. Di Master Divisi, pilih SPV aktif untuk divisi pemohon dan divisi IT.
   Manajer divisi pemohon opsional. Divisi IT tetap memiliki Manajer.
   SPV divisi perlu izin Baca pada Pengajuan Tiket. SPV IT perlu izin Edit
   pada Approval SPV. Untuk manajer, gunakan jabatan MGR dan role
   dengan izin Edit pada Approval Manajer, seperti role Manajer Divisi atau Manajer.
3. Pemohon mengajukan tiket. SPV divisi membukanya dari Pengajuan Tiket.
   Jika ditetapkan, Manajer divisi membukanya dari Approval Manajer. Setelah
   approval divisi selesai, tiket masuk ke Approval SPV, lalu ke Approval
   Manajer untuk akun Manajer IT. Tiket dari divisi IT langsung memakai dua tahap IT.
4. Setelah semua tahap disetujui, teknisi mengambil tiket dari TS Helpdesk.
   Penolakan menghentikan alur dan wajib disertai alasan.

Tiket baru menyimpan akun approver saat diajukan. Perubahan penetapan di Master
Divisi berlaku untuk pengajuan berikutnya. Tiket yang dibuat sebelum migrasi
melanjutkan alur IT sebelumnya. Pemohon tidak dapat menyetujui tiket sendiri.
Hanya petugas yang mengambil tiket atau Super Admin dapat menyelesaikannya.
Tiket belum disetujui tidak dapat diambil, dan tiket selesai tidak dapat ditimpa
atau dihapus melalui modul ini. Pengajuan yang ditolak dapat diajukan kembali
sebagai tiket baru dengan informasi yang diperbaiki.

Pemohon dapat melihat tiket sendiri, dan approver divisi dapat melihat tiket
yang ditugaskan padanya. Akses pemantauan tim tersedia untuk Super Admin,
petugas dengan izin Edit TS Helpdesk, serta approver IT sesuai izin role.

Setiap transisi dikunci pada baris tiket dan disimpan bersama event dalam satu
transaksi. Nama pemohon/pelaku/petugas disimpan sebagai snapshot agar riwayat
tetap terbaca jika akun berubah atau dihapus. Waktu memakai TIMESTAMPTZ dan
ditampilkan dalam UTC+7. Aplikasi yang dipakai tiket tidak dapat dihapus, tetapi
bisa dinonaktifkan; tiket lama tetap dapat diproses.

## Tab TS Helpdesk

- Catatan TS: catatan manual dan hasil penyelesaian tiket. Setiap tiket selesai
  menghasilkan satu catatan dengan tautan ke tiket sumber dan hasil troubleshooting.
- Menunggu Persetujuan: tahap dan nama approver yang sedang ditunggu, untuk
  petugas dengan izin Edit TS Helpdesk.
- Tiket aktif: tiket yang sudah disetujui atau sedang ditangani.
- Riwayat selesai: tiket selesai, petugas, waktu selesai dan tautan hasil lengkap.

Role Teknisi membuka tiket dari TS Helpdesk. Detail penanganan tersedia di
`/ts-helpdesk/tickets/{id}`. Untuk database yang sudah ada, jalankan
[SQL tautan tiket dan Catatan TS](../sql/17_ticket_ts_notes.sql) agar tiket yang
sudah selesai juga tercatat.

Riwayat lengkap tiket tersimpan di tickets dan ticket_events. Setiap daftar menyediakan
pencarian, filter aplikasi dan pagination 50 baris; Pengajuan Tiket juga memiliki
filter status. Antrean approval menampilkan tahap yang masih menunggu keputusan.

```sql
SELECT id, name FROM helpdesk.roles
WHERE lower(name) IN ('pemohon helpdesk', 'spv', 'manajer');

SELECT id, title, status, requester_name, assigned_name, resolved_at
FROM helpdesk.tickets ORDER BY id DESC;

SELECT ticket_id, actor_name, from_status, to_status, note, created_at
FROM helpdesk.ticket_events ORDER BY ticket_id, id;
```
