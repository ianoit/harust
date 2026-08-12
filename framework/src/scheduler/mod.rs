use std::future::Future;
use std::pin::Pin;
use tokio_cron_scheduler::{Job, JobScheduler};
use crate::exceptions::AppError;

pub struct SchedulerManager {
    scheduler: JobScheduler,
}

impl SchedulerManager {
    /// Membuat instansi SchedulerManager baru
    pub async fn new() -> Result<Self, AppError> {
        let scheduler = JobScheduler::new().await.map_err(|e| {
            AppError::InternalError(format!("Gagal menginisialisasi JobScheduler: {}", e))
        })?;
        
        Ok(Self { scheduler })
    }

    /// Mendaftarkan pekerjaan Cron (Cron Job) yang akan dieksekusi secara asinkron
    /// Contoh ekspresi cron: "1/10 * * * * *" (Setiap 10 detik)
    pub async fn add_job<F, Fut>(&mut self, cron_expr: &str, mut f: F) -> Result<(), AppError>
    where
        F: FnMut() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let job = Job::new_async(cron_expr, move |_uuid, mut _l| {
            let fut = f();
            Box::pin(async move {
                fut.await;
            }) as Pin<Box<dyn Future<Output = ()> + Send>>
        }).map_err(|e| {
            AppError::InternalError(format!("Gagal membuat cron job: {}", e))
        })?;

        self.scheduler.add(job).await.map_err(|e| {
            AppError::InternalError(format!("Gagal menambahkan cron job ke scheduler: {}", e))
        })?;
        
        Ok(())
    }

    /// Memulai penjadwal di background tanpa memblokir thread saat ini.
    pub async fn start(&self) -> Result<(), AppError> {
        self.scheduler.start().await.map_err(|e| {
            AppError::InternalError(format!("Gagal memulai scheduler: {}", e))
        })?;
        
        tracing::info!("🕒 Task Scheduler berhasil dijalankan di background.");
        Ok(())
    }
}
