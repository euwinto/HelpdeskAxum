# Hasil validasi

**Laporan historis versi SQLite.** Lapisan database telah diganti menjadi
PostgreSQL setelah laporan ini dibuat. Hasil ini tidak membuktikan integrasi
PostgreSQL. Lihat `VALIDATION_POSTGRES.md` untuk status terkini.

Tanggal: 17 November 2026. Lingkungan: Windows, Rust 1.100.0 GNU portable,
Leptos 0.8.23, Axum 0.8.9, SQLite bundled, Playwright 1.62.1, Chrome headless.

## Pemeriksaan aplikasi

| Pemeriksaan | Hasil | Bukti |
| --- | --- | --- |
| Kompilasi | PASS | `./run.ps1 check` selesai tanpa error. |
| Format Rust | PASS | `./run.ps1 fmt --check` selesai tanpa perbedaan. |
| Clippy | PASS | `./run.ps1 clippy`, termasuk seluruh target dan `-D warnings`. |
| Tes Rust | PASS | 5 tes lulus, 0 gagal. |
| Tes browser | PASS | `PLAYWRIGHT_CHANNEL=chrome`, `npm test`: 1 skenario end-to-end lulus. |
| Sintaks JavaScript | PASS | `node --check public/app.js` dan `tests/admin.spec.cjs`. |
| Startup lokal | PASS | Server berjalan di `http://127.0.0.1:3000`; GET `/login` berhasil. |
| Data bootstrap | PASS | Akun utama dibuat sekali; kredensial acak disimpan ke `.local/bootstrap-admin.txt`. |

Tes Rust memeriksa password benar/salah, token CSRF, token sesi yang disimpan
sebagai hash, sesi kedaluwarsa, penolakan user nonaktif, penolakan izin yang belum
diberikan, larangan Edit tanpa Baca, foreign key role, penghapusan izin saat menu
dihapus, serta data akun/password yang tetap sama setelah database dibuka ulang
melalui fungsi inisialisasi aplikasi.

## Catatan interaksi browser

Semua data bernama "uji otomatis" berasal dari database tes yang terpisah dari
`data/helpdesk.sqlite3`. Screenshot pada `.local/screenshots/` memperlihatkan
data tes tersebut, bukan data pengguna atau aktivitas yang dibuat-buat.

| Interaksi | Hasil yang diamati |
| --- | --- |
| Membuka `/users` tanpa login | Redirect ke `/login`. |
| Login admin | Halaman Ringkasan dan 4 menu awal tampil. |
| Tambah role | Data tersimpan; diarahkan ke matriks izin. |
| Centang Tampil | Baca ikut aktif. |
| Hilangkan Baca | Tampil dan Edit ikut nonaktif. |
| Simpan izin | Notifikasi berhasil dan checkbox tersimpan setelah pemuatan ulang. |
| Tambah user | User muncul pada tabel dengan role yang dipilih. |
| Login user baca saja | Berhasil; Master User tersembunyi bila Tampil mati. |
| Buka `/users` dengan Baca aktif/Tampil mati | Halaman dapat dibuka; tombol tambah/edit tidak ada. |
| Buka `/users/new` atau `/roles` tanpa izin | HTTP 403. |
| Kirim POST perubahan user secara langsung dari role baca | HTTP 403; data tidak berubah. |
| Tambah menu | Menu tersimpan dan muncul untuk Super Admin. |
| Buka menu tambahan | Halaman menyatakan konten modul belum dibuat. |
| User biasa membuka menu baru tanpa izin | HTTP 403. |
| Ubah Tampil pada role yang sedang login | Sidebar berubah pada permintaan berikutnya tanpa login ulang. |
| Cabut Baca pada role yang sedang login | URL langsung segera menghasilkan HTTP 403. |
| POST dengan CSRF palsu | HTTP 403. |
| Ubah izin Super Admin | HTTP 422; role sistem terlindungi. |
| Hapus akun sendiri | HTTP 422. |
| Hapus role yang masih memiliki user | HTTP 422. |
| Edit nama user | Perubahan tampil pada tabel. |
| Pencarian user tanpa hasil | Keadaan kosong yang menjelaskan tindakan selanjutnya. |
| Reset pencarian | Daftar user tampil kembali. |
| Menu mobile | Membuka/menutup; Escape menutup dan mengembalikan fokus ke pemicu. |
| Tabel izin mobile | Dapat digeser horizontal; checkbox dapat dioperasikan dan dependensi Baca tetap benar. |
| Skip link dengan Tab/Enter | Fokus berpindah ke landmark main. |
| Menu akun dengan Escape | Menutup dan mengembalikan fokus ke summary. |
| Nonaktifkan menu tambahan | Status berubah; URL menu menghasilkan HTTP 404. |
| Hapus user | User hilang; sesi user yang dihapus tidak dapat membuka profil. |
| Edit lalu hapus role kosong | Data berubah lalu hilang setelah konfirmasi. |
| Hapus menu tambahan | Menu hilang setelah konfirmasi. |
| Ganti password | Notifikasi berhasil, sesi baru tetap login. |
| Logout | Redirect ke login. |
| Password salah | Pesan kegagalan login tampil. |
| Login dengan password yang diperbarui | Berhasil. |
| Error JavaScript tak tertangani | Tidak ada pada skenario browser. |

