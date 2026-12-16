# Sidebar kecil/besar

20 November 2026. Desktop >=1000px memakai tombol chevron dekat brand untuk
mengubah sidebar dari 250px menjadi rail 80px. Konten workspace mengikuti grid.
Menu tetap berupa link yang sama dengan nomor, title dan accessible name.
Nomor menu tambahan berasal dari ID agar dapat dibedakan. Profile tetap tersedia.

Pilihan disimpan di localStorage helpdesk.sidebar.collapsed, hanya boolean,
tanpa data akun/token. Kegagalan storage ditangani; resize tetap berfungsi untuk
halaman saat itu. Tanpa JavaScript, tombol disembunyikan dan sidebar tetap penuh.
Pada ponsel, CSS rail tidak berlaku dan disclosure navigasi tetap digunakan;
preferensi desktop dipertahankan ketika viewport kembali besar.

## Pengujian

- Build, format dan clippy -D warnings lulus.
- Browser: 3 lulus (4,6 menit termasuk startup), terdiri dari regresi admin dan
  2 kasus sidebar. Memeriksa Enter pada tombol, aria-expanded, lebar 80/250,
  navigasi melalui link ringkas, persistensi reload/pindah halaman, viewport
  390/1440px, pengembalian ukuran, dan localStorage yang diblokir.
- Tidak ada tabel/SQL/konfigurasi SSO baru. Tes memakai schema PostgreSQL terpisah.

Screenshot .local/sidebar-collapsed-desktop.png diperiksa. DESIGN.md tetap
ENERGY 2 / RHYTHM 2 / MOTION 1; nomor menu, warna dan tipografi lama dipakai.
SVG chevron mempunyai fungsi arah kecil/besar, bukan dekorasi. Tombol 44x44px
memiliki label/title, controls/expanded, dan outline putih saat fokus. Label link
tetap tersedia melalui aria-label ketika teks visual disembunyikan. Tidak ada
animasi layout baru; reduced-motion tidak berubah. Gate diterapkan pada kontrol,
rail dan reflow yang diubah, dengan navigasi/otorisasi asli tetap dipertahankan.
