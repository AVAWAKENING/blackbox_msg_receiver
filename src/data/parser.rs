use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

use super::protocol::{FLAG, HEADER_SIZE, TARGET_SIZE};
use super::target::TargetInfo;

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("数据包过短")]
    TooShort,
    #[error("无效识别码: 期望 0x{expected:04X}, 实际 0x{actual:04X}")]
    InvalidFlag { expected: u16, actual: u16 },
    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),
}

pub struct DataParser;

impl DataParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_packet(
        &self,
        data: &[u8],
        receive_time: &str,
        packet_index: u64,
    ) -> Result<Vec<TargetInfo>, ParseError> {
        if data.len() < HEADER_SIZE {
            return Err(ParseError::TooShort);
        }

        let mut cursor = Cursor::new(data);

        let flag = cursor.read_u16::<LittleEndian>()?;
        if flag != FLAG {
            return Err(ParseError::InvalidFlag {
                expected: FLAG,
                actual: flag,
            });
        }

        let timestamp_ms = cursor.read_u32::<LittleEndian>()?;
        let target_count = cursor.read_i16::<LittleEndian>()? as usize;
        let device_id = cursor.read_u16::<LittleEndian>()?;

        let zd_valid = (device_id & 0x8000) == 0;
        let zd_id = device_id & 0x0FFF;
        let zd_source = ((device_id >> 12) & 0x07) as u8;

        let mut targets = Vec::with_capacity(target_count);

        for i in 0..target_count {
            if cursor.position() as usize + TARGET_SIZE > data.len() {
                break;
            }

            match Self::parse_target(
                &mut cursor,
                i,
                timestamp_ms,
                receive_time,
                packet_index,
                zd_valid,
                zd_id,
                zd_source,
            ) {
                Ok(t) => targets.push(t),
                Err(_) => break,
            }
        }

        Ok(targets)
    }

    fn parse_target(
        cursor: &mut Cursor<&[u8]>,
        target_index: usize,
        timestamp_ms: u32,
        receive_time: &str,
        packet_index: u64,
        zd_valid: bool,
        zd_id: u16,
        zd_source: u8,
    ) -> Result<TargetInfo, ParseError> {
        let src = cursor.read_i16::<LittleEndian>()?;
        let east_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let up_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let south_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let horizontal_speed_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let upward_speed_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let southward_speed_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let speed_raw = cursor.read_i32::<LittleEndian>()? as f64;
        let rcs = cursor.read_i32::<LittleEndian>()? as f64;
        let reserved = cursor.read_i32::<LittleEndian>()?;

        let src_u16 = src as u16;
        let data_valid = (src_u16 & 0x8000) == 0;
        let mav_id = src_u16 & 0x0FFF;
        let source_id = ((src_u16 >> 12) & 0x07) as u8;

        let east = east_raw / 8.0;
        let up = up_raw / 8.0;
        let south = south_raw / 8.0;
        let horizontal_speed = horizontal_speed_raw / 1024.0;
        let upward_speed = upward_speed_raw / 1024.0;
        let southward_speed = southward_speed_raw / 1024.0;
        let speed = speed_raw / 1024.0;

        Ok(TargetInfo {
            packet_index,
            target_index: target_index + 1,
            receive_time: receive_time.to_string(),
            timestamp_ms,
            zd_valid,
            zd_id,
            zd_source,
            data_valid,
            mav_id,
            source_id,
            east,
            up,
            south,
            horizontal_speed,
            upward_speed,
            southward_speed,
            speed,
            rcs,
            reserved,
        })
    }
}

impl Default for DataParser {
    fn default() -> Self {
        Self::new()
    }
}
