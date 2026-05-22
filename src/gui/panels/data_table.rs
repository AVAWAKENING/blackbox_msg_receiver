use crate::data::TargetInfo;

const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);
const HEADER_TEXT: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);

pub struct DataTable {
    pub data: Vec<TargetInfo>,
}

impl DataTable {
    pub fn new() -> Self {
        Self { data: Vec::new() }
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

        egui_extras::TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .max_scroll_height(f32::INFINITY)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(
                egui_extras::Column::auto().clip(true).at_least(60.0),
                headers.len(),
            )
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
                let row_count = self.data.len();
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
