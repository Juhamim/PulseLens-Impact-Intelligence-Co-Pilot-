use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use shared::{AnalysisRun, ChatTurn};
use thiserror::Error;
use tokio::sync::RwLock;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Analysis run '{0}' not found")]
    NotFound(String),
    #[error("Storage backend failure: {0}")]
    Backend(String),
}

#[async_trait]
pub trait StorageBackend: Send + Sync {
    fn mode_name(&self) -> &'static str;
    async fn save_raw_inputs(
        &self,
        run_id: &str,
        csv_data: &str,
        whatsapp_notes: &str,
    ) -> Result<Option<String>, StorageError>;
    async fn put_run(&self, run: &AnalysisRun) -> Result<(), StorageError>;
    async fn get_run(&self, run_id: &str) -> Result<AnalysisRun, StorageError>;
    async fn append_chat(&self, run_id: &str, turn: ChatTurn) -> Result<(), StorageError>;
}

#[derive(Default)]
pub struct LocalMemoryStorage {
    runs: RwLock<HashMap<String, AnalysisRun>>,
    raw_files: RwLock<HashMap<String, (String, String)>>,
}

impl LocalMemoryStorage {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

#[async_trait]
impl StorageBackend for LocalMemoryStorage {
    fn mode_name(&self) -> &'static str {
        "local"
    }

    async fn save_raw_inputs(
        &self,
        run_id: &str,
        csv_data: &str,
        whatsapp_notes: &str,
    ) -> Result<Option<String>, StorageError> {
        let mut raw = self.raw_files.write().await;
        raw.insert(
            run_id.to_string(),
            (csv_data.to_string(), whatsapp_notes.to_string()),
        );
        Ok(Some(format!("local://runs/{run_id}/metrics.csv")))
    }

    async fn put_run(&self, run: &AnalysisRun) -> Result<(), StorageError> {
        let mut runs = self.runs.write().await;
        runs.insert(run.run_id.clone(), run.clone());
        Ok(())
    }

    async fn get_run(&self, run_id: &str) -> Result<AnalysisRun, StorageError> {
        let runs = self.runs.read().await;
        runs.get(run_id)
            .cloned()
            .ok_or_else(|| StorageError::NotFound(run_id.to_string()))
    }

    async fn append_chat(&self, run_id: &str, turn: ChatTurn) -> Result<(), StorageError> {
        let mut runs = self.runs.write().await;
        let run = runs
            .get_mut(run_id)
            .ok_or_else(|| StorageError::NotFound(run_id.to_string()))?;
        run.chat_history.push(turn);
        Ok(())
    }
}
