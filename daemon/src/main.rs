use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button, Image, ListBox};
use gtk4 as gtk;

use daemon::App;

#[tokio::main]
async fn main() {
    let (tx, rx) = tokio::sync::mpsc::channel(100);
    let app_config = std::sync::Arc::new(App::new(tx));
    let app = Application::builder()
        .application_id("org.example.HelloWorld")
        .build();
    let rx = std::sync::Arc::new(tokio::sync::Mutex::new(rx));
    app.connect_activate(move |app| {
        // We create the main window.
        let win = ApplicationWindow::builder()
            .resizable(false)
            .application(app)
            .width_request(320)
            .height_request(200)
            .title("Hello, World!")
            .build();
        // We create a button with a label.
        //
        win.show();

        let listbox = ListBox::new();
        while let Some(message) = rx.try_lock().ok().and_then(|mut x| x.try_recv().ok()) {
            match message {
                daemon::Message::NewApp(entry) => {
                    println!("Message");
                    let row = gtk::ListBoxRow::new();
                    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 5);
                    if let Some(icon_path) = entry.icon {
                        let image = Image::from_file(icon_path);
                        hbox.append(&image);
                    }
                    if let Some(name) = entry.name {
                        let label = gtk::Label::new(Some(&name));
                        label.set_selectable(true);
                        hbox.append(&label);
                    }
                    if let Some(exec) = entry.exec {
                        let button = Button::with_label("Launch");
                        button.connect_clicked(move |_| {
                            let parts: Vec<&str> = exec.split_whitespace().collect();
                            if !parts.is_empty() {
                                let command = parts[0];
                                let args = &parts[1..];
                                if let Err(e) =
                                    std::process::Command::new(command).args(args).spawn()
                                {
                                    eprintln!("Failed to launch {}: {}", command, e);
                                }
                            }
                        });
                        hbox.append(&button);
                    }
                    row.set_child(Some(&hbox));
                    listbox.append(&row);
                }
            }
        }

        win.set_child(Some(&listbox));
        // Don't forget to make all widgets visible.
    });

    let app_config_arc = app_config.clone();
    tokio::spawn(async move {
        let watch_dirs = app_config_arc.dirs.watch_dirs.clone();
        for dir in watch_dirs {
            let app = app_config_arc.clone();
            tokio::spawn(async move {
                let res = tokio::fs::read_dir(dir).await;
                match res {
                    Ok(mut entries) => {
                        while let Ok(Some(entry)) = entries.next_entry().await {
                            let app = app.clone();
                            tokio::spawn(async move {
                                println!("Found entry: {:?}", entry.path());
                                let resolved_link =
                                    tokio::fs::read_link(entry.path()).await.unwrap();
                                let app_entry = {
                                    let parsed =
                                        freedesktop_entry_parser::parse_entry(resolved_link)
                                            .unwrap();
                                    let desktop_entry = parsed.section("Desktop Entry");
                                    daemon::AppEntry {
                                        name: desktop_entry.attr("Name").map(|s| s.to_string()),
                                        exec: desktop_entry.attr("Exec").map(|s| s.to_string()),
                                        icon: match desktop_entry.attr("Icon") {
                                            Some(icon) if icon.starts_with('/') => {
                                                Some(icon.to_string())
                                            }
                                            Some(icon) => {
                                                // Search in /usr/share/icons/hicolor/48x48/apps/
                                                let icon_path = format!(
                                                    "/run/current-system/sw/share/icons/hicolor/32x32/apps/{}.png",
                                                    icon
                                                );
                                                if std::path::Path::new(&icon_path).exists() {
                                                    Some(icon_path)
                                                } else {
                                                    None
                                                }
                                            }
                                            None => None,
                                        },
                                    }
                                };

                                {
                                    let tx = app.send_channel.lock().await;

                                    let _ =
                                        tx.send(daemon::Message::NewApp(app_entry.clone())).await;
                                }
                            });
                        }
                    }
                    Err(e) => {
                        eprintln!("Error reading directory: {}", e);
                    }
                }
            });
        }
    });

    app.run();
    let app_config = app_config.clone();
    tokio::select! {
        names = app_config.app_names.read() => {
            names.iter().for_each(|entry| {
                println!("App: {:?}", entry.icon);
            })

        }
    }
}
