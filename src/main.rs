use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

fn main() {
    let app = gtk4::Application::new(Some("dev.barrs"), Default::default());
    app.connect_activate(|app| {
        let window = gtk4::ApplicationWindow::new(app);
        let path = std::env::home_dir()
            .unwrap()
            .join(".config/waybar/config.jsonc");
        let text = std::fs::read_to_string(path).unwrap();
        let mut config: serde_json::Value = json5::from_str(&text).unwrap();

        if config.is_array() {
            config = config[0].take();
        }

        let bar = gtk4::CenterBox::new();
        let clock = gtk4::Label::new(Some("clock"));
        let left = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        let center = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        let right = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        for (key, side) in [
            ("modules-left", &left),
            ("modules-center", &center),
            ("modules-right", &right),
        ] {
            for module in config[key].as_array().unwrap() {
                let name = module.as_str().unwrap();
                if name == "clock" {
                    side.append(&clock);
                } else {
                    side.append(&gtk4::Label::new(Some(name)));
                }
            }
        }
        bar.set_start_widget(Some(&left));
        bar.set_center_widget(Some(&center));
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
