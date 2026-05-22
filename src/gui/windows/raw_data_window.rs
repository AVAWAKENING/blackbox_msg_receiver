use std::collections::VecDeque;

use chrono::Local;

const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);
const LABEL_COLOR: egui::Color32 = egui::Color32::from_rgb(160, 160, 170);
const CARD_BG: egui::Color32 = egui::Color32::from_rgb(45, 45, 50);

pub struct RawDataItem {
    pub data: Vec<u8>,
    pub timestamp: String,
    pub source_ip: String,
    pub length: usize,
}

pub struct RawDataWindow {
    pub visible: bool,
    pub buffer: VecDeque<RawDataItem>,
    pub hex_format: bool,
    pub show_timestamp: bool,
    pub show_source_ip: bool,
    pub is_paused: bool,
    pub data_count: u64,
    pub byte_count: u64,
    pub max_buffer_size: usize,
}

impl RawDataWindow {
    pub fn new() -> Self {
        Self {
            visible: false,
            buffer: VecDeque::with_capacity(10000),
            hex_format: true,
            show_timestamp: true,
            show_source_ip: true,
            is_paused: false,
            data_count: 0,
            byte_count: 0,
            max_buffer_size: 10000,
        }
    }

    pub fn add_data(&mut self, data: Vec<u8>, source_ip: String) {
        if self.is_paused {
            return;
        }

        let timestamp = Local::now().format("%H:%M:%S%.3f").to_string();
        let length = data.len();

        if self.buffer.len() >= self.max_buffer_size {
            self.buffer.pop_front();
        }

        self.buffer.push_back(RawDataItem {
            data,
            timestamp,
            source_ip,
            length,
        });

        self.data_count += 1;
        self.byte_count += length as u64;
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.visible {
            return;
        }

        let mut visible = self.visible;

        egui::Window::new(egui::RichText::new("原始数据查看器").color(TEXT_COLOR))
            .open(&mut visible)
            .default_size([1000.0, 700.0])
            .frame(egui::Frame::window(&ctx.style()).fill(CARD_BG))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("数据显示格式:").color(LABEL_COLOR));
                    let format_options = ["16进制格式", "ASCII格式"];
                    let current = if self.hex_format { 0 } else { 1 };
                    egui::ComboBox::from_id_salt("raw_format")
                        .selected_text(format_options[current])
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.hex_format, true, "16进制格式");
                            ui.selectable_value(&mut self.hex_format, false, "ASCII格式");
                        });

                    ui.checkbox(&mut self.show_timestamp, "显示时间戳");
                    ui.checkbox(&mut self.show_source_ip, "显示源IP");

                    let (btn_text, btn_color) = if self.is_paused {
                        ("▶ 继续", egui::Color32::from_rgb(46, 125, 50))
                    } else {
                        ("⏸ 暂停", egui::Color32::from_rgb(255, 152, 0))
                    };

                    if ui
                        .add(egui::Button::new(btn_text).fill(btn_color))
                        .clicked()
                    {
                        self.is_paused = !self.is_paused;
                    }

                    if ui.button("🗑 清空数据").clicked() {
                        self.buffer.clear();
                        self.data_count = 0;
                        self.byte_count = 0;
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("数据包数量:").color(LABEL_COLOR));
                    ui.colored_label(
                        egui::Color32::from_rgb(100, 180, 255),
                        format!("{}", self.data_count),
                    );
                    ui.add_space(16.0);
                    ui.label(egui::RichText::new("总字节数:").color(LABEL_COLOR));
                    ui.colored_label(
                        egui::Color32::from_rgb(100, 180, 255),
                        format!("{}", self.byte_count),
                    );
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .max_height(500.0)
                    .show(ui, |ui| {
                        let display_count = 50.min(self.buffer.len());
                        let start = self.buffer.len().saturating_sub(display_count);

                        for item in self.buffer.range(start..) {
                            let mut parts = Vec::new();

                            if self.show_timestamp {
                                parts.push(format!("[{}]", item.timestamp));
                            }

                            if self.show_source_ip {
                                parts.push(format!("IP:{}", item.source_ip));
                            }

                            parts.push(format!("Len:{}", item.length));

                            if self.hex_format {
                                let hex: Vec<String> =
                                    item.data.iter().map(|b| format!("{:02X}", b)).collect();
                                parts.push(format!("Data: {}", hex.join(" ")));
                            } else {
                                let ascii: String = item
                                    .data
                                    .iter()
                                    .map(|&b| {
                                        if (32..127).contains(&b) {
                                            b as char
                                        } else {
                                            '.'
                                        }
                                    })
                                    .collect();
                                parts.push(format!("ASCII: {}", ascii));
                            }

                            ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(parts.join(" "))
                                        .color(TEXT_COLOR)
                                        .family(egui::FontFamily::Monospace),
                                );
                            });
                        }
                    });
            });

        self.visible = visible;
    }
}

impl Default for RawDataWindow {
    fn default() -> Self {
        Self::new()
    }
}
