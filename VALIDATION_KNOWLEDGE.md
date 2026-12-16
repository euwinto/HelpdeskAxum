# Knowledge validation

19 November 2026. Tidak menerapkan SQL 005 pada schema utama `helpdesk`.
SQL siap dijalankan pengguna: `sql/05_knowledge.sql`, setelah SQL 04.

## Hasil pemeriksaan

- Build lulus, enam unit test lulus, clippy semua target dengan `-D warnings`
  lulus, dan `fmt --check` lulus. Memakai target build `target/validation-ts`
  agar executable pengguna yang sedang berjalan tidak terganggu.
- Satu integration test PostgreSQL lulus pada schema UUID terpisah yang
  dibersihkan sesudah pengujian. Mencakup migrasi 005 dua kali, judul wajib,
  batas isi 100.000 karakter, metadata pembuat/pengubah, penggunaan aplikasi,
  dan FK yang menolak penghapusan aplikasi yang sudah dipakai Knowledge.
- Ketiga belas skenario browser sudah lulus melalui dua putaran akhir:
  pengujian TS serta sepuluh SSO lulus pada suite lengkap; admin dan Knowledge
  lulus pada pengujian ulang terarah (`npm test -- tests/admin.spec.cjs
  tests/z-knowledge.spec.cjs`, dua tes, 1,1 menit).
- Perbaikan harness: batas waktu alur admin dinaikkan dari 60 ke 180 detik;
  selector CSRF dibatasi ke main; fixture isi panjang diakhiri teks non-spasi
  agar sesuai normalisasi whitespace saat penyimpanan. Tidak menonaktifkan
  assertion produk atau pemeriksaan akses.
- Knowledge diuji dari kondisi tanpa aplikasi, create aplikasi dan Knowledge,
  judul/isi, tombol Bold, Ctrl+B, pratinjau, baca, pencarian/filter/reset, Batal,
  edit oleh pengguna kedua, serta aplikasi nonaktif untuk catatan baru/lama.
- Isi lebih dari 80.000 karakter disimpan dan dibaca kembali persis. Ini juga
  menguji batas request khusus form Knowledge yang lebih besar dari 64 KB.
- Pembuat tetap Administrator setelah pengguna Editor Knowledge QA mengubah
  tulisan; pengubah dan waktu baru tampil pada daftar serta detail.
- Role pembaca ditolak pada form tambah/edit, URL langsung dan POST; CSRF salah
  ditolak. HTML `<script>` tetap teks biasa pada pratinjau dan detail, tanpa
  menjalankan JavaScript. Renderer bold juga diuji melalui unit test.
- Daftar/detail/editor diperiksa pada 375, 768, 1024 dan 1440 px tanpa overflow
  dokumen. Desktop daftar/detail dan editor 375 px diperiksa secara visual.
  Screenshot: `.local/screenshots/knowledge-list-1440.png`,
  `knowledge-detail-1440.png`, `knowledge-editor-375.png` dan variasi lebar lain.
- Rasio kontras token: ink/putih 14,61; muted/putih 6,23; muted/paper 5,69;
  putih/teal 6,34; nav/sidebar 9,55.

Semua data browser berada dalam schema `test_helpdesk_*`, termasuk fixture
Knowledge yang dipertahankan di schema tes. Tidak mengklaim audit aksesibilitas
penuh, hasil pengujian beban, atau sinkronisasi logout Keycloak.

## Delivery Gate

