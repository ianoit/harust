# Instalasi

## Apa Fungsi Fitur Ini?

Halaman ini akan memandu Anda mempersiapkan lingkungan pengembangan lokal Anda agar dapat menjalankan Harust dengan sempurna.

## Masalah Yang Diselesaikan

Rust memiliki ekosistem yang berbeda dengan bahasa pemrograman lain seperti PHP atau Node.js. Alih-alih menggunakan `composer` atau `npm`, Rust menggunakan `cargo`. Panduan ini memastikan Anda menginstal semua dependensi eksternal (seperti database dan Redis) yang dibutuhkan oleh arsitektur *Enterprise* Harust.

## Kapan Digunakan

Gunakan panduan ini saat Anda pertama kali mengkloning (*clone*) repositori Harust ke komputer baru, atau saat melakukan *onboarding* anggota tim baru ke dalam proyek.

## Cara Kerja

Harust membutuhkan beberapa komponen utama:
1. **Rust Toolchain**: Kompilator utama.
2. **Database Engine**: PostgreSQL, MySQL, atau SQLite.
3. **Redis**: Digunakan untuk menyimpan sesi Web, *Cache*, dan *Background Jobs*.

---

## Contoh Paling Sederhana (Langkah Instalasi)

### 1. Pasang Rust
Jika Anda belum memiliki Rust, instal melalui [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. Pasang Dependensi Sistem
Harust membutuhkan Redis untuk *Caching* dan *Queue*. 
- **Mac (Homebrew)**: `brew install redis && brew services start redis`
- **Linux (Ubuntu)**: `sudo apt install redis-server && sudo systemctl start redis`

### 3. Klon Repositori

```bash
git clone https://github.com/username/harust.git
cd harust
```

### 4. Konfigurasi Lingkungan (.env)
Salin berkas bawaan dan sesuaikan kredensial Anda:

```bash
cp .env.example .env
```

Buka berkas `.env` dan pastikan `DATABASE_URL` dan `REDIS_URL` sudah benar:

```ini
DATABASE_URL=postgres://user:password@localhost/harust_db
REDIS_URL=redis://127.0.0.1:6379/
```

### 5. Kompilasi & Jalankan!

Harust terdiri dari kerangka kerja inti dan aplikasi pengguna. Untuk menjalankan aplikasi:

```bash
cargo run --bin harust
```

Saat pertama kali dijalankan, Rust akan mengunduh dan mengkompilasi ratusan pustaka (seperti `axum`, `tokio`, `seaorm`). Proses ini mungkin memakan waktu beberapa menit.

---

## Kesalahan Umum

1. **`Connection Refused` pada Redis**: Terjadi jika server Redis Anda belum menyala. Pastikan Redis berjalan di latar belakang.
2. **`Database Error: Does not exist`**: Anda harus membuat database kosong secara manual di PostgreSQL/MySQL Anda sebelum menjalankan migrasi Harust.

## FAQ

**T: Apakah saya wajib menggunakan Redis?**
J: Secara *default*, ya. Harust dirancang untuk siap menghadapi lalu lintas tinggi (*High Traffic*), sehingga memori sementara seperti Sesi dan Antrean (*Queue*) dikonfigurasi untuk terdistribusi via Redis.

**T: Berapa lama waktu kompilasi (*Build Time*)?**
J: Kompilasi pertama kali bisa memakan waktu 1-3 menit. Namun, kompilasi selanjutnya (*incremental build*) hanya akan memakan waktu 2-5 detik.

## Ringkasan

- Instal Rust melalui `rustup`.
- Pastikan Redis dan Database Server menyala.
- Konfigurasi `.env`.
- Jalankan `cargo run --bin harust`.
