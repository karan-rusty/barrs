use gtk::prelude::*;
use niri_ipc::socket::Socket;
use niri_ipc::state::{EventStreamState, EventStreamStatePart};
use niri_ipc::{Action, Request, WorkspaceReferenceArg};

/// Runs `pick` after every niri event
pub fn listen<T: PartialEq + Clone + Send + 'static>(
    pick: impl Fn(&EventStreamState) -> T + Send + 'static,
) -> async_channel::Receiver<T> {
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let mut socket = Socket::connect().unwrap();
        socket.send(Request::EventStream).unwrap().unwrap();
        let mut next_event = socket.read_events();
        let mut state = EventStreamState::default();
        let mut last = None;
        loop {
            state.apply(next_event().unwrap());
            let new = Some(pick(&state));
            if new != last {
                last = new.clone();
                tx.send_blocking(new.unwrap()).unwrap();
            }
        }
    });
    rx
}

pub fn window_title(config: &serde_json::Value) -> gtk::Label {
    let label = gtk::Label::new(None);
    label.set_widget_name("window");
    let max = config["max-length"].as_u64().unwrap_or(1000) as usize;
    let rx = listen(|state| {
        let focused = state.windows.windows.values().find(|w| w.is_focused);
        focused.and_then(|w| w.title.clone()).unwrap_or_default()
    });
    let l = label.clone();
    gtk::glib::spawn_future_local(async move {
        while let Ok(title) = rx.recv().await {
            let mut short: String = title.chars().take(max).collect();
            if short != title {
                short.push('…');
            }
            l.set_text(&short);
        }
    });
    label
}

pub fn workspaces() -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row.set_widget_name("workspaces");
    let rx = listen(|state| {
        let mut list: Vec<_> = state.workspaces.workspaces.values().cloned().collect();
        list.sort_by_key(|w| w.idx);
        list
    });
    let buttons = row.clone();
    gtk::glib::spawn_future_local(async move {
        while let Ok(list) = rx.recv().await {
            for old in buttons.children() {
                buttons.remove(&old);
            }
            for w in list {
                let button = gtk::Button::with_label(&w.idx.to_string());
                if w.is_active {
                    button.style_context().add_class("active");
                }
                button.connect_clicked(move |_| focus_workspace(w.id));
                buttons.add(&button);
            }
            buttons.show_all();
        }
    });
    row
}

fn focus_workspace(id: u64) {
    let action = Action::FocusWorkspace {
        reference: WorkspaceReferenceArg::Id(id),
        skip_animation: false,
    };
    let mut socket = Socket::connect().unwrap();
    socket.send(Request::Action(action)).unwrap().unwrap();
}
