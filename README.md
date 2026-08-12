<div align="center">
  <h1>Harust</h1>
  <p><strong>Kerangka kerja web Rust bergaya Laravel.</strong></p>
  <p>Bawa pengalaman Developer Experience (DX) yang mulus ke dunia sistem terkompilasi tingkat rendah dengan SeaORM, Redis, WebSockets, dan CLI Artisan.</p>
</div>

---

## Mengapa Harust Dibuat?

Saat membangun aplikasi web (*full-stack app*) dengan Rust, pengembang sering kali dihadapkan pada dilema: Rust menawarkan performa mentah yang luar biasa dan keamanan memori tanpa *garbage collector*, namun **Developer Experience (DX)**-nya sering kali terasa berat. Anda harus merakit *router*, *middleware*, koneksi basis data, *caching*, dan otentikasi dari nol menggunakan puluhan *crate* yang berbeda.

Di ekosistem PHP, **Laravel** menyelesaikan masalah ini dengan menyediakan segalanya di dalam kotak (*batteries-included*). **Harust lahir untuk membawa keajaiban Laravel ke dalam ekosistem Rust.** 

Harust mengabstraksi kompleksitas (*boilerplate*) dari *Axum*, *SeaORM*, dan *Redis*, memberikan Anda arsitektur MVC yang bersih, sistem CLI (Artisan), dan alat-alat produktivitas instan tanpa mengorbankan kecepatan atau keamanan tipe data (*type safety*) khas Rust.

---

## Fitur Utama

- 🚀 **Arsitektur MVC Bawaan**: Struktur folder yang jelas (`app/Http/Controllers`, `app/Models`) langsung dari kotak.
- 🗄️ **SeaORM Integration**: ORM asinkron penuh dengan *Query Builder*, Relasi, dan Migrasi.
- 🛠️ **Artisan CLI**: Hasilkan *Controller*, *Model*, dan *Migration* secara otomatis melalui terminal.
- 🔐 **Keamanan Lapis Baja**: Perlindungan CSRF, *Rate Limiting*, CORS, dan Enkripsi Kata Sandi terintegrasi.
- 🍪 **Otentikasi Terpadu**: Dukungan *Session* berbasis Redis untuk Web dan JWT terenkripsi untuk API.
- ⚡ **Redis Terdistribusi**: Abstraksi *Cache* dan *Queue Worker* persisten yang siap untuk *Horizontal Scaling*.
- 🌐 **WebSockets**: Penyiaran data *real-time* (*Broadcasting*) terintegrasi.
- ⏱️ **Task Scheduler**: Atur pekerjaan kron harian/menitan langsung dari kode, tanpa menyentuh *crontab* peladen.
- 🎨 **Tampilan & SPA**: Mendukung *Server-Side Rendering* (Tera) dan *Single Page Application* (Inertia.js + React + Vite).
- 🛠️ **Tinker REPL**: Konsol interaktif (menggunakan mesin Rhai) untuk bereksperimen dengan aplikasi Anda secara *live*.

---

## Mulai Cepat (Quick Start)

### 1. Instalasi

Harust menggunakan arsitektur *workspace* standar Rust. Klon repositori ini dan masuk ke direktori:

```bash
git clone https://github.com/username/harust.git
cd harust
```

### 2. Konfigurasi Lingkungan

Salin berkas `.env.example` menjadi `.env` dan atur konfigurasi basis data Anda:

```bash
cp .env.example .env
```

### 3. Migrasi Database

Harust dilengkapi dengan CLI *Artisan*. Jalankan migrasi untuk membuat tabel dasar:

```bash
cargo run --bin artisan migrate
```

### 4. Hello World (Membuat Controller)

Gunakan *Artisan* untuk membuat *Controller* baru:

```bash
cargo run --bin artisan make:controller HomeController
```

Buka `app/Http/Controllers/home_controller.rs` dan tambahkan logika:

```rust
use axum::response::IntoResponse;
use harust_framework::state::AppState;
use std::sync::Arc;

pub async fn index(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    "Hello World dari Harust!"
}
```

Daftarkan di `routes/web.rs` dan jalankan server:

```bash
cargo run --bin harust
```

Server Anda kini berjalan di `http://127.0.0.1:3000`!

---

## Dokumentasi Lengkap

Untuk panduan mendalam, silakan baca dokumentasi kami:

- **Memulai**:
  - [Instalasi](docs/getting-started/installation.md)
  - [Aplikasi Pertama](docs/getting-started/first-app.md)
  - [Struktur Proyek](docs/getting-started/project-structure.md)
- **Konsep Inti**:
  - [Arsitektur & SOLID](docs/concepts/architecture.md)
  - [Routing & Middleware](docs/concepts/routing.md)
  - [Dependency Injection](docs/concepts/dependency-injection.md)
- **Tutorial & Panduan**:
  - [Membangun REST API](docs/tutorials/rest-api.md)
  - [Otentikasi & Keamanan](docs/tutorials/authentication.md)
  - [Deployment (Docker)](docs/guides/deployment.md)

---

## Contoh Proyek (Examples)

Kami menyediakan beberapa contoh implementasi di dalam direktori `/examples`:
- `examples/hello-world`: Proyek paling dasar.
- `examples/rest-api`: Implementasi CRUD dengan JSON.
- `examples/authentication`: Sistem masuk (*Login*) dengan Sesi Redis.
- `examples/websocket`: Aplikasi obrolan (*Chat*) waktu nyata.

*(Catatan: Direktori ini akan segera tersedia di pembaruan berikutnya).*

---

## Status Proyek

**Stabilitas**: Stabil / Production-Ready (v1.0).

**Roadmap**:
- Penambahan dukungan *Authorization* (Gates & Policies).
- Dukungan *Driver* basis data tambahan.
- Penyempurnaan dokumentasi lanjutan.

---

## Berkontribusi

Kami sangat menyambut kontribusi dari komunitas! Silakan baca [Panduan Kontribusi](CONTRIBUTING.md) sebelum mengirimkan *Pull Request*.

## Lisensi

Harust dirilis di bawah lisensi [MIT](LICENSE).
