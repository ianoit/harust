# Dependency Injection & AppState

## Apa Fungsi Fitur Ini?

*Dependency Injection* (DI) adalah teknik di mana komponen-komponen yang dibutuhkan oleh sebuah fungsi (seperti Koneksi Basis Data, Klien Redis, Konfigurasi Mailer) **dikirim (disuntikkan)** dari luar sebagai argumen, alih-alih dibuat sendiri oleh fungsi tersebut dari dalam. 

Di Harust, wadah (Container) raksasa yang menampung seluruh referensi komponen tersebut disebut **`AppState`**.

## Masalah Yang Diselesaikan

1. **Variabel Global yang Buruk**: Di bahasa seperti PHP atau Python, kita sering membuat variabel global (seperti objek PDO Database) agar bisa diakses oleh fungsi apa saja. Namun, variabel global berisiko besar menyebabkan tabrakan memori di lingkungan paralel.
2. **Kendala Unit Testing**: Jika *Controller* Anda secara eksplisit memanggil `Database::connect()` di baris pertamanya, fungsi tersebut tidak akan pernah bisa diuji (*unit testing*) tanpa memutar sebuah peladen PostgreSQL secara riil.

## Cara Kerja

1. **Di Saat Booting (main.rs)**: Harust menginisialisasi Database, Redis, SMTP Mailer, dsb., secara tersendiri.
2. **Penyimpanan di AppState**: Harust membungkus semuanya ke dalam kontainer bernama `AppState`. Setiap properti dibungkus dengan `Arc` (Atomic Reference Counting) agar aman dibagikan melintasi batas-batas thread secara bersamaan.
3. **Penyuntikan ke Router**: `AppState` ditempelkan ke objek Router Axum dengan `.with_state(app_state)`.
4. **Penerimaan di Controller**: Anda cukup memanggil `axum::extract::State` di dalam *Controller*, dan Axum akan mengekstrak objek `AppState` tersebut secara presisi.

---

## Contoh Dunia Nyata (Menggunakan Cache dan DB)

```rust
use axum::response::IntoResponse;
use harust_framework::state::AppState;
use std::sync::Arc;

pub async fn lihat_profil(
    // 1. AppState disuntikkan oleh Axum secara otomatis!
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {

    // 2. Akses Manajer Basis Data (SeaORM)
    let db = &state.db.default;
    
    // 3. Akses Mesin Redis/Cache
    let _ = state.cache.put("last_accessed", "12:00", None).await;
    
    // 4. Akses Broadcast WebSockets
    let _ = state.broadcaster.broadcast("channel-1", "user joined");

    "Profil diproses menggunakan DI!"
}
```

## Penjelasan Kode Khusus Rust

- **Apa itu `Arc`?**: Di Rust, satu variabel hanya boleh dimiliki oleh satu fungsi (Ownership). Jika kita memindahkan (*move*) `AppState` ke satu *Controller*, *Controller* lain tidak akan bisa menggunakannya! 
  - `Arc` (*Atomic Reference Counted*) menyelesaikan ini dengan membungkus `AppState`.
  - Setiap kali *Controller* memanggil `State(state)`, `Arc` hanya menggandakan "Pointer" ke `AppState` dan menaikkan penghitung memori (+1).
  - Ketika *Controller* selesai berjalan, `Arc` menurunkan penghitung (-1).
  - Sangat cepat, hemat memori, dan sepenuhnya aman dari *Data Races*.

## Kesalahan Umum

- Lupa menambahkan `.with_state(app_state)` saat mendaftarkan *Router* besar di `main.rs`. Ini akan menyebabkan kompilator Rust panik karena ia tidak tahu dari mana harus mengambil tipe `State<AppState>` yang diwajibkan oleh *Controller*.

## Ringkasan
- Hindari pembuatan instansi (*instantiation*) koneksi DB di dalam *Controller*.
- Ekstrak semuanya melalui argumen fungsi menggunakan `axum::extract::State`.
- `AppState` memegang semua koneksi internal yang dilindungi oleh pointer cerdas `Arc`.
