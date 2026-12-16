# Pengajuan tiket dan approval

Validasi 19 November 2026. Alur dikonfirmasi pengguna: pengajuan → SPV →
Manajer IT → penanganan → selesai. SQL 006 belum diterapkan pada schema utama
`helpdesk`; tersedia di `sql/06_ticket_workflow.sql` untuk dijalankan pengguna.

## Hasil pemeriksaan

- `run.ps1 check`, `clippy` semua target dengan `-D warnings`, `fmt --check`
  dan build lulus. Delapan unit test lulus, termasuk transisi approval yang
  tidak dapat melompati atau mengulang tahap.
- `run.ps1 test-db`: satu integration test lulus pada schema UUID terpisah yang
  dibersihkan. SQL 006 dijalankan dua kali; role/izin terdaftar; status tidak
  dikenal dan penyelesaian tanpa hasil/waktu ditolak. FK melindungi aplikasi
  yang dipakai dan tiket yang sudah memiliki riwayat.
- `npm test -- tests/zz-tickets.spec.cjs`: satu skenario workflow lulus (2,9 menit),
  memakai enam pengguna terpisah dan admin pada schema `test_helpdesk_*`.
- Alur diuji dari pembuatan aplikasi/pengguna, pengajuan keluhan, SPV, Manajer,
  ambil penanganan, hasil troubleshooting, hingga tab Riwayat selesai.
- Pemohon kedua tidak dapat membuka tiket pertama (404). Pemohon ditolak pada
  endpoint keputusan/penanganan dan URL approval (403). Manajer tidak dapat
  mendahului SPV; teknisi tidak dapat menangani sebelum persetujuan.
- CSRF salah ditolak. SPV/Manajer tidak dapat menyetujui tiket sendiri atau
  menjadi kedua approver pada tiket sama. Penolakan wajib alasan, diuji pada
  kedua tahap; alasan terlihat oleh pemohon.
- Dua keputusan SPV bersamaan menghasilkan satu persetujuan dan satu penolakan
  akses tahap berikutnya (303/403), dengan tepat satu event keputusan.
- Teknisi lain tidak dapat menutup tiket yang sudah diambil petugas pertama.
  Penyelesaian kosong ditolak. Hasil selesai tidak dapat ditimpa melalui POST.
- Tiket selesai keluar dari antrean aktif dan tampil di riwayat; lima event
  mempertahankan pemohon, SPV, Manajer dan teknisi beserta catatan dan waktunya.
- Aplikasi yang digunakan tiket tidak dapat dihapus; aplikasi nonaktif menolak
  pengajuan baru. Pencarian dan filter status pengajuan diuji.
- Teks `<script>` tampil sebagai teks dan tidak dijalankan.
- Tujuh layar diperiksa pada 375, 768, 1024 dan 1440 px tanpa overflow dokumen.
  Screenshot tersedia di `.local/screenshots/`: `ticket-list-*`, `ticket-form-*`,
  `approval-spv-*`, `approval-manager-*`, `tickets-active-*`, `tickets-history-*`
  dan `ticket-resolved-*`. Desktop antrean/riwayat serta detail ponsel diperiksa
  secara visual. Navigasi desktop tetap memakai area scroll untuk sepuluh menu.
- Regresi 13 skenario admin, TS/export, SSO dan Knowledge lulus (2,7 menit).
  Total 14 skenario browser lulus melalui pengujian workflow dan regresi terarah.

Seluruh pengujian database/browser memakai schema tes. Tidak membuat akun atau
menetapkan jabatan pengguna asli. Role SSO tetap dikelola lokal pada Master User.
Tidak mengklaim sertifikasi keamanan, audit aksesibilitas penuh, atau hasil uji
beban. Catatan TS manual dan hasil tiket disimpan terpisah sesuai tab; alur dan
izin dijelaskan pada `docs/TICKETS.md`.

## Delivery Gate