Layout Ringkasan dan matriks izin diuji pada lebar **375, 768, 1024, dan 1440**
piksel. Tidak ada overflow horizontal pada dokumen; tabel lebar memiliki wilayah
scroll sendiri. Screenshot desktop, mobile, master menu, matriks izin, dan login
disimpan di `.local/screenshots/`.

## Delivery Gate antislop

Setiap baris berikut mencatat pemeriksaan terhadap implementasi dan bukti di
atas. Arah visual dan alasan keputusan ada di `DESIGN.md`.

- R-02 PASS: pencarian sumber tidak menemukan em dash pada copy aplikasi.
- R-03 PASS: empat lebar viewport diperiksa; overflow tabel dibatasi pada region scroll.
- R-17 PASS: jumlah user/role/menu dihitung dari database; tidak ada angka aktivitas fiktif.
- R-18 PASS: tidak ada testimoni, foto, atau identitas tim fiktif.
- R-23 PASS: sidebar gelap, area terang, aksen teal disetujui pengguna; wordmark teks dan avatar inisial digunakan sebagai penanda sederhana.
- R-24 PASS: tujuan navigasi memiliki handler; menu tambahan menunjukkan keadaan kosong yang jujur.
- R-25 PASS: kontras teks dan komponen dihitung; hasil utama tercatat di bawah.
- R-26 PASS: form, pencarian, reset, aksi CRUD, menu akun, dan menu mobile dijalankan pada browser.
- R-27 PASS: keadaan kosong pencarian/modul, feedback submit, notifikasi sukses, error form, 403, dan 404 tersedia.
- R-28 PASS: tidak ada FAQ yang tidak relevan.
- R-32 PASS: skip link, input native, fokus terlihat, Escape, dan pengembalian fokus diperiksa.
- R-33 PASS: UI ditulis langsung pada Rust/CSS/JavaScript; tidak menggunakan skrip penggantian sumber.
- R-34 PASS: hanya kombinasi sidebar gelap dan konten terang yang dikirim; tidak ada toggle tema setengah jadi.
- R-35 PASS: aplikasi dibangun/dijalankan dan catatan interaksi browser tersedia di atas.
- R-36 PASS: tidak ada klaim sertifikasi, kecepatan, keamanan mutlak, atau pelanggan yang tidak dibuktikan.
- R-37 PASS: arah disetujui sebelum UI dibuat dan dicatat pada DESIGN.md.
- R-38 PASS: modul tiket dan konten menu baru dinyatakan belum tersedia; data tes diberi nama uji otomatis.
- R-39 PASS: label field, landmark, lang, title, kontrol native, focus, cursor, state, dan reduced motion tersedia.
- R-40 PASS: tidak ada media atau skrip pihak ketiga yang memblokir render; CSS/JS dilayani lokal.
- R-01 PASS: warna mengikuti arah yang disetujui; tanpa gradient/glow dekoratif.
- R-04 PASS: navigasi memakai nomor dan label; tidak ada library ikon generik atau emoji dekoratif.
- R-06 PASS: Segoe UI mengikuti lingkungan Windows dan keterbacaan formulir; alasan ditulis pada DESIGN.md.
- R-07 PASS: tidak ada pola background dekoratif.
- R-08 PASS: panah menunjukkan navigasi tujuan/kembali; tombol simpan tidak diberi panah dekoratif.
- R-09 PASS: label status hanya menunjukkan aktif/nonaktif dari database.
- R-10 PASS: tidak menggunakan glassmorphism.
- R-12 PASS: shadow hanya pada popover akun untuk menunjukkan lapisan mengambang.
- R-13 PASS: tidak menggunakan glow.
- R-14 PASS: komposisi mengikuti ringkasan, daftar tujuan, tabel, dan editor; tidak ada feature-card pengisi.
- R-19 PASS: hanya transisi hover singkat; reduced motion meniadakan transisi.
- R-22 PASS: tidak ada ilustrasi tanpa hubungan dengan produk.
- Liveliness / dials PASS: ENERGY 2, RHYTHM 2, MOTION 1 ditetapkan pada DESIGN.md dan tercermin pada screenshot.
- Liveliness / focal point PASS: heading dan aksi utama setiap layar mengarahkan tugas pengguna.
- Liveliness / whitespace PASS: ruang membedakan judul, toolbar, tabel, dan catatan akses.
- Liveliness / accent PASS: teal menandai navigasi aktif dan tindakan simpan.
- Liveliness / identity PASS: label bagian bernomor, avatar inisial persegi, dan bahasa administrasi digunakan konsisten.
- Liveliness / design read PASS: jenis workspace, audiens tim IT, dan arah visual dideklarasikan pada DESIGN.md sebelum implementasi.
- C-1 PASS: tujuan warna, tipografi, komposisi, dan gerak terdokumentasi.
- C-2 PASS: kontrol memiliki aksi yang diuji; modul kosong diberi keterangan.
- C-3 PASS: konten mendukung pengaturan akun, role, menu, dan akses.
- C-4 PASS: keadaan kosong/error, desktop/mobile, dan navigasi keyboard diuji dalam lingkup browser otomatis.
- C-5 PASS: angka berasal dari database dan batas modul ditampilkan secara terbuka.
- R-05 PASS: ringkasan, tabel, matriks, dan editor mengikuti kebutuhan data, bukan susunan marketing.
- R-11 PASS: radius dibedakan untuk kontrol, panel, avatar, dan status.
- R-15 PASS: aksi diberi nama tugas, seperti Simpan user dan Simpan hak akses.
- R-16 PASS: copy menjelaskan tindakan tanpa jargon pemasaran AI.
- R-20 PASS: bahasa dan komposisi berpusat pada administrasi akses helpdesk.
- R-21 PASS: kombinasi tema mengikuti pilihan pengguna.
- R-29 PASS: palet dasar netral/hijau, teal sebagai aksen; merah hanya untuk tindakan hapus.
- R-30 PASS: tidak menyalin tampilan produk lain.
- R-31 PASS: alasan keputusan visual utama dicatat pada DESIGN.md.

