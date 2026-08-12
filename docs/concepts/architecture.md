# Arsitektur & Prinsip SOLID

## Apa Fungsi Fitur Ini?

Halaman ini menguraikan filosofi desain (*design philosophy*) yang mendasari kerangka kerja Harust. Jika Anda ingin berkontribusi pada pengembangan inti kerangka kerja atau menulis ulang lapisan utamanya, ini adalah bacaan wajib.

## Masalah Yang Diselesaikan

Kerangka kerja web yang buruk menumpuk semua logika dalam satu fungsi yang panjang ("Spaghetti Code"). Jika Anda ingin mengganti pustaka basis data, Anda harus merombak seluruh aplikasi. Harust menyelesaikan masalah skalabilitas (*scalability*) teknis ini dengan menerapkan **Prinsip SOLID** dan **Pembalikan Kontrol (Inversion of Control)** secara ekstrem.

## Cara Kerja (Prinsip SOLID di Harust)

### 1. Single Responsibility Principle (SRP)
*Setiap modul hanya melakukan satu hal.*
Di dalam `framework/src/`, kami memisahkan entitas ke dalam modul-modul terkecil. `RedisManager` tidak tahu menahu tentang *Query Builder* basis data. Ia hanya membuka, menutup, dan membagikan koneksi Redis.

### 2. Open/Closed Principle (OCP)
*Kerangka kerja terbuka untuk perluasan, tapi tertutup untuk modifikasi internal.*
Ingin mengganti sistem *Cache* yang tadinya berbasis Redis menjadi berbasis Memcached? Anda **tidak perlu** mengutak-atik kode di dalam kelas `CacheManager`. Harust menyediakan antarmuka (`CacheDriver`). Anda cukup membuat *struct* `MemcachedDriver`, mengimplementasikan *Trait* tersebut, dan mendaftarkannya (ekstensi).

### 3. Liskov Substitution Principle (LSP)
*Objek implementasi bisa menggantikan abstraksi tanpa mematahkan logika aplikasi.*
Karena kuatnya sistem *Trait Objects* di Rust (`Box<dyn Driver>`), saat kami mengganti mesin antrean (*Queue*) dari `MemoryQueue` ke `RedisQueue`, aplikasi peladen sama sekali tidak menolak kompilasi. Keduanya adalah substitusi yang valid dari bentuk aslinya.

### 4. Interface Segregation Principle (ISP)
*Jangan paksa implementator memakai metode yang tidak ia butuhkan.*
*Trait* abstrak di Harust dirancang sangat ramping. Contohnya, `CacheDriver` hanya mewajibkan implementasi metode `get`, `put`, dan `forget`.

### 5. Dependency Inversion Principle (DIP)
*Logika tingkat tinggi bergantung pada abstraksi, bukan sebaliknya.*
Pilar utama stabilitas Harust. Di kerangka kerja lain, sebuah *Controller* (logika tingkat tinggi) terkadang menginstruksikan pembuatan basis data secara manual. Di Harust, *Controller* **dilarang keras** mengelola siklus hidup komponen internal. Sebagai gantinya, objek raksasa `AppState` disuntikkan ke dalam *Controller* dari luar melalui *Dependency Injection* (`axum::extract::State`). 

---

## Diagram Arsitektur Internal (ASCII)

```text
+-----------------------------------------------------------+
|                        ROUTER (AXUM)                      |
| (Menerima HTTP, Mengeksekusi Middleware, Meneruskan URL)  |
+-----------------------------------------------------------+
                             |
                             v
+-----------------------------------------------------------+
|                      APP STATE (DI)                       |
|   +----+  +-----+  +-----+  +-------+  +--------+         |
|   | DB |  |REDIS|  |CACHE|  |MAILER |  | QUEUE  |         |
|   +----+  +-----+  +-----+  +-------+  +--------+         |
+-----------------------------------------------------------+
                             |
                   (Disuntikkan otomatis)
                             v
+-----------------------------------------------------------+
|                    CONTROLLERS (USER)                     |
|  (Menerima Request, Membaca State, Mengembalikan JSON)    |
+-----------------------------------------------------------+
```

## Penjelasan Kode Khusus Rust

Di dalam repositori Harust, Anda akan sering menjumpai penulisan seperti ini:
`Arc<dyn QueueDriver>` atau `Box<dyn CacheDriver>`

- **`Box<...>`**: Di Rust, ukuran sebuah objek (*size in memory*) harus diketahui saat kompilasi. Karena `CacheDriver` hanyalah sebuah *Trait* (antarmuka/konsep), Rust tidak tahu apakah ukuran aslinya sebesar Redis atau Memory. Membungkusnya dengan `Box` berarti meletakkannya di memori *Heap*, dan Rust cukup mencatat ukuran penunjuknya (*Pointer*).
- **`dyn`**: Singkatan dari *Dynamic Dispatch*. Artinya, resolusi pemanggilan fungsi akan dicari saat aplikasi berjalan (*Runtime*), bukan saat dikompilasi (*Compile-time*). Ini adalah harga kecil yang dibayar untuk fleksibilitas SOLID.

## Kesalahan Umum

1. **Mencoba membuat Singleton Tradisional**: Pola `lazy_static` atau `OnceCell` untuk membuat variabel basis data global adalah *Anti-Pattern* di Harust. Selalu gunakan *Dependency Injection* melalui `AppState`.

## FAQ

**T: Bukankah `Box<dyn Trait>` memperlambat performa Rust?**
J: Ya, *Dynamic Dispatch* sedikit lebih lambat daripada *Static Dispatch* (menggunakan *Generics*). Namun, dalam arsitektur IO-Bound seperti *Web Server* yang menghabiskan 99% waktunya menunggu respons jaringan (seperti kueri SQL), biaya *Dynamic Dispatch* (sekitar beberapa nanodetik) sama sekali tidak signifikan. Kami memilih fleksibilitas pengembangan (DX) daripada optimisasi mikro yang tidak perlu.
