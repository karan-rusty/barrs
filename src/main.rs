use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

fn main() {
    let app = gtk4::Application::new(Some("dev.barrs"), Default::default());
    app.connect_activate(|app| {
        let window = gtk4::ApplicationWindow::new(app);
        let clock = gtk4::Label::new(Some("clock"));
        window.set_child(Some(&clock));
        window.init_layer_shell();
        window.set_layer(Layer::Top);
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
