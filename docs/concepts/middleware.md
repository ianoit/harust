# Middleware

## Apa Fungsi Fitur Ini?

*Middleware* bertindak sebagai penjaga gerbang (*security guard*). Ini adalah sepotong kode yang dieksekusi **sebelum** atau **sesudah** peladen (Server) memproses permintaan HTTP Anda.

## Masalah Yang Diselesaikan

Bayangkan Anda memiliki 50 halaman berbeda yang mengharuskan penggunanya untuk *Login*. Menulis logika "Cek apakah pengguna sudah login" secara berulang-ulang di 50 fungsi *Controller* melanggar prinsip *Don't Repeat Yourself* (DRY). *Middleware* mengeksekusi pemeriksaan tersebut sekali saja di satu tempat terpusat.

## Kapan Digunakan

- Pengecekan status login (Otentikasi).
- Pemeriksaan izin Hak Akses (Otorisasi).
- Pencatatan log (*Logging*) durasi kecepatan peladen.
- Perlindungan injeksi peretas (Menyuntikkan *Security Headers* dan CSRF).

## Cara Kerja

*Middleware* di Harust ditumpuk berlapis-lapis seperti bawang (*Onion Pattern*). Permintaan HTTP dari klien akan menembus lapisan luar hingga mencapai pusat (*Controller*), lalu memantul kembali menjadi HTTP Response melewati lapisan yang sama.

```text
Permintaan -> [Logger] -> [Auth Middleware] -> [Controller]
Respons    <- [Logger] <- [Auth Middleware] <- [Controller]
```

---

## Contoh Dunia Nyata (Middleware Otentikasi Sesi Web)

Ini adalah *Middleware* bawaan Harust yang melindungi rute `web.rs`. Jika pengguna belum login, ia akan memblokir (*reject*) koneksi dengan melempar *Error*.

```rust
// framework/src/http/middleware/mod.rs

pub async fn web_auth_middleware(
    session: tower_sessions::Session, // Mengekstrak Sesi Redis secara otomatis
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    
    // 1. Cek apakah di dalam sesi terdapat data User ID
    let user_id: Option<i32> = session.get("auth_user_id").await.unwrap();
        
    if let Some(id) = user_id {
        // 2. Jika ada, sisipkan User ID ke dalam memori siklus request
        request.extensions_mut().insert(id);
        
        // 3. Meneruskan (allow) ke Controller tujuan
        Ok(next.run(request).await)
    } else {
        // 4. Jika belum login, tolak akses dan lemparkan error 401
        Err(AppError::Unauthorized("Akses ditolak. Anda belum login.".into()))
    }
}
```

Untuk menerapkan *Middleware* tersebut ke kumpulan rute:

```rust
// routes/web.rs
Router::new()
    .route("/dashboard", get(dashboard_controller::index))
    .route("/profile", get(profile_controller::show))
    // Semua rute di atas akan di-proteksi oleh middleware ini
    .route_layer(axum::middleware::from_fn(harust_framework::http::middleware::web_auth_middleware))
```

## Penjelasan Kode Khusus Rust

- **`Next`**: Argumen ini merepresentasikan "lapis bawang" berikutnya. Dengan memanggil `next.run(request).await`, Anda mengizinkan siklus permintaan HTTP berlanjut. Jika Anda tidak memanggilnya dan malah mengembalikan `Err()`, permintaan itu terputus (ditolak) secara absolut.
- **`request.extensions_mut()`**: Di Rust, Anda tidak bisa sembarangan menambah atribut ke objek (seperti `req.user = user` di JavaScript). Ekstensi (*Extensions*) menyediakan brankas rahasia bertipe (*type-map*) di dalam setiap HTTP Request untuk berbagi data secara aman antar *Middleware*.

## Ringkasan
- *Middleware* adalah lapisan filter untuk menerima, memblokir, atau memodifikasi arus HTTP.
- Diterapkan menggunakan `.route_layer()` atau `.layer()` pada fungsi Router Axum.
- Sangat dianjurkan untuk logika otentikasi sentral.
