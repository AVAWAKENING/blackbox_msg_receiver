use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Arc;

use chrono::Local;
use parking_lot::Mutex;
use tokio::sync::mpsc;

use crate::data::{DataParser, TargetInfo};
use crate::network::{start_udp_listener, NetworkConfig, RawPacket, UdpListenerHandle};

use super::panels::{ControlAction, ControlPanel, DataTable, StatusPanel};
use super::windows::RawDataWindow;

const DARK_BG: egui::Color32 = egui::Color32::from_rgb(30, 30, 35);
const CARD_BG: egui::Color32 = egui::Color32::from_rgb(45, 45, 50);
const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);

pub struct RadarApp {
    control_panel: ControlPanel,
    status_panel: StatusPanel,
    data_table: DataTable,
    raw_data_window: RawDataWindow,

    parser: DataParser,
    packet_count: Arc<Mutex<u64>>,
    target_count: Arc<Mutex<u64>>,

    network_rx: Option<mpsc::Receiver<RawPacket>>,
    network_handle: Option<UdpListenerHandle>,

    data_file: Option<BufWriter<File>>,
    data_file_path: Option<PathBuf>,
    status_message: String,
    last_freq_update: std::time::Instant,
}

impl RadarApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            control_panel: ControlPanel::new(),
            status_panel: StatusPanel::new(),
            data_table: DataTable::new(),
            raw_data_window: RawDataWindow::new(),
            parser: DataParser::new(),
            packet_count: Arc::new(Mutex::new(0)),
            target_count: Arc::new(Mutex::new(0)),
            network_rx: None,
            network_handle: None,
            data_file: None,
            data_file_path: None,
            status_message: "就绪".to_string(),
            last_freq_update: std::time::Instant::now(),
        }
    }

    fn create_data_file(&mut self) -> std::io::Result<()> {
        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let filename = format!("radar_data_{}.csv", timestamp);
        let path = std::env::current_dir()?.join(&filename);

        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)?;

        let mut writer = BufWriter::new(file);
        writeln!(
            writer,
            "数据包序号,目标序号,接收时间,采样时刻(ms),ZD编号,数据有效,MAV_ID,标识,东坐标(m),天坐标(m),南坐标(m),水平速度(m/s),向上速度(m/s),向南速度(m/s),速度(m/s),RCS(m²),保留字段"
        )?;
        writer.flush()?;

        self.data_file = Some(writer);
        self.data_file_path = Some(path.clone());
        self.status_message = format!("数据文件: {}", filename);
        log::info!("创建数据文件: {}", path.display());

        Ok(())
    }

    fn write_targets_to_file(&mut self, targets: &[TargetInfo]) {
        if let Some(ref mut writer) = self.data_file {
            for t in targets {
                let line = format!(
                    "{},{},{},{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.6},{}\n",
                    t.packet_index,
                    t.target_index,
                    t.receive_time,
                    t.timestamp_ms,
                    t.zd_display(),
                    t.data_valid_display(),
                    t.mav_id,
                    t.source_display(),
                    t.east,
                    t.up,
                    t.south,
                    t.horizontal_speed,
                    t.upward_speed,
                    t.southward_speed,
                    t.speed,
                    t.rcs,
                    t.reserved
                );
                if let Err(e) = writer.write_all(line.as_bytes()) {
                    log::error!("写入文件失败: {}", e);
                }
            }
            if let Err(e) = writer.flush() {
                log::error!("刷新文件失败: {}", e);
            }
        }
    }

    fn close_data_file(&mut self) {
        if let Some(ref mut writer) = self.data_file {
            if let Err(e) = writer.flush() {
                log::error!("关闭文件时刷新失败: {}", e);
            }
        }
        if let Some(ref path) = self.data_file_path {
            log::info!("数据文件已保存: {}", path.display());
        }
        self.data_file = None;
        self.data_file_path = None;
    }

    fn process_incoming_data(&mut self) {
        let Some(rx) = &mut self.network_rx else {
            return;
        };

        let mut batch = Vec::with_capacity(100);
        let mut count = 0;

        while let Ok(packet) = rx.try_recv() {
            let receive_time = Local::now().format("%H:%M:%S%.3f").to_string();
            let source_ip = packet.source.ip().to_string();

            self.raw_data_window
                .add_data(packet.data.clone(), source_ip);

            let pkt_idx = {
                let mut pc = self.packet_count.lock();
                *pc += 1;
                *pc
            };

            if let Ok(targets) = self
                .parser
                .parse_packet(&packet.data, &receive_time, pkt_idx)
            {
                batch.extend(targets);
            }

            count += 1;
            if count >= 200 {
                break;
            }
        }

        if !batch.is_empty() {
            self.write_targets_to_file(&batch);
            self.data_table.add_targets(batch);
            *self.target_count.lock() += count as u64;
        }
    }

    fn start_listening(&mut self, config: NetworkConfig) {
        if let Err(e) = self.create_data_file() {
            self.status_message = format!("创建数据文件失败: {}", e);
            self.control_panel.is_listening = false;
            return;
        }

        match start_udp_listener(config) {
            Ok((rx, handle)) => {
                self.network_rx = Some(rx);
                self.network_handle = Some(handle);
                self.status_panel.status_text = format!(
                    "监听 {}:{}{}",
                    self.control_panel.host_input,
                    self.control_panel.port_input,
                    if self.control_panel.broadcast_mode {
                        " (广播)"
                    } else {
                        ""
                    }
                );
            }
            Err(e) => {
                self.status_message = format!("启动监听失败: {}", e);
                self.control_panel.is_listening = false;
                self.close_data_file();
            }
        }
    }

    fn stop_listening(&mut self) {
        if let Some(mut handle) = self.network_handle.take() {
            handle
                .running
                .store(false, std::sync::atomic::Ordering::Release);
            if let Some(th) = handle.thread_handle.take() {
                let _ = th.join();
            }
        }
        self.network_rx = None;
        self.close_data_file();
        self.status_panel.status_text = "已停止".to_string();
    }

    fn update_status(&mut self) {
        if let Some(handle) = &self.network_handle {
            self.status_panel.packet_count = handle.stats.packet_count();

            let now = std::time::Instant::now();
            if now.duration_since(self.last_freq_update).as_millis() >= 500 {
                self.status_panel.frequency = handle.stats.update_frequency();
                self.last_freq_update = now;
            }
        }

        let tc = self.target_count.lock();
        self.status_panel.target_count = *tc as usize;
        self.status_panel.table_rows = self.data_table.data.len();

        if let Some(last) = self.data_table.data.last() {
            self.status_panel.last_receive_time = last.receive_time.clone();
        }
    }
}

