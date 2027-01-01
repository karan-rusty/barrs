use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use niri_ipc::socket::Socket;
use niri_ipc::state::{EventStreamState, EventStreamStatePart};
use niri_ipc::{Action, Request, WorkspaceReferenceArg};

fn icon(config: &serde_json::Value, percent: usize) -> String {
    let Some(icons) = config["format-icons"].as_array() else {
        return String::new();
    };
    let i = percent * icons.len() / 100;
    icons[i.min(icons.len() - 1)].as_str().unwrap().to_string()
}

fn workspaces() -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let mut socket = Socket::connect().unwrap();
        socket.send(Request::EventStream).unwrap().unwrap();
        let mut next_event = socket.read_events();
        let mut state = EventStreamState::default();
        let mut last = Vec::new();
        loop {
            state.apply(next_event().unwrap());
            let mut list: Vec<_> = state.workspaces.workspaces.values().cloned().collect();
            list.sort_by_key(|w| w.idx);
            if list != last {
                last = list.clone();
                tx.send_blocking(list).unwrap();
            }
        }
    });
    let buttons = row.clone();
    gtk4::glib::spawn_future_local(async move {
        while let Ok(list) = rx.recv().await {
            while let Some(old) = buttons.first_child() {
                buttons.remove(&old);
            }
            for w in list {
                let button = gtk4::Button::with_label(&w.idx.to_string());
                if w.is_active {
                    button.add_css_class("active");
                }
                button.connect_clicked(move |_| {
                    let reference = WorkspaceReferenceArg::Id(w.id);
                    let action = Action::FocusWorkspace {
                        reference,
                        skip_animation: false,
                    };
                    let mut socket = Socket::connect().unwrap();
                    socket.send(Request::Action(action)).unwrap().unwrap();
                });
                buttons.append(&button);
            }
        }
    });
    row
}

// TODO: copy paste of workspaces()
fn window_title() -> gtk4::Label {
    let label = gtk4::Label::new(None);
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let mut socket = Socket::connect().unwrap();
        socket.send(Request::EventStream).unwrap().unwrap();
        let mut next_event = socket.read_events();
        let mut state = EventStreamState::default();
        loop {
            state.apply(next_event().unwrap());
            let focused = state.windows.windows.values().find(|w| w.is_focused);
            let title = focused.and_then(|w| w.title.clone()).unwrap_or_default();
            tx.send_blocking(title).unwrap();
        }
    });
    let l = label.clone();
    gtk4::glib::spawn_future_local(async move {
        while let Ok(title) = rx.recv().await {
            l.set_text(&title);
        }
    });
    label
}

fn main() {
    let app = gtk4::Application::new(Some("dev.barrs"), Default::default());
    app.connect_activate(|app| {
        let window = gtk4::ApplicationWindow::new(app);
        let path = match std::env::args().nth(1) {
            Some(path) => path.into(),
            None => std::env::home_dir()
                .unwrap()
                .join(".config/waybar/config.jsonc"),
        };
        let text = std::fs::read_to_string(path).unwrap();
        let mut config: serde_json::Value = json5::from_str(&text).unwrap();

        if config.is_array() {
            config = config[0].take();
        }

        let bar = gtk4::CenterBox::new();
        let mut labels = Vec::new();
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
                if name == "niri/workspaces" {
                    side.append(&workspaces());
                    continue;
                }
                if name == "niri/window" {
                    side.append(&window_title());
                    continue;
                }
                let label = gtk4::Label::new(Some(name));
                side.append(&label);
                labels.push((name.to_string(), label, config[name].clone()));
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

        let mut sys = sysinfo::System::new_all().unwrap();
        gtk4::glib::timeout_add_seconds_local(1, move || {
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
            gtk4::glib::ControlFlow::Continue
        });
    });
    app.run_with_args::<&str>(&[]);
}
