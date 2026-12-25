# Laras Panel 1.0

Untuk Linux Mint 22.x Cinnamon amd64. Klik dua kali berkas .deb, pasang, lalu buka Laras Panel dari menu. Jalankan aplikasi sebagai pengguna biasa. Paket memakai OpenGL dan GSettings. Kode aplikasi ditulis dalam Rust dengan egui dan eframe.

## Mulai

1. Pilih panel atas atau bawah. Jika hanya ada Mode desain, pastikan Anda masuk ke Cinnamon dan punya panel horizontal.
2. Pada Tata letak, pilih Tengah dan aktifkan opsi jam di kanan. Pastikan applet Grouped window list (daftar jendela berkelompok) sudah ada melalui klik kanan panel → Applet. Laras juga mengenali window-list dan panel-launchers bawaan. Ikon aplikasi berjalan dalam daftar jendela ikut ke tengah. Jam dan ikon baki sistem bawaan ke kanan. Menu Mint tetap di posisi semula kecuali opsi menu diaktifkan. Applet lain di tengah bisa menggeser titik tengah ikon.
3. Aktifkan pengaturan perilaku hanya bila ingin mengganti tinggi dan pengaturan sembunyi dengan nilai di editor.
4. Pada Desain tema, pilih Bening untuk latar transparan atau ubah opasitas, warna, garis dan sudut. Tema berlaku untuk semua panel. Applet yang menentukan gayanya sendiri bisa terlihat berbeda. Pratinjau adalah ilustrasi, bukan pembacaan desktop.
5. Di Tema saya, ketik nama dan simpan. Muat untuk mengedit kembali. Perbarui mengganti tema bernama sama. Klik Terapkan untuk mengubah desktop. Semua bagian yang dicentang diterapkan bersama. Menonaktifkan opsi mempertahankan setelan yang sedang aktif.
6. Gunakan Pulihkan untuk membatalkan perubahan terakhir atau kembali ke kondisi sebelum pemakaian pertama. Pemulihan mengganti keenam pengaturan yang dicadangkan, termasuk perubahan manual berikutnya di panel lain.

## Berkas

Koleksi dan cadangan ada di ~/.config/laras-panel/. Setiap penerapan desain membuat tema baru di ~/.themes/Laras-*/ yang memakai aset tema asal. Pertahankan tema asal. Sebelum menghapus aplikasi, pulihkan panel bila diinginkan. Penghapusan paket tidak menghapus tema atau cadangan. Hapus hanya folder tema buatan Laras yang tidak aktif dan tidak diperlukan untuk pemulihan.

## Build dari sumber

Gunakan Rust stable terbaru dengan Cargo, GCC, dan libglib2.0-bin. Dari direktori Laras jalankan

    cargo test --locked --release
    cargo build --locked --release
    ./target/release/laras-panel

Pengujian menggunakan skema tiruan GSettings dengan backend keyfile terisolasi, termasuk pemeriksaan GUI tanpa layar. Belum diuji langsung pada sesi Cinnamon.
