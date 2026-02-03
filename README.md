# Harust Framework 🦀

**Harust** is a high-performance **Rust** microservice framework designed for **Laravel/Lumen** developers. It provides the developer experience (DX) of Eloquent and Lumen's routing, but with the type safety and speed of Rust.

> **Philosophy**: "Feels like Lumen, Runs like Rust."

## 🚀 Key Features

*   **Lumen-like Architecture**: Structure familiar to PHP developers (`app/Http`, `routes/`, `database/`).
*   **"Eloquent" ORM**: Powered by [SeaORM](https://www.sea-ql.org/SeaORM/), featuring Active Record pattern, Relationships, and Migrations.
*   **Multi-Database Support**: Native support for **PostgreSQL**, **MySQL**, and **SQLite** (Polyglot Persistence).
*   **Middleware System**: Global middleware, Route Groups, and standard `Before/After` logic.
*   **Strict Typing**: No runtime reflection. All errors are caught at compile time or explicitly handled.
*   **Central Exception Handling**: All errors mapped to standardized JSON API responses.
*   **High Performance**: Built on `Tokio` (Async Runtime) and `Axum` (Web Server).

## 📂 Project Structure

```text
harust/
├── app/
│   ├── Exceptions/         # Central Error Handling
│   ├── Http/
│   │   ├── Controllers/    # Request Handlers
│   │   └── Middleware/     # Auth, Logging, etc.
│   ├── Models/             # Active Record Models (User, Post)
│   └── Providers/          # DI Container (AppState)
├── bin/                    # CLI Tools (Artisan)
├── config/                 # Configuration Logic
├── database/               # DB Connection & Migrations
├── routes/                 # Route Definitions (api.rs)
├── .env                    # Environment Variables
├── Cargo.toml              # Dependencies
└── main.rs                 # Application Entry Point (Kernel)
```

## 🛠️ Getting Started

### 1. Prerequisites
*   Rust (latest stable)
*   PostgreSQL / MySQL / SQLite

### 2. Configuration (`.env`)
Copy the example environment file and configure your databases.

```ini
RUST_LOG=debug
DATABASE_URL=postgres://user:pass@localhost:5432/harust_db
DB_MYSQL_URL=mysql://user:pass@localhost:3306/secondary_db
DB_SQLITE_URL=sqlite://./local.db
```

### 3. Run the Server
Use the **Artisan** CLI wrapper or standard cargo command.

```bash
# Via Artisan (Recommended)
cargo run --bin artisan serve

# Native Cargo
cargo run --bin harust
```

Server runs at `http://127.0.0.1:8000`.

---

## 📖 Usage Guide

### 1. "Eloquent" ORM (Active Record)

Harust uses **SeaORM** wrapped to feel like Eloquent.

**Defining a Model (`app/Models/user.rs`)**
```rust
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Deserialize, Serialize, Validate)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub email: String,
    // ...
}
```

**Using in Controller (`app/Http/Controllers/user_controller.rs`)**
```rust
// GET /users
pub async fn index(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    // Equivalent: User::orderBy('id', 'desc')->get();
    let users = user::Entity::find()
        .order_by_desc(user::Column::Id)
        .all(&state.db.default)
        .await?;

    Ok(Json(json!(users)))
}

// POST /users
pub async fn store(State(state): State<AppState>, Json(payload): Json<user::Model>) -> Result<Json<Value>, AppError> {
    // Equivalent: $user = new User($payload); $user->save();
    let new_user = user::ActiveModel {
        name: Set(payload.name),
        email: Set(payload.email),
        ..Default::default()
    };
    
    let res = new_user.insert(&state.db.default).await?;
    Ok(Json(json!(res)))
}
```

### 2. Routing & Middleware (`routes/api.rs`)

Routing supports grouping and middleware layering, just like Lumen.

```rust
pub fn routes(state: AppState) -> Router<AppState> {
    // Protected Routes Group
    let protected = Router::new()
        .route("/users", get(user_controller::index))
        .route_layer(middleware::from_fn(Middleware::auth_middleware)); // ->middleware('auth')

    // Public Routes
    let public = Router::new()
        .route("/login", post(auth_controller::login));

    Router::new()
        .merge(public)
        .merge(protected)
}
```

### 3. Multiple Databases

Access different connections via the `state` object.

```rust
// Access Default (Postgres)
let db = &state.db.default;

// Access MySQL
let mysql = state.db.connection(Some("mysql"));

// Usage
let log = Log::ActiveModel { ... };
log.insert(mysql).await?;
```

### 4. CLI Tools ("Artisan")

Harust includes a basic CLI helper.

```bash
# Create a new Controller
cargo run --bin artisan make:controller ProductController

# Create a new Model
cargo run --bin artisan make:model Product

# Run Migrations (Wrapper)
cargo run --bin artisan migrate
```

## ⚠️ Trade-offs (Rust vs PHP)

1.  **Strictness**: You cannot access properties dynamically (`$user->something`). You must define structs.
2.  **Compilation**: You must compile (`cargo build`) before running. No "edit and refresh" instant feedback loop (though `cargo watch` helps).
3.  **Async**: You must use `.await` on all Database calls.

---

License: MIT
