use serde::{Deserialize, Serialize};

/// Task dispatched from the parent process to the headless worker process.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum WorkerTask {
    SaveDeepScan {
        world_dir: String,
        active_mod_names: Vec<String>,
        program_path: Option<String>,
    },
    SaveRepair {
        world_dir: String,
        program_path: String,
    },
}

/// NDJSON message streamed from the worker process back to the parent process over stdout.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerMessage {
    Progress {
        stage: String,
        percent: u8,
    },
    Success {
        payload_json: String,
    },
    Error {
        message: String,
    },
}

impl WorkerMessage {
    /// Format message as a single-line JSON string followed by a newline for NDJSON streaming.
    pub fn to_ndjson(&self) -> Result<String, serde_json::Error> {
        let mut line = serde_json::to_string(self)?;
        line.push('\n');
        Ok(line)
    }

    /// Parse a single NDJSON line.
    pub fn from_line(line: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(line.trim())
    }
}