impl eframe::App for RadarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_incoming_data();
        self.update_status();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

            egui::Frame::none().fill(DARK_BG).show(ui, |ui| {
                ui.add_space(8.0);

                egui::Frame::none()
                    .fill(CARD_BG)
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.heading(egui::RichText::new("连接设置").color(TEXT_COLOR));
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        let action = self.control_panel.show(ui);
                        match action {
                            ControlAction::Start(config) => self.start_listening(config),
                            ControlAction::Stop => self.stop_listening(),
                            ControlAction::ClearData => {
                                self.data_table.clear();
                                *self.target_count.lock() = 0;
                                *self.packet_count.lock() = 0;
                                self.status_message = "数据已清空".to_string();
                            }
                            ControlAction::ShowRawDataWindow => {
                                self.raw_data_window.visible = true;
                            }
                            ControlAction::None => {}
                        }
                    });

                ui.add_space(4.0);

                egui::Frame::none()
                    .fill(CARD_BG)
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.heading(egui::RichText::new("状态信息").color(TEXT_COLOR));
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        self.status_panel.show(ui);
                    });

                ui.add_space(4.0);

                egui::Frame::none()
                    .fill(CARD_BG)
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("📋").size(16.0));
                            ui.label(egui::RichText::new(&self.status_message).color(TEXT_COLOR));
                        });
                    });

                ui.add_space(4.0);

                egui::Frame::none()
                    .fill(CARD_BG)
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(300.0);
                        ui.heading(egui::RichText::new("数据表").color(TEXT_COLOR));
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        self.data_table.show(ui);
                    });
            });
        });

        self.raw_data_window.show(ctx);

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}