- R-02 PASS: teks UI baru tidak memakai em dash.
- R-03 PASS: tujuh layar pada empat lebar diuji tanpa overflow dokumen.
- R-17 PASS: jumlah tiket berasal dari query PostgreSQL dengan filter yang sama.
- R-18 PASS: tidak menambahkan testimoni atau persona pada produk.
- R-23 PASS: menu, role dan tab mengikuti permintaan pengguna; tanpa aset visual baru.
- R-24 PASS: menu pengajuan, kedua approval dan tab TS membuka route yang diuji.
- R-25 PASS: memakai token lama; ink/putih 14,61:1, putih/teal 6,34:1 dan muted/paper 5,69:1.
- R-26 PASS: pengajuan, keputusan, penanganan, penyelesaian, filter dan tab memiliki aksi nyata.
- R-27 PASS: kondisi kosong, aplikasi nonaktif, error izin/validasi dan submit-busy tersedia.
- R-28 PASS: tidak menambahkan FAQ.
- R-32 PASS: kontrol native dan focus-visible dipakai; regresi keyboard shell/form lulus.
- R-33 PASS: UI ditulis pada source Rust, CSS dan JavaScript dengan patch.
- R-34 PASS: memakai tema proyek tanpa theme toggle tambahan.
- R-35 PASS: build, unit, PostgreSQL dan browser lulus; screenshot diperiksa.
- R-36 PASS: laporan menyebut bukti dan batas pengujian tanpa klaim sertifikasi.
- R-37 PASS: arah dan dials DESIGN.md diterapkan sebelum implementasi.
- R-38 PASS: data produk berasal dari pengajuan; fixture QA hanya pada schema tes.
- R-39 PASS: field berlabel, link native, required saat menolak dan disabled state tersedia.
- R-40 PASS: tanpa media/script pihak ketiga atau klaim performa.
- R-01 PASS: teal menandai tab aktif dan aksi utama sesuai DESIGN.md.
- R-04 PASS: tidak menambahkan ikon generik.
- R-06 PASS: Segoe UI dan skala workspace dipertahankan.
- R-07 PASS: tidak menambahkan pola background.
- R-08 PASS: tombol bernama aksi tanpa panah dekoratif.
- R-09 PASS: label status berasal dari state tiket yang sebenarnya.
- R-10 PASS: tidak menambahkan glassmorphism.
- R-12 PASS: panel memakai border lama tanpa shadow baru.
- R-13 PASS: tidak menambahkan glow.
- R-14 PASS: tabel antrean, form keputusan dan timeline mengikuti kebutuhan konten.
- R-19 PASS: motion/reduced-motion lama dipertahankan.
- R-22 PASS: tidak menambahkan ilustrasi.
- Liveliness dials PASS: ENERGY 2 / RHYTHM 2 / MOTION 1 tercatat pada DESIGN.md.
- Liveliness consistency PASS: antrean ringkas, form fokus dan timeline operasional.
- Liveliness focal point PASS: judul/nomor tiket dan aksi sesuai tahap menjadi fokus.
- Liveliness whitespace PASS: rincian, keputusan, hasil dan riwayat dipisah menurut fungsi.
- Liveliness accent PASS: teal terbatas pada tujuan aktif dan aksi utama.
- Liveliness identity PASS: nomor HD dan label bernomor mengikuti motif workspace.
- Liveliness design read PASS: alasan queue terpisah dan tab TS tertulis pada DESIGN.md.
- C-1 PASS: tampilan dan tindakan mengikuti urutan approval yang dikonfirmasi.
- C-2 PASS: semua tindakan mempunyai endpoint dan validasi server.
- C-3 PASS: modul melayani pengajuan, approval, penanganan dan riwayat yang diminta.
- C-4 PASS: kosong, role berbeda, penolakan, keputusan bersamaan dan breakpoint diuji.
- C-5 PASS: angka/status berasal dari database; hasil pengujian dicatat sesuai bukti.
- R-05 PASS: memperluas tabel dan editor workspace tanpa template pemasaran.
- R-11 PASS: radius kontrol mengikuti CSS proyek.
- R-15 PASS: CTA bernama Ajukan tiket, Simpan keputusan, Ambil penanganan dan Selesaikan tiket.
- R-16 PASS: copy operasional tanpa jargon pemasaran.
- R-20 PASS: nomor tiket, urutan approval dan jejak pelaku menegaskan konteks helpdesk.
- R-21 PASS: tema mengikuti pilihan pengguna sebelumnya.
- R-29 PASS: tidak menambah warna inti.
- R-30 PASS: mengembangkan desain proyek tanpa menyalin produk lain.
- R-31 PASS: alasan hierarki antrean, form dan timeline tertulis di DESIGN.md.