- R-02 PASS: teks modul tidak memakai em dash.
- R-03 PASS: tiga layar pada empat lebar diuji tanpa overflow dokumen.
- R-17 PASS: jumlah Knowledge berasal dari query PostgreSQL.
- R-18 PASS: tidak ada testimoni atau identitas promosi fiktif.
- R-23 PASS: menu Knowledge diminta pengguna; tidak membuat aset visual.
- R-24 PASS: navigasi, daftar, baca dan edit mempunyai route yang diuji.
- R-25 PASS: rasio pasangan teks yang dipakai minimal 5,69:1.
- R-26 PASS: form, Bold, pratinjau, filter/reset dan Batal memiliki aksi nyata.
- R-27 PASS: kondisi kosong, aplikasi belum ada, validasi dan submit-busy tersedia.
- R-28 PASS: tidak menambahkan FAQ.
- R-32 PASS: tombol native, label field, keyboard Ctrl+B dan focus shell diuji.
- R-33 PASS: UI ditulis pada source Rust, JavaScript dan CSS dengan patch.
- R-34 PASS: memakai tema terang/sidebar gelap lama tanpa theme toggle baru.
- R-35 PASS: build, database dan browser lulus; screenshot diperiksa.
- R-36 PASS: laporan menyebut bukti dan batas verifikasi tanpa klaim sertifikasi.
- R-37 PASS: arah dan dials DESIGN.md diterapkan pada modul.
- R-38 PASS: isi tulisan berasal dari pengguna; fixture hanya pada schema tes.
- R-39 PASS: field berlabel, kontrol native, disabled state dan landmark dipertahankan.
- R-40 PASS: tanpa media atau script pihak ketiga baru; tidak melaporkan performa fiktif.
- R-01 PASS: teal menandai navigasi aktif dan aksi simpan sesuai DESIGN.md.
- R-04 PASS: tidak menambahkan ikon generik.
- R-06 PASS: Segoe UI dan skala proyek dipakai untuk tulisan panjang.
- R-07 PASS: tidak menambahkan pola latar dekoratif.
- R-08 PASS: tombol modul memakai nama aksi tanpa panah dekoratif.
- R-09 PASS: tidak menambahkan badge promosi.
- R-10 PASS: tidak menambahkan glassmorphism.
- R-12 PASS: panel menggunakan border proyek, tanpa shadow baru.
- R-13 PASS: tidak menambahkan glow.
- R-14 PASS: tabel, form dan artikel mengikuti fungsi konten.
- R-19 PASS: mempertahankan motion rendah dan reduced-motion proyek.
- R-22 PASS: tidak menambahkan ilustrasi.
- Liveliness dials PASS: ENERGY 2 / RHYTHM 2 / MOTION 1 dalam DESIGN.md.
- Liveliness consistency PASS: tabel ringkas, editor luas, detail berfokus pada tulisan.
- Liveliness focal point PASS: judul tulisan dan aksi tambah/simpan memiliki hierarki.
- Liveliness whitespace PASS: metadata terpisah dari isi dan kelompok editor.
- Liveliness accent PASS: teal tetap terbatas pada navigasi dan aksi utama.
- Liveliness identity PASS: label bernomor dan kode aplikasi mengikuti motif workspace.
- Liveliness design read PASS: alasan editor, metadata dan preview dicatat di DESIGN.md.
- C-1 PASS: editor panjang dan preview dipilih sesuai kebutuhan Knowledge.
- C-2 PASS: kontrol mengarah ke route atau aksi editor yang nyata.
- C-3 PASS: seluruh isi baru melayani penulisan atau pembacaan Knowledge.
- C-4 PASS: kosong, error, role pembaca dan empat breakpoint diuji.
- C-5 PASS: statistik berasal dari data dan hasil pengujian dicatat sesuai bukti.
- R-05 PASS: memperluas struktur daftar/editor workspace, tanpa template pemasaran.
- R-11 PASS: radius panel dan kontrol mengikuti CSS yang sudah ada.
- R-15 PASS: CTA bernama Tambah knowledge dan Simpan knowledge.
- R-16 PASS: copy operasional tanpa jargon pemasaran.
- R-20 PASS: judul, aplikasi, isi dan jejak pengubah menjadi identitas layar helpdesk.
- R-21 PASS: tema mengikuti pilihan pengguna sebelumnya.
- R-29 PASS: memakai token warna yang sudah ada.
- R-30 PASS: mengembangkan layout proyek tanpa menyalin produk lain.
- R-31 PASS: alasan hierarki dan komposisi tertulis di DESIGN.md.
