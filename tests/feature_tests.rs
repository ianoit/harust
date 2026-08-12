use axum::{routing::get, Router};
use harust_framework::testing::TestClient;

#[tokio::test]
async fn test_basic_routing_and_assertions() {
    // 1. Persiapkan Mock Router (Di aplikasi asli, kita akan mengekstrak `Router::new()` dari main.rs)
    let app = Router::new()
        .route("/api/ping", get(|| async { "pong" }));

    // 2. Bungkus ke dalam TestClient yang kita buat
    let client = TestClient::new(app);

    // 3. Simulasikan HTTP Request (Sangat Cepat! Tanpa koneksi jaringan)
    let response = client.get("/api/ping").await;

    // 4. Lakukan Assertions ala Laravel!
    response.assert_status(200);
    response.assert_successful();
    response.assert_see("pong");
}
