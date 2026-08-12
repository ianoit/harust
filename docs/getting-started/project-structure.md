# Struktur Proyek

## Apa Fungsi Fitur Ini?

Halaman ini membedah susunan direktori di dalam kerangka kerja Harust.

## Masalah Yang Diselesaikan

Saat membangun aplikasi besar, kode dapat dengan cepat menjadi "Spaghetti Code" jika tidak ada aturan penempatan. Harust menggunakan arsitektur yang sangat diatur (*opinionated*) berdasarkan standar industri (MVC), sehingga pengembang baru di tim Anda dapat langsung tahu di mana harus mencari kode logika, di mana kode tampilan, dan di mana konfigurasi.

## Kapan Digunakan

Gunakan panduan ini sebagai peta jalan (*roadmap*) saat Anda bingung harus meletakkan berkas spesifik, seperti berkas CSS statis atau skrip Migrasi.

---

## Anatomi Direktori

Jika Anda membuka repositori Harust, Anda akan melihat struktur berikut:

```text
harust/
├── app/                    # Tempat logika bisnis (Aplikasi Anda)
│   ├── Http/
│   │   ├── Controllers/    # Menangani permintaan HTTP
│   │   └── Middleware/     # Filter HTTP khusus aplikasi
│   ├── Models/             # Struktur data & Entity SeaORM
│   └── Providers/          # Layanan aplikasi khusus
│
├── bin/                    # Titik masuk eksekutabel alternatif
│   └── artisan.rs          # CLI Harust (Generator, Migrasi, Tinker)
│
├── database/               # Interaksi basis data level rendah
│   ├── migrations/         # Skrip perubahan skema (Create Table, dll)
│   └── seeders/            # Pengisi data awal (Faker)
│
├── docs/                   # Dokumentasi kerangka kerja
│
├── framework/              # KODE INTI HARUST (Jangan sentuh ini!)
│   ├── Cargo.toml          # Dependensi inti kerangka kerja
│   └── src/                # Modul inti (Router, Cache, Queue, dll)
│
├── public/                 # Berkas publik (CSS, JS, Gambar, Vite Build)
│
├── resources/              # Aset belum dikompilasi
│   ├── js/                 # Berkas React / Vue (Inertia.js)
│   └── views/              # Template HTML Server-Side (Tera)
│
├── routes/                 # Pemetaan URL
│   ├── api.rs              # Rute tanpa sesi (Stateless JWT)
│   ├── channels.rs         # Rute WebSockets
│   └── web.rs              # Rute berbasis peramban (Session & CSRF)
│
├── main.rs                 # Titik masuk eksekutabel utama (Web Server)
├── Cargo.toml              # Dependensi aplikasi pengguna
└── .env                    # Variabel lingkungan
```

---

## Penjelasan Area Kritis

### 1. `app/` (Wilayah Anda)
Ini adalah tempat Anda akan menghabiskan 90% waktu Anda. Semua kelas logika bisnis harus berada di sini.

### 2. `framework/` (Mesin Inti)
Tidak seperti Node.js yang menyembunyikan kerangka kerjanya di dalam `node_modules`, Harust menggunakan arsitektur **Cargo Workspace**. Direktori `framework/` adalah pustaka inti (`harust-framework`). Jika Anda mengubah sesuatu di sini, Anda secara harfiah sedang mengubah mesin kerangka kerja itu sendiri! (Sangat cocok bagi pengembang mahir yang ingin melakukan modifikasi internal).

### 3. `routes/`
Berisi definisi titik akhir (*endpoints*). Berkas dipecah menjadi `web.rs` dan `api.rs` karena keduanya melewati *Middleware* yang berbeda (seperti di Laravel). Rute `web` akan diinjeksi dengan proteksi CSRF dan Sesi, sedangkan rute `api` dibiarkan ringan untuk otentikasi *Stateless* (JWT).

### 4. `public/` vs `resources/`
- Letakkan aset mentah seperti `app.jsx` (React) atau `app.css` di `resources/`. 
- Alat *bundling* terintegrasi (Vite) akan mengkompilasinya dan meletakkannya secara otomatis di `public/build/`. Akses eksternal oleh peramban klien hanya diizinkan ke direktori `public/`.

## Ringkasan
- Logika aplikasi -> `app/`
- Konfigurasi URL -> `routes/`
- Antarmuka visual -> `resources/`
- Modifikasi internal kerangka kerja -> `framework/`
