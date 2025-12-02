use std::sync::Arc;
use eframe::egui;
use launchdarkly_server_sdk::{Client, ConfigBuilder, Context, ContextBuilder};

const SDK_KEY: &str = "sdk-4c9592c8-c813-4fa0-9d75-28bf7e26e7ca";
const FLAG_KEY: &str = "Low-Battery-Mode-LD-5";

#[tokio::main]
async fn main() -> eframe::Result<()> {
    let config = ConfigBuilder::new(SDK_KEY)
        .build()
        .expect("Failed to build LD config");

    let client = Client::build(config).expect("Failed to create LD client");

    client.start_with_default_executor();

    // wait for LD client initialization
    client.initialized_async().await;

    let context = ContextBuilder::new("vehicle-ecu-demo-context")
        .build()
        .expect("Failed to build LD context");

    let client = Arc::new(client);
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Low Battery Mode Demo",
        native_options,
        Box::new(move |_cc| {
            Box::new(BatteryApp::new(
                client.clone(),
                context.clone(),
            ))
        }),
    )
}

#[derive(Copy, Clone)]
enum UserSetting {
    On,
    Off,
}

struct BatteryApp {
    ld_client: Arc<Client>,
    ld_context: Context,

    battery_percent: u8,

    // Essential features (can be toggled)
    steering_user: UserSetting,
    brake_user: UserSetting,
    lka_user: UserSetting,

    // Non-essential features
    ac_user: UserSetting,
    seat_user: UserSetting,
    wireless_user: UserSetting,

    last_flag_value: Option<bool>,
}

impl BatteryApp {
    fn new(ld_client: Arc<Client>, ld_context: Context) -> Self {
        Self {
            ld_client,
            ld_context,
            battery_percent: 90,

            steering_user: UserSetting::On,
            brake_user: UserSetting::On,
            lka_user: UserSetting::On,

            ac_user: UserSetting::On,
            seat_user: UserSetting::Off,
            wireless_user: UserSetting::On,

            last_flag_value: None,
        }
    }

    fn draw_feature(
        ui: &mut egui::Ui,
        title: &str,
        user_setting: &mut UserSetting,
        locked: bool,
        label_color: egui::Color32,
    ) {
        ui.vertical(|ui| {
            ui.set_min_width(200.0);
            
            // Feature name
            ui.label(
                egui::RichText::new(title)
                    .size(14.0)
                    .color(label_color)
            );
            
            ui.add_space(8.0);
            
            // Status display
            let (status_text, status_color, bg_color) = if locked {
                ("LOCKED", egui::Color32::WHITE, egui::Color32::from_rgb(150, 150, 150))
            } else {
                match *user_setting {
                    UserSetting::On => ("ON", egui::Color32::WHITE, egui::Color32::from_rgb(80, 180, 100)),
                    UserSetting::Off => ("OFF", egui::Color32::from_rgb(100, 100, 100), egui::Color32::from_rgb(230, 230, 230)),
                }
            };
            
            let button = egui::Button::new(
                egui::RichText::new(status_text)
                    .size(15.0)
                    .color(status_color)
            )
            .fill(bg_color)
            .min_size(egui::vec2(200.0, 40.0))
            .rounding(6.0);
            
            let resp = ui.add_enabled(!locked, button);
            
            if resp.clicked() && !locked {
                *user_setting = match *user_setting {
                    UserSetting::On => UserSetting::Off,
                    UserSetting::Off => UserSetting::On,
                };
            }
        });
    }
}

