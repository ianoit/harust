use crate::state::AppState;
use rhai::{Engine, Scope, Dynamic};
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::sync::Arc;

pub async fn run(state: AppState) {
    println!("============================================================");
    println!("🚀 Harust Tinker (REPL) - Powered by Rhai");
    println!("============================================================");
    println!("Tip: Ketik 'exit' untuk keluar.");
    
    let mut engine = Engine::new();
    let mut scope = Scope::new();

    // 1. Ekspos Cache
    let cache_state = state.cache.clone();
    let cache_state_2 = state.cache.clone();
    
    // Karena Rhai bersifat tersinkronisasi, kita harus menggunakan tokio::task::block_in_place
    // atau tokio::runtime::Handle::current().block_on untuk async.
    // Tapi karena REPL memblokir thread, kita aman memanggil block_on.
    engine.register_fn("cache_get", move |key: String| -> Dynamic {
        let handle = tokio::runtime::Handle::current();
        let result = handle.block_on(async {
            cache_state.get(&key).await
        });
        match result {
            Ok(Some(val)) => Dynamic::from(val),
            Ok(None) => Dynamic::UNIT,
            Err(_) => Dynamic::UNIT,
        }
    });

    engine.register_fn("cache_put", move |key: String, value: String| -> Dynamic {
        let handle = tokio::runtime::Handle::current();
        let _ = handle.block_on(async {
            cache_state_2.put(&key, &value, None).await
        });
        Dynamic::from(true)
    });

    // 2. Ekspos Config
    let config_state = state.config.clone();
    engine.register_fn("config_get", move |key: String| -> Dynamic {
        // Kita simulasikan mengambil env karena config AppConfig bukan HashMap.
        let val = std::env::var(&key).unwrap_or_default();
        Dynamic::from(val)
    });

    let mut rl = DefaultEditor::new().expect("Failed to init rustyline");

    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed == "exit" || trimmed == "quit" {
                    break;
                }
                rl.add_history_entry(line.as_str()).unwrap();
                
                // Evaluasi script Rhai
                match engine.eval_with_scope::<Dynamic>(&mut scope, &line) {
                    Ok(result) => {
                        // Jangan print jika hasilnya unit (void)
                        if !result.is_unit() {
                            println!("{:?}", result);
                        }
                    }
                    Err(err) => {
                        println!("Error: {}", err);
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("CTRL-C");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("CTRL-D");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }
}
