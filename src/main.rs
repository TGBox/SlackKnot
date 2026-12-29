fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "SlackKnot",
        options,
        Box::new(|_cc| Ok(Box::new(SlackknotApp::default()))),
    )
}

#[derive(Default)]
struct SlackknotApp;

impl eframe::App for SlackknotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("SlackKnot");
            ui.label("Hallo aus SlackKnot!");
        });
    }
}
