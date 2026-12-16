# Master Aplikasi dan TS Helpdesk

Validasi 18 November 2026. Implementasi memakai Leptos SSR, form Axum,
PostgreSQL, sesi dan RBAC proyek yang sudah ada.

## Pemeriksaan

- `run.ps1 fmt --check`: lulus.
- `run.ps1 clippy`: lulus, semua target dengan `-D warnings`.
- `run.ps1 test`: empat unit test lulus.
- `run.ps1 build`: lulus. Build memakai `CARGO_TARGET_DIR=target/validation-ts`
  karena executable development sedang dipakai. Proses pengguna tidak dihentikan.
- `run.ps1 test-db`: satu integration test lulus. Schema UUID tes dibersihkan.
  Migrasi 004 diuji dua kali, kode duplikat/tidak valid ditolak, baris baru pada
  trouble tersimpan, solusi kosong diperbolehkan, dan FK mencegah penghapusan
  aplikasi yang dipakai.
- `PLAYWRIGHT_CHANNEL=chrome npm test`: 12 tes browser lulus. Mencakup regresi
  admin, login lokal, 10 skenario SSO mock dan satu alur kedua modul baru.
- Pengujian modul diperluas dan dijalankan ulang: satu tes lulus dalam 1,4 menit.
  Dengan 51 catatan pada satu aplikasi, halaman pertama berisi 50, Berikutnya
  berisi satu, dan Sebelumnya mengembalikan 50; filter aplikasi tetap terpilih.
  Pencarian/reset Master Aplikasi, Batal kedua form, serta Tab/focus textarea
  turut diuji. Fixture tambahan dihapus sesudah pemeriksaan.
- Setup fixture massal awal melewati timeout; percobaan paralel berikutnya
  mendapat error komunikasi PostgreSQL. Setup akhir memakai request berurutan
  tanpa mengikuti redirect dan lulus. Ini bukan pengujian beban paralel server.
- Alur modul: kondisi tanpa aplikasi, create/edit/delete aplikasi dan TS,
  validasi kode, solusi opsional, pencarian/filter/reset, aplikasi nonaktif,
  riwayat, penolakan POST tanpa izin/CSRF, serta role pembaca tanpa Master Aplikasi.
- Teks `<script>` diuji dan tampil sebagai teks, tanpa menjalankan JavaScript.
- Screenshot kedua daftar, detail dan form pada lebar 375, 768, 1024 dan 1440 px;
  assertion tidak ada overflow dokumen lulus. Desktop daftar dan form 375 px
  diperiksa secara visual. Bukti: `.local/screenshots/ts-helpdesk-1440.png`,
  `.local/screenshots/ts-form-375.png`, serta screenshot modul lain di folder sama.
- Rasio kontras dihitung dari token CSS: ink/putih 14,61; muted/putih 6,23;
  muted/paper 5,69; putih/teal 6,34; nav/sidebar 9,55; danger/putih 6,99.

Pengujian database/browser hanya memakai schema `test_helpdesk_*`.
SQL 004 tidak diterapkan pada schema development `helpdesk`. Pengguna perlu
menjalankan `sql/04_master_aplikasi_ts_helpdesk.sql` sendiri pada database Helpdesk.
Tidak ada klaim audit aksesibilitas penuh, performa, atau logout global SSO.

## Delivery Gate

