const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);
const LABEL_COLOR: egui::Color32 = egui::Color32::from_rgb(160, 160, 170);
const VALUE_COLOR: egui::Color32 = egui::Color32::from_rgb(100, 180, 255);
const GREEN_COLOR: egui::Color32 = egui::Color32::from_rgb(80, 200, 120);
const YELLOW_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 200, 80);
const RED_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 100, 100);

pub struct StatusPanel {
    pub status_text: String,
    pub packet_count: u64,
    pub target_count: usize,
    pub frequency: f64,
    pub expected_frequency: f64,
    pub table_rows: usize,
    pub last_receive_time: String,
}

impl StatusPanel {
    pub fn new() -> Self {
        Self {
            status_text: "未连接".to_string(),
            packet_count: 0,
            target_count: 0,
            frequency: 0.0,
            expected_frequency: 20.0,
            table_rows: 0,
            last_receive_time: "无".to_string(),
        }
    }

    pub fn show(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("状态:").color(LABEL_COLOR).strong());
                    let status_color = if self.status_text.contains("监听") {
                        GREEN_COLOR
                    } else if self.status_text.contains("停止") {
                        egui::Color32::GRAY
                    } else {
                        YELLOW_COLOR
                    };
                    ui.colored_label(status_color, &self.status_text);
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("接收数据包:")
                            .color(LABEL_COLOR)
                            .strong(),
                    );
                    ui.colored_label(VALUE_COLOR, format!("{}", self.packet_count));
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("目标总数:").color(LABEL_COLOR).strong());
                    ui.colored_label(VALUE_COLOR, format!("{}", self.target_count));
                });
            });

            ui.add_space(40.0);

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("接收频率:").color(LABEL_COLOR).strong());
                    let freq_color = if self.frequency > 0.0 {
                        let ratio = self.frequency / self.expected_frequency;
                        if ratio < 0.8 {
                            YELLOW_COLOR
                        } else if ratio > 1.2 {
                            RED_COLOR
                        } else {
                            GREEN_COLOR
                        }
                    } else {
                        egui::Color32::GRAY
                    };
                    ui.colored_label(
                        freq_color,
                        format!(
                            "{:.2} Hz (期望: {:.0} Hz)",
                            self.frequency, self.expected_frequency
                        ),
                    );
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("表格行数:").color(LABEL_COLOR).strong());
                    ui.colored_label(VALUE_COLOR, format!("{}", self.table_rows));
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("最后接收:").color(LABEL_COLOR).strong());
                    ui.colored_label(TEXT_COLOR, &self.last_receive_time);
                });
            });
        });
    }
}

impl Default for StatusPanel {
    fn default() -> Self {
        Self::new()
    }
}