## Kontras yang dihitung

Formula luminansi WCAG 2.x, rasio tidak dibulatkan ketika menentukan kelulusan.

| Pasangan | Rasio | Kebutuhan |
| --- | --- | --- |
| Putih / tombol teal `#006c60` | 6.34:1 | Teks ≥ 4.5 |
| Muted `#526465` / latar `#f3f5f3` | 5.69:1 | Teks ≥ 4.5 |
| Nav `#c5d6d0` / sidebar `#142e2b` | 9.55:1 | Teks ≥ 4.5 |
| Ink `#182c2d` / putih | 14.61:1 | Teks ≥ 4.5 |
| Avatar `#23483b` / `#e0ebe5` | 8.34:1 | Teks ≥ 4.5 |
| Status aktif `#20583c` / `#e1f0e7` | 7.06:1 | Teks ≥ 4.5 |
| Status nonaktif `#4d5b52` / `#edf0ed` | 6.23:1 | Teks ≥ 4.5 |
| Teks welcome `#425b50` / `#e7ede8` | 6.22:1 | Teks ≥ 4.5 |
| Danger `#a52c32` / putih | 6.99:1 | Teks ≥ 4.5 |
| Border kontrol `#71817b` / putih | 4.09:1 | Komponen ≥ 3 |
| Focus `#bc5900` / sidebar | 3.14:1 | Komponen ≥ 3 |
| Focus `#bc5900` / putih | 4.60:1 | Komponen ≥ 3 |

## Batas pemeriksaan

Tidak ada klaim skor Lighthouse, Web Vitals, atau sertifikasi aksesibilitas.
Pengujian dilakukan pada Chrome desktop/headless dengan viewport mobile, bukan
ponsel fisik atau pembaca layar. Deployment publik dan tes beban tidak dilakukan.
Server yang digunakan selama validasi dihentikan setelah pemeriksaan; jalankan
`./run.ps1` untuk membuka aplikasi kembali.