- R-02 PASS: teks modul tidak memakai em dash.
- R-03 PASS: empat lebar layar diuji tanpa overflow dokumen; tabel bergulir di region.
- R-17 PASS: jumlah aplikasi/catatan berasal dari PostgreSQL.
- R-18 PASS: tidak ada testimoni atau identitas fiktif pada produk.
- R-23 PASS: dua menu diminta pengguna; tidak menambahkan aset visual.
- R-24 PASS: kedua menu membuka route nyata dan diuji browser.
- R-25 PASS: pasangan warna teks memiliki rasio minimal 5,69:1 pada token yang diuji.
- R-26 PASS: form, dropdown, filter, edit, detail, hapus, pagination dan Batal diuji.
- R-27 PASS: kondisi kosong, error validasi, sukses dan submit-busy tersedia.
- R-28 PASS: tidak menambahkan FAQ.
- R-32 PASS: Tab menuju textarea solusi diuji dengan outline aktif; keyboard shell diuji admin.
- R-33 PASS: perubahan UI ditulis pada source Rust/CSS/JS dengan patch.
- R-34 PASS: memakai tema terang/sidebar gelap yang dipilih; tidak ada theme toggle.
- R-35 PASS: build dan 12 tes browser lulus, screenshot desktop/mobile diperiksa.
- R-36 PASS: hasil pemeriksaan dan batasnya dicatat, tanpa klaim sertifikasi.
- R-37 PASS: arah dan dials dari DESIGN.md dipakai sebelum implementasi.
- R-38 PASS: konten produk berasal dari input pengguna/database; fixture hanya schema tes.
- R-39 PASS: label field, disabled state, kontrol native dan landmark shell dipakai kembali.
- R-40 PASS: tidak ada media atau script pihak ketiga baru; tidak mengklaim performa.
- R-01 PASS: teal menandai aksi simpan dan tujuan navigasi aktif sesuai DESIGN.md.
- R-04 PASS: tidak menambahkan ikon generik.
- R-06 PASS: Segoe UI dan skala lama menjaga keterbacaan form internal Windows.
- R-07 PASS: tidak menambahkan pola latar dekoratif.
- R-08 PASS: tombol modul menggunakan nama aksi tanpa panah dekoratif.
- R-09 PASS: status aktif/nonaktif berasal dari data aplikasi.
- R-10 PASS: tidak menambahkan glassmorphism.
- R-12 PASS: panel memakai border lama, tanpa shadow baru.
- R-13 PASS: tidak menambahkan glow.
- R-14 PASS: isi disusun sebagai daftar/form/detail sesuai tugas, tanpa feature cards.
- R-19 PASS: mempertahankan motion rendah dan reduced motion proyek.
- R-22 PASS: tidak menambahkan ilustrasi.
- Liveliness dials PASS: ENERGY 2 / RHYTHM 2 / MOTION 1 di DESIGN.md.
- Liveliness consistency PASS: tabel rapat, form berkelompok, motion hanya umpan balik kontrol.
- Liveliness focal point PASS: judul layar dan aksi tambah/simpan memiliki hierarki jelas.
- Liveliness whitespace PASS: filter, tabel dan catatan panjang dipisah menurut fungsi.
- Liveliness accent PASS: teal terbatas pada navigasi/aksi utama.
- Liveliness identity PASS: kode aplikasi dan nomor TS mengikuti motif label bernomor workspace.
- Liveliness design read PASS: arah workspace IT dan alasan modul dicatat di DESIGN.md.
- C-1 PASS: layout mengikuti alur master aplikasi sebelum pencatatan TS.
- C-2 PASS: kontrol terhubung ke route, filter atau aksi nyata.
- C-3 PASS: hanya master referensi dan catatan penanganan yang diminta.
- C-4 PASS: kondisi kosong/error, role pembaca dan empat breakpoint diuji.
- C-5 PASS: hitungan berasal dari data; hasil uji dilaporkan sesuai bukti.
- R-05 PASS: struktur tabel dan editor konsisten dengan workspace yang sudah ada.
- R-11 PASS: radius panel dan kontrol mengikuti CSS proyek.
- R-15 PASS: CTA menyebut Tambah aplikasi atau Simpan catatan TS.
- R-16 PASS: copy operasional Indonesia, tanpa jargon pemasaran.
- R-20 PASS: kode aplikasi, trouble dan solusi menjadi isi utama sesuai helpdesk internal.
- R-21 PASS: tema mengikuti pilihan pengguna.
- R-29 PASS: memakai token warna lama, tanpa warna inti tambahan.
- R-30 PASS: memperluas layout proyek; tidak menyalin produk lain.
- R-31 PASS: alasan hierarki, spacing dan kode referensi tertulis di DESIGN.md.
