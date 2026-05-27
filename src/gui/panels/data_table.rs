use crate::data::TargetInfo;

const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);
const HEADER_TEXT: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);

pub struct DataTable {
    pub data: Vec<TargetInfo>,
    pub auto_scroll: bool,
}

impl DataTable {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            auto_scroll: true,
        }
    }

    pub fn add_targets(&mut self, targets: Vec<TargetInfo>) {
        self.data.extend(targets);
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let headers = [
            "数据包序号",
            "目标序号",
            "接收时间",
            "采样时刻(ms)",
            "ZD编号",
            "数据有效",
            "MAV_ID",
            "标识",
            "东坐标(m)",
            "天坐标(m)",
            "南坐标(m)",
            "水平速度(m/s)",
            "向上速度(m/s)",
            "向南速度(m/s)",
            "速度(m/s)",
            "RCS(m²)",
            "保留字段",
        ];

        ui.horizontal(|ui| {
            let (btn_text, btn_color) = if self.auto_scroll {
                ("⏸ 停止滚屏", egui::Color32::from_rgb(255, 152, 0))
            } else {
                ("▶ 自动滚屏", egui::Color32::from_rgb(46, 125, 50))
            };

            if ui
                .add(egui::Button::new(btn_text).fill(btn_color))
                .clicked()
            {
                self.auto_scroll = !self.auto_scroll;
            }

            ui.add_space(8.0);

            ui.label(egui::RichText::new(format!("共 {} 条记录", self.data.len())).color(
                egui::Color32::from_rgb(160, 160, 170),
            ));
        });

        ui.add_space(4.0);

        let row_count = self.data.len();
        let scroll_target = if self.auto_scroll && row_count > 0 {
            Some(row_count.saturating_sub(1))
        } else {
            None
        };

        let mut table = egui_extras::TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .max_scroll_height(f32::INFINITY)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(
                egui_extras::Column::auto().clip(true).at_least(60.0),
                headers.len(),
            );

        if let Some(target) = scroll_target {
            table = table.scroll_to_row(target, Some(egui::Align::BOTTOM));
        }

        table
            .header(28.0, |mut header| {
                for h in &headers {
                    header.col(|ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(*h).color(HEADER_TEXT).strong());
                        });
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, row_count, |mut row| {
                    let row_idx = row.index();
                    if let Some(t) = self.data.get(row_idx) {
                        let cells: [String; 17] = [
                            t.packet_index.to_string(),
                            t.target_index.to_string(),
                            t.receive_time.clone(),
                            t.timestamp_ms.to_string(),
                            t.zd_display(),
                            t.data_valid_display().to_string(),
                            t.mav_id.to_string(),
                            t.source_display().to_string(),
                            format!("{:.3}", t.east),
                            format!("{:.3}", t.up),
                            format!("{:.3}", t.south),
                            format!("{:.3}", t.horizontal_speed),
                            format!("{:.3}", t.upward_speed),
                            format!("{:.3}", t.southward_speed),
                            format!("{:.3}", t.speed),
                            format!("{:.6}", t.rcs),
                            t.reserved.to_string(),
                        ];
                        for cell in &cells {
                            row.col(|ui| {
                                ui.horizontal(|ui| {
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new(cell).color(TEXT_COLOR));
                                });
                            });
                        }
                    }
                });
            });
    }
}

impl Default for DataTable {
    fn default() -> Self {
        Self::new()
    }
}
