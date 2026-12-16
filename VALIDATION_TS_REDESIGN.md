# Pembaruan tampilan TS Helpdesk

20 November 2026. Pengguna memilih pembaruan seluruh tampilan TS: catatan manual,
form/detail, tiket aktif, dan riwayat selesai. Tidak ada tabel/migrasi baru atau
perubahan data pada schema utama. Tidak ada perubahan konfigurasi SSO/.env.

## Perubahan dan data

- Ringkasan catatan: total, troubleshooting tercatat/belum diisi, aplikasi terwakili.
- Tiket aktif: approved/in_progress, menunggu, sedang ditangani, jumlah aplikasi.
- Riwayat: resolved, aplikasi, dan jumlah yang diselesaikan pengguna saat ini.
- Ringkasan memakai agregat database dengan filter yang sama seperti daftar.
  Filter kepemilikan tiket untuk pengguna nonpetugas tetap diterapkan pada hitungan.
- Filter aplikasi/pencarian dipertahankan, ditambah tanggal dari/sampai. Periode
  menggunakan created_at pada catatan/tiket aktif, resolved_at pada riwayat.
  Batas akhir eksklusif tengah malam berikutnya, zona Asia/Bangkok seperti tampilan
  yang sudah ada. Tanggal kalender/rentang invalid menghasilkan 422.
- CSV dan pagination catatan membawa filter tanggal; halaman berlebih diklem ke
  halaman terakhir. Riwayat diurutkan menurut waktu penyelesaian terbaru.
- Tabel catatan memperlihatkan kelengkapan troubleshooting, pembuat/pengubah/waktu.
  Form dipecah berdasarkan aplikasi, kendala, pemeriksaan/hasil. Panduan di samping
  pada desktop dan ditumpuk pada ponsel. Detail mendahulukan isi, lalu audit.

## Pengujian

- Build dan 12 unit test lulus; validasi mencakup tahun kabisat, tanggal tidak
  valid, format yang salah, rentang terbalik, dan karakter non-ASCII/injeksi.
- Format dan clippy semua target -D warnings lulus.
- Browser baru: 4 lulus (4,7 menit termasuk setup). Memverifikasi ringkasan,
  inklusivitas batas hari UTC+7, CSV sama dengan daftar, pagination, penggunaan
  resolved_at pada riwayat, urutan, read-only, dan hitungan terbatas tiket sendiri.
- Screenshot 390/1440 px memeriksa daftar/form/detail/aktif/riwayat. Tidak ada
  overflow halaman; tabel punya scroll internal. Fokus keyboard textarea terlihat.
- Regresi pencatatan/export/RBAC lama lulus (1,2 menit). Regresi workflow tiket
  lulus (1,3 menit), termasuk approval SPV/Manajer, penanganan, penyelesaian,
  penolakan perubahan riwayat, race approval, dan viewport 375/768/1024/1440 px.
- Total 6 skenario browser lulus melalui dua instance/schema yang terpisah.

Fixture tanggal hanya dipasang jika TEST_TS_REDESIGN=true. examples/seed_ts_ui.rs
menolak schema selain test_helpdesk_ diikuti angka, sebelum membuka koneksi untuk
seed. Kasus regresi memakai instance/schema segar tanpa fixture. Tidak ada dataset
contoh yang dimasukkan ke aplikasi utama. Tes memakai pool timeout 60 detik dan
startup allowance test 600 detik; default aplikasi tidak berubah pada pekerjaan ini.

## Review visual dan Delivery Gate

Design Read mengikuti DESIGN.md: workspace operator IT, sidebar gelap, permukaan
terang, Segoe UI, aksen teal. ENERGY 2 / RHYTHM 2 / MOTION 1 tetap berlaku.
Ringkasan berbentuk satu strip metrik, tanpa grafik/performa/aktivitas rekaan.
Teal menandai total utama, kelengkapan tercatat, pilihan tab dan tombol utama.
Panduan form memakai latar soft yang sudah ada untuk membedakan bantuan dari input.

Screenshot diperiksa: ts-redesign-list-1440/390, form-1440, detail-390,
history-1440, active-390 di .local. Warna teks yang dipakai tetap palet lama;
kontras dihitung: teal/putih 6,34; teal/soft 5,50; muted/putih 6,23;
muted/paper 5,69. Tidak ada indikator yang bergantung pada warna saja.

Gate diterapkan pada layar TS yang diubah:

- Tidak ada gradient/glow, glass, background dekoratif, fake terminal, ilustrasi,
  aset stok, ikon generik atau typeface baru. Tidak ada branding atau klaim rekaan.
- Hierarki tetap H1 halaman, H2 konteks, H3 bagian form/tabel; metrik menggunakan
  definition list dan region bernama. Tidak ada hero atau kartu marketing.
- Semua filter/tombol/tautan bekerja, termasuk export dengan periode, reset,
  detail/edit dan tautan Knowledge yang mengikuti izin. Tidak ada kontrol dummy.
- Label input, keyboard, fokus, status teks dan scroll-region dipertahankan.
  Tidak ada animasi baru; reduced-motion global tetap berlaku.
- Form/panduan dan detail menumpuk di ponsel. Tabel tidak memaksa overflow halaman.
  Empty state, input aplikasi kosong, dan read-only memakai kondisi nyata.
- Angka berasal dari query, bukan hardcode UI. Data bertanggal dalam screenshot
  hanya fixture test terpisah. Kelengkapan catatan dibedakan dari status tiket.

Panduan penggunaan diperbarui di docs/TS_HELPDESK.md.
