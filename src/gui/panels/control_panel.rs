use crate::network::NetworkConfig;

const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 220, 225);
const GREEN_BTN: egui::Color32 = egui::Color32::from_rgb(46, 125, 50);
const RED_BTN: egui::Color32 = egui::Color32::from_rgb(198, 40, 40);

pub struct ControlPanel {
    pub config: NetworkConfig,
    pub is_listening: bool,
    pub host_input: String,
    pub port_input: u16,
    pub broadcast_mode: bool,
}

impl ControlPanel {
    pub fn new() -> Self {
        Self {
            config: NetworkConfig::default(),
            is_listening: false,
            host_input: "0.0.0.0".to_string(),
            port_input: 8987,
            broadcast_mode: false,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> ControlAction {
        let mut action = ControlAction::None;

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("本地IP:").color(TEXT_COLOR));
            egui::ComboBox::from_id_salt("host_combo")
                .selected_text(&self.host_input)
                .width(140.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.host_input,
                        "0.0.0.0".to_string(),
                        "0.0.0.0 (全部)",
                    );
                    ui.selectable_value(
                        &mut self.host_input,
                        "127.0.0.1".to_string(),
                        "127.0.0.1 (本地)",
                    );
                });

            ui.add_space(16.0);

            ui.label(egui::RichText::new("端口:").color(TEXT_COLOR));
            ui.add_sized(
                [80.0, 20.0],
                egui::DragValue::new(&mut self.port_input).range(1..=65535),
            );

            ui.add_space(16.0);

            ui.checkbox(&mut self.broadcast_mode, "广播模式");
        });

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            let (btn_text, btn_color) = if self.is_listening {
                ("⏹ 停止监听", RED_BTN)
            } else {
                ("▶ 开始监听", GREEN_BTN)
            };

            let btn = ui.add_sized([120.0, 32.0], egui::Button::new(btn_text).fill(btn_color));
            if btn.clicked() {
                if self.is_listening {
                    self.is_listening = false;
                    action = ControlAction::Stop;
                } else {
                    self.config = NetworkConfig {
                        host: self.host_input.clone(),
                        port: self.port_input,
                        broadcast_mode: self.broadcast_mode,
                        buffer_size: 65536,
                    };
                    self.is_listening = true;
                    action = ControlAction::Start(self.config.clone());
                }
            }

            ui.add_space(8.0);

            if ui
                .add_sized([100.0, 32.0], egui::Button::new("🗑 清空数据"))
                .clicked()
            {
                action = ControlAction::ClearData;
            }

            ui.add_space(8.0);

            if ui
                .add_sized([140.0, 32.0], egui::Button::new("📄 原始数据查看器"))
                .clicked()
            {
                action = ControlAction::ShowRawDataWindow;
            }
        });

        action
    }
}

#[derive(Debug)]
pub enum ControlAction {
    None,
    Start(NetworkConfig),
    Stop,
    ClearData,
    ShowRawDataWindow,
}

impl Default for ControlPanel {
    fn default() -> Self {
        Self::new()
    }
}