impl eframe::App for BatteryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let auto_power_saving =
            self.ld_client
                .bool_variation(&self.ld_context, FLAG_KEY, false);

        // Log when the flag changes
        if self.last_flag_value != Some(auto_power_saving) {
            self.last_flag_value = Some(auto_power_saving);

            if auto_power_saving {
                println!("low battery mode flag is ON");
            } else {
                println!("low battery mode flag is OFF");
            }
        }

        let locked = auto_power_saving && self.battery_percent <= 20;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(245, 245, 247)))
            .show(ctx, |ui| {
                ui.add_space(30.0);
                
                // Title
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Low Battery Power Mode Demo")
                            .size(24.0)
                            .strong()
                            .color(egui::Color32::from_rgb(30, 30, 30))
                    );
                });

                ui.add_space(30.0);

                // Battery section with green styling
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(230, 255, 230))
                        .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(80, 200, 120)))
                        .rounding(8.0)
                        .inner_margin(20.0)
                        .show(ui, |ui| {
                            ui.set_width(500.0);
                            
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Battery Level:")
                                            .size(16.0)
                                            .color(egui::Color32::from_rgb(40, 120, 60))
                                    );
                                    
                                    ui.add_space(10.0);
                                    
                                    let slider = egui::Slider::new(&mut self.battery_percent, 0..=100)
                                        .show_value(false);
                                    ui.add(slider);
                                    
                                    ui.add_space(10.0);
                                    
                                    ui.label(
                                        egui::RichText::new(format!("{}%", self.battery_percent))
                                            .size(18.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(40, 120, 60))
                                    );
                                });
                                
                                ui.add_space(10.0);
                                
                                // 배터리 게이지 (동적 크기)
                                let battery_color = if self.battery_percent <= 20 {
                                    egui::Color32::from_rgb(220, 50, 50)
                                } else if self.battery_percent <= 50 {
                                    egui::Color32::from_rgb(255, 180, 50)
                                } else {
                                    egui::Color32::from_rgb(80, 200, 120)
                                };
                                
                                let progress = egui::ProgressBar::new(self.battery_percent as f32 / 100.0)
                                    .fill(battery_color)
                                    .show_percentage();
                                
                                ui.add(progress);
                            });
                        });
                });

                ui.add_space(30.0);

                // Essential Features Section
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(200, 50, 50)))
                        .rounding(10.0)
                        .inner_margin(25.0)
                        .show(ui, |ui| {
                            ui.set_width(700.0);
                            
                            ui.label(
                                egui::RichText::new("Driving Essential Features")
                                    .size(20.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(200, 50, 50))
                            );
                            
                            ui.add_space(20.0);
                            
                            ui.horizontal(|ui| {
                                Self::draw_feature(
                                    ui,
                                    "Steering",
                                    &mut self.steering_user,
                                    false,
                                    egui::Color32::from_rgb(200, 50, 50)
                                );
                                
                                ui.add_space(20.0);
                                
                                Self::draw_feature(
                                    ui,
                                    "Brake System",
                                    &mut self.brake_user,
                                    false,
                                    egui::Color32::from_rgb(200, 50, 50)
                                );
                                
                                ui.add_space(20.0);
                                
                                Self::draw_feature(
                                    ui,
                                    "Lane Keeping Assist",
                                    &mut self.lka_user,
                                    false,
                                    egui::Color32::from_rgb(200, 50, 50)
                                );
                            });
                        });
                });

                ui.add_space(25.0);

                // Non-Essential Features Section
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(50, 100, 200)))
                        .rounding(10.0)
                        .inner_margin(25.0)
                        .show(ui, |ui| {
                            ui.set_width(700.0);
                            
                            ui.label(
                                egui::RichText::new("Driving Non-Essential Features")
                                    .size(20.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(50, 100, 200))
                            );
                            
                            ui.add_space(20.0);
                            
                            ui.horizontal(|ui| {
                                Self::draw_feature(
                                    ui,
                                    "Air Conditioning",
                                    &mut self.ac_user,
                                    locked,
                                    egui::Color32::from_rgb(50, 100, 200)
                                );
                                
                                ui.add_space(20.0);
                                
                                Self::draw_feature(
                                    ui,
                                    "Seat Heating/Ventilation",
                                    &mut self.seat_user,
                                    locked,
                                    egui::Color32::from_rgb(50, 100, 200)
                                );
                                
                                ui.add_space(20.0);
                                
                                Self::draw_feature(
                                    ui,
                                    "Wireless Charging",
                                    &mut self.wireless_user,
                                    locked,
                                    egui::Color32::from_rgb(50, 100, 200)
                                );
                            });
                            
                            if locked {
                                ui.add_space(20.0);
                                egui::Frame::none()
                                    .fill(egui::Color32::from_rgb(255, 240, 240))
                                    .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(200, 50, 50)))
                                    .rounding(6.0)
                                    .inner_margin(12.0)
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new("LOCKED: Battery below 20% with power saving mode enabled")
                                                .color(egui::Color32::from_rgb(200, 50, 50))
                                                .size(13.0)
                                        );
                                    });
                            }
                        });
                });

                ui.add_space(20.0);
            });
    }
}