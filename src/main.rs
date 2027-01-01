mod niri;

use gtk::prelude::*;
use gtk4 as gtk;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

fn icon(config: &serde_json::Value, percent: usize) -> String {
    let Some(icons) = config["format-icons"].as_array() else {
        return String::new();
    };
    let i = percent * icons.len() / 100;
    icons[i.min(icons.len() - 1)].as_str().unwrap().to_string()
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
        css.load_from_path(path.with_file_name("style.css"));
        gtk::style_context_add_provider_for_display(
            &gtk::gdk::Display::default().unwrap(),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );

        let bar = gtk::CenterBox::new();
        let mut labels = Vec::new();
        let left = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let center = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let right = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        for (key, side) in [
            ("modules-left", &left),
            ("modules-center", &center),
            ("modules-right", &right),
        ] {
            for module in config[key].as_array().unwrap() {
                let name = module.as_str().unwrap();
                if name == "niri/workspaces" {
                    side.append(&niri::workspaces());
                    continue;
                }
                if name == "niri/window" {
                    side.append(&niri::window_title(&config[name]));
                    continue;
                }
                let label = gtk::Label::new(Some(name));
                // custom/ntif is #custom-notif in css
                label.set_widget_name(&name.replace("/", "-"));
                side.append(&label);
                labels.push((name.to_string(), label, config[name].clone()));
            }
        }
        bar.set_start_widget(Some(&left));
        bar.set_center_widget(Some(&center));
        bar.set_end_widget(Some(&right));
        window.set_child(Some(&bar));
        window.set_widget_name("waybar");
        if let Some(name) = config["name"].as_str() {
            window.add_css_class(name);
        }
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.auto_exclusive_zone_enable();
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.present();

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
