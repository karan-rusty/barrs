use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

fn main() {
    let app = gtk4::Application::new(Some("dev.barrs"), Default::default());
    app.connect_activate(|app| {
        let window = gtk4::ApplicationWindow::new(app);
        let text = std::fs::read_to_string("/home/ark/Projects/barrs/config.json").unwrap();
        let config: serde_json::Value = serde_json::from_str(&text).unwrap();
        println!("{config:#}");

        let bar = gtk4::CenterBox::new();
        let left = gtk4::Label::new(Some("left"));
        let clock = gtk4::Label::new(Some("clock"));
        let right = gtk4::Label::new(Some("right"));
        bar.set_start_widget(Some(&left));
        bar.set_center_widget(Some(&clock));
        bar.set_end_widget(Some(&right));
        window.set_child(Some(&bar));
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.auto_exclusive_zone_enable();
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.present();

        gtk4::glib::timeout_add_seconds_local(1, move || {
            let now = chrono::Local::now().format("%H:%M:%S").to_string();
            clock.set_text(&now);
            gtk4::glib::ControlFlow::Continue
        });
    });
    app.run();
}
