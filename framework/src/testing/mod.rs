use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Klien pengujian (TestClient) untuk menyimulasikan pemanggilan HTTP
/// tanpa perlu membuka port jaringan. Sangat cepat karena langsung mengakses memori.
pub struct TestClient {
    app: Router,
}

impl TestClient {
    /// Membuat TestClient baru dari sebuah Router Axum
    pub fn new(app: Router) -> Self {
        Self { app }
    }

    /// Melakukan request GET
    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, Body::empty()).await
    }

    /// Melakukan request POST dengan payload JSON
    pub async fn post_json(&self, uri: &str, body: &serde_json::Value) -> TestResponse {
        let payload = serde_json::to_string(body).unwrap();
        self.request(Method::POST, uri, Body::from(payload)).await
    }

    /// Fungsi internal untuk mengirim request oneshot
    async fn request(&self, method: Method, uri: &str, body: Body) -> TestResponse {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("Content-Type", "application/json")
            .body(body)
            .unwrap();

        let response = self.app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(body_bytes.to_vec()).unwrap_or_default();

        TestResponse { status, text }
    }
}

/// Struktur balasan (Response) pengujian yang dilengkapi dengan fungsi assertions ala Laravel
pub struct TestResponse {
    pub status: StatusCode,
    pub text: String,
}

impl TestResponse {
    /// Menegaskan bahwa status code sesuai dengan harapan
    pub fn assert_status(&self, expected: u16) {
        assert_eq!(
            self.status.as_u16(),
            expected,
            "Expected status {}, got {}",
            expected,
            self.status
        );
    }
    
    /// Menegaskan bahwa request berhasil (Status 200-299)
    pub fn assert_successful(&self) {
        assert!(
            self.status.is_success(),
            "Expected successful status, got {}",
            self.status
        );
    }
    
    /// Menegaskan bahwa balasan berupa JSON yang identik
    pub fn assert_json(&self, expected: &serde_json::Value) {
        let actual: serde_json::Value = serde_json::from_str(&self.text)
            .expect("Response is not valid JSON");
        assert_eq!(&actual, expected, "JSON does not match");
    }
    
    /// Menegaskan bahwa teks tertentu ada di dalam response
    pub fn assert_see(&self, expected: &str) {
        assert!(
            self.text.contains(expected),
            "Response does not contain '{}'",
            expected
        );
    }
}
