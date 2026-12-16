# TS Helpdesk export

19 November 2026. Tidak ada perubahan tabel, migrasi, atau data schema utama.

## Pemeriksaan

- Clippy semua target dengan `-D warnings`, format, build dan tujuh unit test lulus.
- Unit CSV memeriksa koma, kutip ganda, baris baru, Unicode dan awalan formula
  spreadsheet. Setiap field dikutip; record menggunakan CRLF dan file UTF-8 BOM.
- Browser Chrome: `npm test -- tests/records.spec.cjs` lulus (1,8 menit), memakai
  PostgreSQL schema `test_helpdesk_*` melalui fixture terpisah.
- Tombol mengunduh `laporan-ts-helpdesk.csv`; filter WMS hanya menghasilkan WMS,
  isi troubleshooting multiline lengkap, hasil kosong hanya header.
- Dari halaman kedua daftar ERP, laporan berisi semua 51 catatan ERP, tanpa WMS.
- Role pembaca dapat export; pencabutan Baca menghasilkan 403; tanpa sesi diarahkan
  ke login. Tidak memerlukan izin Edit atau menu baru dalam Master Menu.
- Regresi create/edit/delete aplikasi dan TS, pagination, aplikasi nonaktif,
  penolakan CSRF dan role, serta keyboard/form juga lulus pada skenario yang sama.
- Tidak ada overflow dokumen pada 375, 768, 1024 dan 1440 px. Screenshot toolbar
  desktop dan ponsel diperiksa: `.local/screenshots/ts-helpdesk-1440.png` dan
  `.local/screenshots/ts-helpdesk-375.png`.
- Download ditentukan oleh header `Content-Disposition` dari server. Link tidak
  memaksakan atribut download, sehingga redirect login tetap berupa navigasi.

Laporan berbentuk CSV, bukan XLSX atau PDF. Export mengikuti filter yang sudah
diterapkan, tanpa batas halaman. Isi yang berpotensi ditafsirkan sebagai formula
diberi awalan apostrof. Tidak mengklaim pengujian beban atau sertifikasi keamanan.

## Delivery Gate

- R-02 PASS: label dan dokumentasi baru tidak memakai em dash.
- R-03 PASS: toolbar diperiksa pada empat lebar tanpa overflow dokumen.
- R-17 PASS: jumlah catatan berasal dari PostgreSQL.
- R-18 PASS: tidak menambah testimoni atau identitas fiktif.
- R-23 PASS: export diminta pengguna; tidak membuat aset atau navigasi baru.
- R-24 PASS: link export membuka endpoint nyata yang diuji.
- R-25 PASS: token secondary button lama dipakai; ink/putih 14,61:1.
- R-26 PASS: klik export menghasilkan unduhan nyata dan isi diperiksa.
- R-27 PASS: hasil kosong menghasilkan header; akses gagal mengikuti error/login lama.
- R-28 PASS: tidak menambahkan FAQ.
- R-32 PASS: link native dapat difokuskan; keyboard shell/form diuji skenario TS.
- R-33 PASS: perubahan ditulis pada source Rust melalui patch.
- R-34 PASS: menggunakan tema proyek tanpa toggle tambahan.
- R-35 PASS: build, unit dan browser lulus; screenshot desktop/mobile diperiksa.
- R-36 PASS: hasil, format dan batas pengujian disebutkan sesuai bukti.
- R-37 PASS: alasan export sekunder tercatat pada DESIGN.md.
- R-38 PASS: laporan berasal dari database; fixture hanya pada schema tes.
- R-39 PASS: link memiliki nama jelas, focus/hover native dari CSS proyek.
- R-40 PASS: tidak menambahkan media, script atau klaim performa.
- R-01 PASS: teal tetap untuk tambah; export memakai secondary button.
- R-04 PASS: tidak menambahkan ikon.
- R-06 PASS: font dan skala kontrol mengikuti proyek.
- R-07 PASS: tidak menambahkan pola background.
- R-08 PASS: label export tidak memakai panah dekoratif.
- R-09 PASS: tidak menambahkan badge.
- R-10 PASS: tidak menambahkan glassmorphism.
- R-12 PASS: tidak menambahkan shadow.
- R-13 PASS: tidak menambahkan glow.
- R-14 PASS: tidak menambahkan feature cards.
- R-19 PASS: motion/reduced-motion proyek dipertahankan.
- R-22 PASS: tidak menambahkan ilustrasi.
- Liveliness dials PASS: ENERGY 2 / RHYTHM 2 / MOTION 1 dari DESIGN.md.
- Liveliness consistency PASS: tabel dan toolbar operasional tetap menjadi struktur utama.
- Liveliness focal point PASS: tambah tetap primary; export merupakan aksi sekunder.
- Liveliness whitespace PASS: kelompok aksi dibedakan dari jumlah catatan dan filter.
- Liveliness accent PASS: aksen teal tetap terbatas pada aksi utama dan navigasi.
- Liveliness identity PASS: kode aplikasi dan nomor TS dipertahankan.
- Liveliness design read PASS: alasan penempatan export tertulis pada DESIGN.md.
- C-1 PASS: penempatan export mengikuti laporan atas daftar yang sedang dibaca.
- C-2 PASS: link mengunduh CSV lengkap sesuai filter.
- C-3 PASS: hanya menambah kebutuhan laporan yang diminta.
- C-4 PASS: role, hasil kosong, lintas halaman dan empat breakpoint diuji.
- C-5 PASS: isi laporan berasal dari data tanpa klaim fiktif.
- R-05 PASS: struktur toolbar dan tabel lama dipertahankan.
- R-11 PASS: menggunakan radius kontrol lama.
- R-15 PASS: CTA menyebut Export laporan (CSV).
- R-16 PASS: copy operasional tanpa jargon pemasaran.
- R-20 PASS: laporan memakai kolom trouble dan penanganan helpdesk.
- R-21 PASS: tema tetap mengikuti pilihan pengguna.
- R-29 PASS: tidak menambah warna inti.
- R-30 PASS: mengembangkan workspace yang ada tanpa menyalin produk lain.
- R-31 PASS: alasan visual tercatat dalam DESIGN.md.
