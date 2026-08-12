use clap::{Parser, Subcommand};
use std::fs;
use std::io::Write;

pub mod tinker;

#[derive(Parser)]
#[command(name = "artisan")]
#[command(about = "Harust CLI (Artisan equivalent)", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Membuat Controller baru
    #[command(name = "make:controller")]
    MakeController {
        name: String,
    },
    /// Membuat Model baru
    #[command(name = "make:model")]
    MakeModel {
        name: String,
    },
    /// Membuat Migrasi baru
    #[command(name = "make:migration")]
    MakeMigration {
        name: String,
    },
    /// Menjalankan Migrasi
    #[command(name = "migrate")]
    Migrate,
    /// Membuat Seeder baru
    #[command(name = "make:seeder")]
    MakeSeeder {
        name: String,
    },
    /// Menjalankan Database Seeder
    #[command(name = "db:seed")]
    DbSeed,
    /// Memasang Harust Breeze (Auth Scaffolding)
    #[command(name = "breeze:install")]
    BreezeInstall,
    /// Membuka Interactive REPL (Tinker)
    #[command(name = "tinker")]
    Tinker,
}

pub fn handle() {
    let cli = Cli::parse();
    handle_command(&cli);
}

pub fn handle_command(cli: &Cli) {
    match &cli.command {
        Commands::MakeController { name } => {
            let filename = format!("app/Http/Controllers/{}.rs", name.to_lowercase());
            println!("Creating controller: {}", filename);
            // Implementasi generator...
            let _ = fs::create_dir_all("app/Http/Controllers");
            if let Ok(mut file) = fs::File::create(&filename) {
                let content = format!("pub struct {};\n\nimpl {} {{\n    //\n}}\n", name, name);
                file.write_all(content.as_bytes()).unwrap();
                println!("Controller {} created successfully.", name);
            }
        }
        Commands::MakeModel { name } => {
            let filename = format!("app/Models/{}.rs", name.to_lowercase());
            println!("Creating model: {}", filename);
            // Implementasi generator...
            let _ = fs::create_dir_all("app/Models");
            if let Ok(mut file) = fs::File::create(&filename) {
                let content = format!("pub struct {};\n\nimpl {} {{\n    //\n}}\n", name, name);
                file.write_all(content.as_bytes()).unwrap();
                println!("Model {} created successfully.", name);
            }
        }
        Commands::MakeMigration { name } => {
            let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
            let file_name = format!("m{}_{}", timestamp, name.to_lowercase());
            let filename = format!("database/migrations/{}.rs", file_name);
            
            let _ = fs::create_dir_all("database/migrations");
            
            // 1. Buat file migrasi
            if let Ok(mut file) = fs::File::create(&filename) {
                let content = format!("use sea_orm_migration::prelude::*;\n\n#[derive(DeriveMigrationName)]\npub struct Migration;\n\n#[async_trait::async_trait]\nimpl MigrationTrait for Migration {{\n    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {{\n        // Tambahkan eksekusi pembuatan tabel di sini\n        todo!()\n    }}\n\n    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {{\n        // Tambahkan eksekusi penghapusan tabel di sini\n        todo!()\n    }}\n}}\n");
                file.write_all(content.as_bytes()).unwrap();
                println!("Migration {} created successfully.", filename);
            }

            // 2. Daftarkan di mod.rs
            let mod_rs_path = "database/migrations/mod.rs";
            if let Ok(mod_content) = fs::read_to_string(mod_rs_path) {
                // Tambahkan 'mod m2023...;' di bawah use
                let mut new_mod = mod_content.replace(
                    "use sea_orm_migration::prelude::*;", 
                    &format!("use sea_orm_migration::prelude::*;\n\nmod {};", file_name)
                );
                // Tambahkan 'Box::new(m2023...::Migration),' ke dalam list vec!
                new_mod = new_mod.replace(
                    "// AUTO-GENERATED-MIGRATIONS-START",
                    &format!("// AUTO-GENERATED-MIGRATIONS-START\n            Box::new({}::Migration),", file_name)
                );
                fs::write(mod_rs_path, new_mod).unwrap();
                println!("Migration {} registered successfully.", file_name);
            }
        }
        Commands::Migrate => {
            // Placeholder, akan di-intercept oleh aplikasi utama.
            println!("Migrate command should be intercepted by artisan.rs");
        }
        Commands::MakeSeeder { name } => {
            let file_name = name.to_lowercase();
            let filename = format!("database/seeders/{}.rs", file_name);
            
            let _ = fs::create_dir_all("database/seeders");
            
            // 1. Buat file seeder
            if let Ok(mut file) = fs::File::create(&filename) {
                let content = format!("use sea_orm::{{DatabaseConnection, DbErr}};\nuse fake::{{faker::name::en::*, faker::internet::en::*, Fake}};\n\npub async fn run(db: &DatabaseConnection) -> Result<(), DbErr> {{\n    tracing::info!(\"Running seeder: {}\");\n    \n    // Contoh penggunaan Faker:\n    // let nama: String = Name().fake();\n    // let email: String = SafeEmail().fake();\n    \n    // Insert ke database menggunakan SeaORM ActiveModel...\n    \n    Ok(())\n}}\n", name);
                file.write_all(content.as_bytes()).unwrap();
                println!("Seeder {} created successfully.", filename);
            }

            // 2. Daftarkan di mod.rs
            let mod_rs_path = "database/seeders/mod.rs";
            if let Ok(mod_content) = fs::read_to_string(mod_rs_path) {
                // Tambahkan 'pub mod name;'
                let mut new_mod = mod_content.replace(
                    "// AUTO-GENERATED-SEEDERS-START", 
                    &format!("// AUTO-GENERATED-SEEDERS-START\npub mod {};", file_name)
                );
                // Tambahkan 'name::run(db).await?;'
                new_mod = new_mod.replace(
                    "// AUTO-GENERATED-RUN-START",
                    &format!("// AUTO-GENERATED-RUN-START\n    {}::run(db).await?;", file_name)
                );
                fs::write(mod_rs_path, new_mod).unwrap();
                println!("Seeder {} registered successfully.", file_name);
            }
        }
        Commands::DbSeed => {
            println!("DbSeed command should be intercepted by artisan.rs");
        }
        Commands::BreezeInstall => {
            println!("Installing Harust Breeze (Auth Scaffolding)...");
            
            // 1. Buat direktori
            let _ = fs::create_dir_all("resources/js/Pages/Auth");
            
            // 2. Buat Login.jsx
            let login_content = r#"import React from 'react';
import { useForm } from '@inertiajs/react';

export default function Login() {
    const { data, setData, post, processing, errors } = useForm({
        email: '',
        password: '',
    });

    const submit = (e) => {
        e.preventDefault();
        post('/api/login');
    };

    return (
        <div className="min-h-screen flex items-center justify-center bg-gray-100">
            <div className="max-w-md w-full bg-white p-8 rounded-xl shadow-md">
                <h2 className="text-2xl font-bold text-center mb-6">Login to Harust</h2>
                <form onSubmit={submit}>
                    <div className="mb-4">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Email</label>
                        <input type="email" value={data.email} onChange={e => setData('email', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                        {errors.email && <div className="text-red-500 text-sm mt-1">{errors.email}</div>}
                    </div>
                    <div className="mb-6">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Password</label>
                        <input type="password" value={data.password} onChange={e => setData('password', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                        {errors.password && <div className="text-red-500 text-sm mt-1">{errors.password}</div>}
                    </div>
                    <button type="submit" disabled={processing} 
                        className="w-full bg-slate-900 text-white font-bold py-2 px-4 rounded-lg hover:bg-slate-800 transition">
                        Login
                    </button>
                </form>
            </div>
        </div>
    );
}
"#;
            if let Ok(mut file) = fs::File::create("resources/js/Pages/Auth/Login.jsx") {
                file.write_all(login_content.as_bytes()).unwrap();
                println!("Created resources/js/Pages/Auth/Login.jsx");
            }
            
            // 3. Buat Register.jsx
            let register_content = r#"import React from 'react';
import { useForm } from '@inertiajs/react';

export default function Register() {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    const submit = (e) => {
        e.preventDefault();
        post('/api/register');
    };

    return (
        <div className="min-h-screen flex items-center justify-center bg-gray-100">
            <div className="max-w-md w-full bg-white p-8 rounded-xl shadow-md">
                <h2 className="text-2xl font-bold text-center mb-6">Create Account</h2>
                <form onSubmit={submit}>
                    <div className="mb-4">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Name</label>
                        <input type="text" value={data.name} onChange={e => setData('name', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                        {errors.name && <div className="text-red-500 text-sm mt-1">{errors.name}</div>}
                    </div>
                    <div className="mb-4">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Email</label>
                        <input type="email" value={data.email} onChange={e => setData('email', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                        {errors.email && <div className="text-red-500 text-sm mt-1">{errors.email}</div>}
                    </div>
                    <div className="mb-4">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Password</label>
                        <input type="password" value={data.password} onChange={e => setData('password', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                        {errors.password && <div className="text-red-500 text-sm mt-1">{errors.password}</div>}
                    </div>
                    <div className="mb-6">
                        <label className="block text-gray-700 text-sm font-bold mb-2">Confirm Password</label>
                        <input type="password" value={data.password_confirmation} onChange={e => setData('password_confirmation', e.target.value)} 
                            className="w-full px-3 py-2 border rounded-lg focus:outline-none focus:ring focus:border-blue-300" />
                    </div>
                    <button type="submit" disabled={processing} 
                        className="w-full bg-slate-900 text-white font-bold py-2 px-4 rounded-lg hover:bg-slate-800 transition">
                        Register
                    </button>
                </form>
            </div>
        </div>
    );
}
"#;
            if let Ok(mut file) = fs::File::create("resources/js/Pages/Auth/Register.jsx") {
                file.write_all(register_content.as_bytes()).unwrap();
                println!("Created resources/js/Pages/Auth/Register.jsx");
            }
            
            println!("Breeze scaffolding installed successfully!");
            println!("Please run `npm run dev` to compile assets.");
        }
        Commands::Tinker => {
            // Placeholder: akan di-intercept oleh artisan.rs jika butuh AppState
            // Tapi karena AppState diinisialisasi di artisan.rs, kita tangkap di sana.
            println!("Tinker command should be intercepted by artisan.rs");
        }
    }
}
