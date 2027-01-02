mod custom;
mod niri;

use gtk::prelude::*;
use gtk_layer_shell::{Edge, Layer, LayerShell};

fn icon(config: &serde_json::Value, percent: usize) -> String {
    let Some(icons) = config["format-icons"].as_array() else {
        return String::new();
    };
    let i = percent * icons.len() / 100;
    icons[i.min(icons.len() - 1)].as_str().unwrap().to_string()
}

fn wrap(module: &impl IsA<gtk::Widget>) -> gtk::EventBox {
    module.style_context().add_class("module");
    let event_box = gtk::EventBox::new();
    event_box.add(module);
    event_box
}

fn main() {
    let app = gtk::Application::new(Some("dev.barrs"), Default::default());
    app.connect_activate(|app| {
        let window = gtk::ApplicationWindow::new(app);
        let path: std::path::PathBuf = match std::env::args().nth(1) {
            Some(path) => path.into(),
            None => std::env::home_dir()
                .unwrap()
                .join(".config/waybar/config.jsonc"),
        };
        let text = std::fs::read_to_string(&path).unwrap();
        let mut config: serde_json::Value = json5::from_str(&text).unwrap();

        if config.is_array() {
            config = config[0].take();
        }

        let css = gtk::CssProvider::new();
        let css_path = path.with_file_name("style.css");
        css.connect_parsing_error(|_, section, error| {
            let file = section
                .file()
                .and_then(|f| f.basename())
                .unwrap_or_default();
            let line = section.start_line() + 1;
            println!("{}:{line}: {}", file.display(), error.message());
        });
        let _ = css.load_from_path(css_path.to_str().unwrap());
        let monitor = gtk::gio::File::for_path(&css_path)
            .monitor_file(
                gtk::gio::FileMonitorFlags::NONE,
                gtk::gio::Cancellable::NONE,
            )
            .unwrap();
        let reload = css.clone();
        monitor.connect_changed(move |_, _, _, _| {
            let _ = reload.load_from_path(css_path.to_str().unwrap());
        });
        std::mem::forget(monitor);
        gtk::StyleContext::add_provider_for_screen(
            &gtk::gdk::Screen::default().unwrap(),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );

        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let mut labels = Vec::new();
        let spacing = config["spacing"].as_i64().unwrap_or(4) as i32;
        let left = gtk::Box::new(gtk::Orientation::Horizontal, spacing);
        let center = gtk::Box::new(gtk::Orientation::Horizontal, spacing);
        let right = gtk::Box::new(gtk::Orientation::Horizontal, spacing);
        for (key, side) in [
            ("modules-left", &left),
            ("modules-center", &center),
            ("modules-right", &right),
        ] {
            for module in config[key].as_array().unwrap() {
                let name = module.as_str().unwrap();
                if name == "niri/workspaces" {
                    side.add(&wrap(&niri::workspaces()));
                    continue;
                }
                if name == "niri/window" {
                    side.add(&wrap(&niri::window_title(&config[name])));
                    continue;
                }
                if name.starts_with("custom/") {
                    let label = custom::custom(&config[name]);
                    label.set_widget_name(&name.replace("/", "-"));
                    side.add(&wrap(&label));
                    continue;
                }
                let label = gtk::Label::new(Some(name));
                // custom/ntif is #custom-notif in css
                label.set_widget_name(&name.replace("/", "-"));
                side.add(&wrap(&label));
                labels.push((name.to_string(), label, config[name].clone()));
            }
        }
        bar.pack_start(&left, false, false, 0);
        bar.set_center_widget(Some(&center));
        bar.pack_end(&right, false, false, 0);
        window.add(&bar);
        if let Some(name) = config["name"].as_str() {
            window.style_context().add_class(name);
        }
        window.set_size_request(-1, config["height"].as_i64().unwrap_or(-1) as i32);
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.auto_exclusive_zone_enable();
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.show_all();

        let mut sys = sysinfo::System::new_all().unwrap();
        gtk::glib::timeout_add_seconds_local(1, move || {
            sys.refresh_all();
            sys.refresh_memory();
            for (name, label, config) in &labels {
                let format = config["format"].as_str();
                if name == "clock" {
                    let format = format
                        .unwrap_or("{:%H:%M}")
                        .replace("{:", "")
                        .replace("}", "");
                    label.set_markup(&chrono::Local::now().format(&format).to_string());
                } else if name == "cpu" {
                    let usage = sys.global_cpu_usage() as usize;
                    label.set_markup(
                        &format
                            .unwrap_or("{usage}%")
                            .replace("{percentage}", &usage.to_string())
                            .replace("{icon}", &icon(config, usage)),
                    );
                } else if name == "memory" {
                    let used = (sys.used_memory() * 100 / sys.total_memory()) as usize;
                    label.set_markup(
                        &format
                            .unwrap_or("{}%")
                            .replace("{percentage}", &used.to_string())
                            .replace("{}", &used.to_string())
                            .replace("{icon}", &icon(config, used)),
                    );
                } else if name == "battery" {
                    let read = |file: &str| {
                        let path = format!("/sys/class/power_supply/BAT0/{file}");
                        std::fs::read_to_string(path).unwrap().trim().to_string()
                    };
                    let capacity = read("capacity");
                    let mut text = format.unwrap_or("{capacity}%").to_string();
                    if read("status") == "Charging" {
                        text = config["format-charging"]
                            .as_str()
                            .unwrap_or(&text)
                            .to_string();
                    }
                    let icon = icon(config, capacity.parse().unwrap());
                    label.set_markup(
                        &text
                            .replace("{capacity}", &capacity)
                            .replace("{icon}", &icon),
                    );
                }
            }
            gtk::glib::ControlFlow::Continue
        });
    });
    app.run_with_args::<&str>(&[]);
}
