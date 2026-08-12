# Aplikasi Pertama

## Apa Fungsi Fitur Ini?

Halaman ini mendemonstrasikan alur kerja (*workflow*) dasar dalam membangun fitur baru di Harust. Anda akan belajar cara merutekan permintaan HTTP ke dalam fungsi logika (*Controller*).

## Masalah Yang Diselesaikan

Kerangka kerja web sering kali mengubur pengembang dalam lapisan abstraksi yang rumit. Harust menyelesaikan ini dengan mengadaptasi arsitektur Model-View-Controller (MVC) yang sederhana dan intuitif, mirip seperti yang ada di Laravel.

## Cara Kerja

1. Pengguna membuka URL di peramban (*Browser*).
2. `routes/web.rs` menerima URL tersebut dan mencocokkannya dengan *Controller* yang tepat.
3. *Controller* (`app/Http/Controllers/`) mengambil data (melalui injeksi `AppState`).
4. *Controller* mengembalikan respons (String, JSON, atau HTML).

---

## Contoh Dunia Nyata (Membuat Fitur Profil)

Mari kita buat halaman profil sederhana.

### 1. Membuat Controller via Artisan

Harust memiliki asisten CLI bawaan bernama **Artisan**. Alih-alih membuat berkas secara manual, biarkan Artisan melakukannya:

```bash
cargo run --bin artisan make:controller ProfileController
```

Ini akan menghasilkan berkas `app/Http/Controllers/profile_controller.rs`.

### 2. Menulis Logika di Controller

Buka berkas tersebut dan ubah menjadi seperti ini:

```rust
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;
use harust_framework::state::AppState;
use std::sync::Arc;

pub async fn show(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    // Kita bisa mengakses Config atau Database melalui 'state'
    let app_name = &state.config.app_name;
    
    let response = json!({
        "status": "success",
        "message": format!("Selamat datang di Profil pengguna {}", app_name),
        "user": {
            "name": "Rustacean",
            "role": "Developer"
        }
    });

    Json(response)
}
```

### 3. Mendaftarkan Route

Agar *Controller* ini dapat diakses, kita harus mendaftarkannya. Buka `routes/web.rs` dan tambahkan rute baru:

```rust
use axum::{routing::get, Router};
use harust_framework::state::AppState;
use crate::app::Http::Controllers::profile_controller; // Import controller Anda

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        // ... rute lainnya
        .route("/profile", get(profile_controller::show))
}
```

### 4. Uji Coba

Jalankan peladen Anda:

```bash
cargo run --bin harust
```

Buka `http://127.0.0.1:3000/profile` di peramban Anda, dan Anda akan melihat respons JSON!

---

## Penjelasan Kode Khusus Rust

- **`impl IntoResponse`**: Ini adalah *Trait* di Rust. Alih-alih menentukan tipe data respons secara spesifik (seperti String atau Objek JSON), kita memberi tahu Rust "kembalikan tipe data apa pun yang tahu cara mengubah dirinya menjadi HTTP Response".
- **`axum::extract::State`**: Ini adalah pola *Dependency Injection*. Parameter ini tidak dikirim oleh pengguna, melainkan secara otomatis "disuntikkan" oleh peladen Harust yang memegang referensi ke Database, Redis, dan Konfigurasi.

## Kesalahan Umum

- Lupa mendaftarkan modul *Controller* di dalam `app/Http/Controllers/mod.rs`. Jika Anda menggunakan *Artisan*, pastikan berkas baru Anda terekspos (`pub mod profile_controller;`).

## FAQ

**T: Mengapa saya harus mengirim `State<Arc<AppState>>` ke setiap fungsi?**
J: Rust tidak mengizinkan variabel global yang dapat diubah (*mutable global state*) demi keamanan *thread*. `State` adalah cara aman untuk berbagi akses ke basis data di antara ribuan permintaan HTTP serentak tanpa menyebabkan tabrakan memori (*data races*).

## Ringkasan

1. Buat *Controller* dengan Artisan.
2. Tulis logika bisnis dan kembalikan *Response*.
3. Sambungkan URL ke *Controller* di berkas *Routes*.
