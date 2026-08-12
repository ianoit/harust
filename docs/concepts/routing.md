# Routing

## Apa Fungsi Fitur Ini?

*Routing* adalah peta navigasi aplikasi Anda. Ia bertugas menghubungkan URL yang diketik pengguna di peramban dengan fungsi spesifik di dalam kode Anda (biasanya *Controller*).

## Masalah Yang Diselesaikan

Aplikasi web menerima puluhan permintaan berbeda setiap detiknya (`GET /users`, `POST /login`, `PUT /profile`). Modul perutean (*routing engine*) menganalisis *Method* HTTP dan URL yang masuk, lalu mendistribusikannya secara elegan tanpa Anda harus menulis deretan statemen `if-else` raksasa secara manual.

## Cara Kerja

Harust dibangun di atas kerangka kerja mikro **Axum**. Seluruh pendaftaran rute di Harust secara transparan diteruskan ke mesin perutean Axum yang terbukti sangat cepat.

Berkas rute diletakkan di direktori `routes/`:
- `web.rs`: Untuk aplikasi web tradisional (Tampilan HTML, menggunakan Sesi dan perlindungan CSRF).
- `api.rs`: Untuk aplikasi antarmuka JSON (tanpa Sesi, divalidasi dengan JWT).
- `channels.rs`: Untuk koneksi persisten WebSockets.

---

## Contoh Paling Sederhana

Buka `routes/web.rs` dan daftarkan *Closure* (Fungsi anonim) sederhana:

```rust
use axum::{routing::get, Router};
use harust_framework::state::AppState;

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/halo", get(|| async { "Halo dari Harust!" }))
}
```

Jika Anda ingin menunjuk ke fungsi di dalam kelas *Controller*:

```rust
use crate::app::Http::Controllers::home_controller;

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(home_controller::index))
        .route("/submit", post(home_controller::store))
}
```

## Ekstraksi Parameter (Path Variables)

Bagaimana jika Anda ingin mendapatkan ID spesifik, seperti `/users/12`?

```rust
use axum::extract::Path;

async fn get_user(Path(user_id): Path<i32>) -> String {
    format!("Menampilkan pengguna bernomor {}", user_id)
}

// Di dalam routes()
Router::new().route("/users/:user_id", get(get_user))
```

## Kesalahan Umum

- **Konflik Rute**: Anda tidak bisa memiliki dua rute persis sama seperti `get("/users")` dan `get("/users")`. Axum akan mengalami *panic* (kesalahan fatal) saat aplikasi baru dinyalakan.
- **Urutan Trait `State`**: (Lihat penjelasan Rust di bawah).

## Penjelasan Kode Khusus Rust

**Aturan Emas Ekstraktor Axum:**
Dalam mendefinisikan argumen *Controller*, urutan parameter **sangat penting**. Di Axum, apa pun yang mengkonsumsi tubuh permintaan (seperti `Json`, `Form`, atau `Bytes`) harus selalu diletakkan sebagai **argumen terakhir** di dalam parameter fungsi.

Selain itu, jika Anda mengekstrak `State`, ia sebaiknya diletakkan di bagian depan atau sebelum pengonsumsi *Body*.

```rust
// BENAR ✅
async fn store(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Json(payload): Json<MyStruct>, // Pengonsumsi body (TERAKHIR)
) { ... }

// SALAH ❌ (Tidak akan bisa dikompilasi)
async fn store(
    Json(payload): Json<MyStruct>, // SALAH! Diletakkan di depan
    State(state): State<Arc<AppState>>,
) { ... }
```

## Ringkasan

- Rute adalah jembatan antara URL peramban dan kode *Controller*.
- Definisi rute dipisahkan menjadi `web.rs` dan `api.rs` berdasarkan tingkat keamanan yang dibutuhkan.
- Axum menyediakan struktur *Extractor* (`Path`, `Query`, `Json`) untuk menarik data dari URL secara otomatis.
