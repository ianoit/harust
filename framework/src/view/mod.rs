use axum::response::{Html, IntoResponse, Response};
use reqwest::StatusCode;
use tera::{Tera, Context};

pub struct ViewManager {
    pub tera: Tera,
}

impl ViewManager {
    pub fn new(dir: &str) -> Self {
        let tera = Tera::new(dir).unwrap_or_else(|e| {
            tracing::error!("Parsing error(s): {}", e);
            std::process::exit(1);
        });
        Self { tera }
    }

    /// Mendaftarkan fungsi kustom ke dalam Tera (misal untuk fungsi terjemahan `t`)
    pub fn register_function<F: tera::Function + 'static>(&mut self, name: &str, function: F) {
        self.tera.register_function(name, function);
    }

    /// Merender template Tera menjadi Axum Html Response
    pub fn render(&self, template_name: &str, context: &Context) -> Response {
        match self.tera.render(template_name, context) {
            Ok(html) => Html(html).into_response(),
            Err(e) => {
                tracing::error!("Gagal render template {}: {}", template_name, e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Error rendering template: {}", e)
                ).into_response()
            }
        }
    }
}
