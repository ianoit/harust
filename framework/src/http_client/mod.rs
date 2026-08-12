use reqwest::{Client, RequestBuilder};
use std::time::Duration;

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(10)
            .build()
            .expect("Fatal: Failed to build integrated HTTP Client");

        Self { client }
    }

    /// Membuat HTTP GET Request
    pub fn get(&self, url: &str) -> RequestBuilder {
        self.client.get(url)
    }

    /// Membuat HTTP POST Request
    pub fn post(&self, url: &str) -> RequestBuilder {
        self.client.post(url)
    }

    /// Membuat HTTP PUT Request
    pub fn put(&self, url: &str) -> RequestBuilder {
        self.client.put(url)
    }

    /// Membuat HTTP DELETE Request
    pub fn delete(&self, url: &str) -> RequestBuilder {
        self.client.delete(url)
    }

    /// Akses langsung ke underlying reqwest Client jika dibutuhkan
    pub fn inner(&self) -> &Client {
        &self.client
    }
}
