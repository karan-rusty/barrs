use gtk::prelude::*;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

pub fn custom(config: &serde_json::Value) -> gtk::Label {
    let label = gtk::Label::new(None);
    let Some(exec) = config["exec"].as_str() else {
        label.set_markup(config["format"].as_str().unwrap_or(""));
        return label;
    };
    let exec = exec.to_string();
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let child = Command::new("sh")
            .args(["-c", &exec])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        for line in BufReader::new(child.stdout.unwrap()).lines() {
            tx.send_blocking(line.unwrap()).unwrap();
        }
    });

    let json = config["return-type"] == "json";
    let l = label.clone();
    gtk::glib::spawn_future_local(async move {
        let mut old_classes: Vec<String> = Vec::new();
        while let Ok(line) = rx.recv().await {
            if !json {
                l.set_markup(&line);
                continue;
            }
            let v: serde_json::Value = serde_json::from_str(&line).unwrap();
            l.set_markup(v["text"].as_str().unwrap_or(""));
            // list of strings ig
            let classes: Vec<String> = match &v["class"] {
                serde_json::Value::Array(list) => list
                    .iter()
                    .map(|c| c.as_str().unwrap().to_string())
                    .collect(),
                other => other.as_str().map(|s| s.to_string()).into_iter().collect(),
            };
            for old in &old_classes {
                l.style_context().remove_class(old);
            }
            for new in &classes {
                l.style_context().add_class(new);
            }
            old_classes = classes;
        }
    });
    label
}
