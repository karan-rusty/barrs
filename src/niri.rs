use niri_ipc::Request;
use niri_ipc::socket::Socket;
use niri_ipc::state::{EventStreamState, EventStreamStatePart};

// TODO: copy paste of workspaces()
pub fn window_title(config: &serde_json::Value) -> gtk4::Label {
    let label = gtk4::Label::new(None);
    if let Some(max) = config["max-length"].as_i64() {
        label.set_max_width_chars(max as i32);
        label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    }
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
