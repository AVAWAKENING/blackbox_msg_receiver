use serde::{Deserialize, Serialize};

use super::protocol::SOURCE_DESC;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetInfo {
    pub packet_index: u64,
    pub target_index: usize,
    pub receive_time: String,
    pub timestamp_ms: u32,
    pub zd_valid: bool,
    pub zd_id: u16,
    pub zd_source: u8,
    pub data_valid: bool,
    pub mav_id: u16,
    pub source_id: u8,
    pub east: f64,
    pub up: f64,
    pub south: f64,
    pub horizontal_speed: f64,
    pub upward_speed: f64,
    pub southward_speed: f64,
    pub speed: f64,
    pub rcs: f64,
    pub reserved: i32,
}

impl TargetInfo {
    pub fn zd_display(&self) -> String {
        self.zd_id.to_string()
    }

    pub fn data_valid_display(&self) -> &'static str {
        if self.data_valid {
            "有效"
        } else {
            "无效"
        }
    }

    pub fn source_display(&self) -> &'static str {
        SOURCE_DESC.get(self.source_id as usize).unwrap_or(&"未知")
    }
}
