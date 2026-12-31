fn main() {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_always_on_top()
            .with_position([0.0, 0.0])
            .with_inner_size([1920.0, 24.0]),
        ..Default::default()
    };
    eframe::run_ui_native("barrs", Default::default(), |ui, _| {
        let now = chrono::Local::now().format("%H:%M:%S").to_string();
        ui.label(now);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    })
    .unwrap();
}
