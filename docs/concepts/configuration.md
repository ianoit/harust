# Configuration (.env)

## Apa Fungsi Fitur Ini?

Modul Konfigurasi bertugas membaca variabel lingkungan (*Environment Variables*) dari peladen fisik atau dari berkas `.env`, dan mengompilasinya menjadi sebuah struktur tipe-kuat (*strongly typed struct*) bernama `AppConfig`.

## Masalah Yang Diselesaikan

Saat membangun aplikasi *Open Source*, rahasia sensitif (seperti Kata Sandi Database atau Kunci API) tidak boleh diunggah ke GitHub (Hard-code). Variabel harus disesuaikan berdasarkan tempat aplikasi dijalankan (Lokal vs Produksi).

## Cara Kerja

Harust menggunakan modul bawaan `harust_framework::config::AppConfig`. Pada saat aplikasi mulai (`main.rs` atau `artisan.rs`), Harust memanggil pustaka `dotenvy` untuk memuat berkas `.env`, lalu memetakannya secara otomatis ke dalam struktur `AppConfig` menggunakan bantuan makro *Serde*.

---

## Variabel Lingkungan Penting

Berikut adalah variabel bawaan yang wajib Anda tentukan di berkas `.env`:

```ini
APP_NAME=Harust
APP_ENV=local               # Gunakan 'production' di server asli
APP_URL=http://localhost:3000

# 1. Kriptografi (Sangat Penting)
JWT_SECRET=super_secret_key_ubah_di_production

# 2. Database (SeaORM)
DATABASE_URL=postgres://user:password@localhost/nama_db

# 3. Cache & Antrean (Redis)
REDIS_URL=redis://127.0.0.1:6379/

# 4. Keamanan Kecepatan Akses (Rate Limiting)
THROTTLE_LIMIT=100
```

## Membaca Konfigurasi dari Controller

Konfigurasi disimpan di dalam `AppState`. Ini berarti, di mana pun Anda memiliki akses ke *Dependency Injection*, Anda memiliki akses ke konfigurasi.

```rust
use axum::extract::State;
use harust_framework::state::AppState;
use std::sync::Arc;

pub async fn show_config(State(state): State<Arc<AppState>>) -> String {
    let nama_aplikasi = &state.config.app_name;
    let limit_koneksi = state.config.throttle_limit;

    format!("Aplikasi ini bernama {} dengan batas {} RPS.", nama_aplikasi, limit_koneksi)
}
```

## Penjelasan Kode Khusus Rust

Bagaimana teks "100" di `.env` bisa otomatis menjadi angka (`u32`) di `state.config.throttle_limit`?

Hal ini terjadi berkat pustaka **Serde (Serialization/Deserialization)** yang sangat dominan di ekosistem Rust. Serde membaca skema struktur `AppConfig` Anda, mencocokkan nama *field*, dan melangsungkan konversi tipe data secara ajaib saat kompilasi. Jika konversi gagal (misalnya, variabel bernilai `bukan_angka`), peladen tidak akan bisa dinyalakan.

## Kesalahan Umum

- **Gagal Start Peladen**: Pastikan Anda tidak lupa mematikan ekstensi `.example` pada berkas `.env`. Jika peladen tidak mendeteksi `.env` (atau variabel yang ada di dalam OS *production*), kompilator akan panik dan mati.
- **Kunci Rahasia Kosong**: Selalu hasilkan (*generate*) `JWT_SECRET` yang panjang dan rumit. Membiarkan hal ini menjadi `rahasia123` akan mengundang peretas.

## Ringkasan
- Rahasia disimpan di berkas `.env` dan tidak pernah dimasukkan ke Git.
- `AppConfig` mengonversi teks mentah di `.env` menjadi tipe *Rust* yang mutlak.
- Konfigurasi dapat dibaca dari mana saja melalui injeksi `AppState`.
