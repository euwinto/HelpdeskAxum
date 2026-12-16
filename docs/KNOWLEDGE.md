# Knowledge

Jalankan seluruh `sql/05_knowledge.sql` pada database **Helpdesk** melalui DBX.
Jika Master Aplikasi belum dibuat, jalankan `sql/04_master_aplikasi_ts_helpdesk.sql`
lebih dahulu. Script 05 membuat tabel `helpdesk.knowledge` beserta indeks dan
menu Knowledge. Script tidak menghapus data lama dan tidak dijalankan otomatis
oleh startup aplikasi. Agen belum menerapkannya pada schema utama `helpdesk`.

Sesudah SQL berhasil, restart aplikasi (`Ctrl+C`, lalu `./run.ps1`). Login sebagai
Super Admin → Knowledge → Tambah knowledge. Pilih aplikasi aktif, isi judul
(maksimal 200 karakter) dan isi (maksimal 100.000 karakter). Pilih teks lalu tekan
Bold atau Ctrl+B / Command+B. Teks tebal disimpan sebagai `**teks**` dan ditampilkan
tebal di Pratinjau serta halaman baca. Baris baru tetap tersimpan. HTML yang
diketik diperlakukan sebagai teks biasa.

Daftar berbentuk tabel dengan judul, aplikasi, pembuat, waktu dibuat, pengubah
dan waktu diubah. Pencarian mencakup judul, isi dan aplikasi; filter aplikasi
tersedia. Maksimal 50 knowledge per halaman. Waktu ditampilkan dalam UTC+7.

Pembuat/waktu dibuat ditetapkan pada pembuatan dan tetap saat diedit. Pengubah/
waktu diubah diperbarui dari akun login pada setiap penyimpanan. Database memakai
`TIMESTAMPTZ`. Relasi user menggunakan `ON DELETE SET NULL` agar tulisan tetap
ada jika akun dihapus; tampilan menyebut User tidak tersedia.

Super Admin memiliki akses penuh. Untuk role lain atur Tampil/Baca/Edit pada
menu Knowledge melalui Master Role. Edit mencakup tambah dan ubah; modul ini
tidak menyediakan hapus knowledge. Pemeriksaan izin serta CSRF dilakukan di
server. Aplikasi yang sudah dipakai knowledge tidak dapat dihapus; gunakan
status nonaktif. Knowledge lama tetap dapat diedit dengan aplikasi nonaktif
yang sama; penambahan atau pemindahan ke aplikasi nonaktif ditolak.

```sql
SELECT id, application_id, title, created_by, updated_by, created_at, updated_at
FROM helpdesk.knowledge
ORDER BY updated_at DESC, id DESC;
```
