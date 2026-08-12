use std::collections::VecDeque;
use std::sync::RwLock;
use serde::Serialize;
use chrono::{DateTime, Utc};
use axum::{
    response::{Html, IntoResponse},
    extract::State,
};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct TelescopeEntry {
    pub method: String,
    pub uri: String,
    pub status: u16,
    pub duration_ms: f64,
    pub ip: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct TelescopeManager {
    pub entries: RwLock<VecDeque<TelescopeEntry>>,
    pub max_entries: usize,
}

impl TelescopeManager {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: RwLock::new(VecDeque::with_capacity(max_entries)),
            max_entries,
        }
    }

    pub fn record(&self, entry: TelescopeEntry) {
        if let Ok(mut lock) = self.entries.write() {
            if lock.len() >= self.max_entries {
                lock.pop_back(); // Remove oldest
            }
            lock.push_front(entry); // Add newest at front
        }
    }

    pub fn get_entries(&self) -> Vec<TelescopeEntry> {
        if let Ok(lock) = self.entries.read() {
            lock.iter().cloned().collect()
        } else {
            vec![]
        }
    }
}

pub async fn dashboard(State(state): State<AppState>) -> impl IntoResponse {
    let entries = state.telescope.get_entries();
    
    // We will render a raw HTML string styled with CDN Tailwind CSS.
    let mut html = String::new();
    html.push_str(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Harust Telescope</title>
    <script src="https://cdn.tailwindcss.com"></script>
    <style>
        body { background-color: #0f172a; color: #f8fafc; }
        .hud-border { border: 1px solid rgba(56, 189, 248, 0.3); box-shadow: 0 0 15px rgba(56, 189, 248, 0.1); }
        .hud-header { background: linear-gradient(90deg, rgba(15,23,42,1) 0%, rgba(30,58,138,1) 100%); }
        .text-cyan { color: #22d3ee; }
        .status-2xx { color: #4ade80; }
        .status-3xx { color: #facc15; }
        .status-4xx { color: #fb923c; }
        .status-5xx { color: #f87171; }
    </style>
</head>
<body class="font-mono h-screen flex flex-col p-6">
    <div class="hud-border rounded-xl flex-1 flex flex-col overflow-hidden bg-slate-900/50 backdrop-blur-md relative">
        <!-- Header -->
        <header class="hud-header p-6 border-b border-sky-900/50 flex justify-between items-center z-10 relative">
            <div>
                <h1 class="text-3xl font-bold text-cyan flex items-center gap-3">
                    <svg class="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"></path><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"></path></svg>
                    Harust Telescope
                </h1>
                <p class="text-sky-300/60 text-sm mt-1">Real-time Request Profiler & Debugger</p>
            </div>
            <div class="flex items-center gap-4 text-sm">
                <div class="px-4 py-2 rounded bg-slate-800/80 border border-slate-700">
                    <span class="text-slate-400">Environment: </span><span class="text-green-400 font-bold">Local</span>
                </div>
                <div class="px-4 py-2 rounded bg-slate-800/80 border border-slate-700">
                    <span class="text-slate-400">Total Recorded: </span><span class="text-cyan font-bold">"#);
    
    html.push_str(&entries.len().to_string());
    
    html.push_str(r#"</span>
                </div>
            </div>
        </header>

        <!-- Content -->
        <div class="flex-1 overflow-auto p-6 z-10 relative">
            <table class="w-full text-left border-collapse">
                <thead>
                    <tr class="text-sky-300 border-b border-sky-900/50">
                        <th class="py-3 px-4 font-semibold w-24">Method</th>
                        <th class="py-3 px-4 font-semibold">URI</th>
                        <th class="py-3 px-4 font-semibold w-24 text-right">Status</th>
                        <th class="py-3 px-4 font-semibold w-32 text-right">Duration</th>
                        <th class="py-3 px-4 font-semibold w-48 text-right">Time</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-sky-900/20">"#);
                
    if entries.is_empty() {
        html.push_str(r#"
                    <tr>
                        <td colspan="5" class="py-8 text-center text-slate-500">No requests recorded yet. Try reloading the page!</td>
                    </tr>"#);
    } else {
        for entry in entries {
            let status_color = match entry.status {
                200..=299 => "status-2xx",
                300..=399 => "status-3xx",
                400..=499 => "status-4xx",
                _ => "status-5xx",
            };
            
            let method_color = match entry.method.as_str() {
                "GET" => "text-sky-400",
                "POST" => "text-emerald-400",
                "PUT" => "text-amber-400",
                "DELETE" => "text-rose-400",
                _ => "text-slate-400",
            };

            let time_str = entry.created_at.format("%H:%M:%S").to_string();

            html.push_str(&format!(r#"
                    <tr class="hover:bg-slate-800/50 transition-colors cursor-pointer group">
                        <td class="py-3 px-4 font-bold {method_color}">{method}</td>
                        <td class="py-3 px-4 text-slate-300 group-hover:text-white transition-colors">{uri}</td>
                        <td class="py-3 px-4 text-right font-bold {status_color}">{status}</td>
                        <td class="py-3 px-4 text-right text-slate-400">{duration:.2} ms</td>
                        <td class="py-3 px-4 text-right text-slate-500 text-sm">{time}</td>
                    </tr>"#,
                method_color = method_color,
                method = entry.method,
                uri = entry.uri,
                status_color = status_color,
                status = entry.status,
                duration = entry.duration_ms,
                time = time_str
            ));
        }
    }

    html.push_str(r#"
                </tbody>
            </table>
        </div>
        
        <!-- Decoration -->
        <div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,_var(--tw-gradient-stops))] from-sky-900/20 via-transparent to-transparent pointer-events-none"></div>
    </div>
</body>
</html>"#);

    Html(html)
}
