use rand::{RngExt, rng};

use enigo::{Enigo, Keyboard, Settings};

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread,
    time::Duration,
};

pub fn write_on(text: String, running: Arc<AtomicBool>, tx: Sender<char>) {
    thread::spawn(move || {
        let mut chars = text.chars();
        let mut new_rng = rng();

        // Initialize Enigo
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(enigo) => enigo,
            Err(err) => {
                eprintln!("Enigo initialization error: {err}");
                return;
            }
        };

        while running.load(Ordering::Relaxed) {
            let Some(c) = chars.next() else {
                break;
            };

            let delay = new_rng.random_range(150..=2000);

            thread::sleep(Duration::from_millis(delay));

            if !running.load(Ordering::Relaxed) {
                break;
            }

            // Type character into the active application
            if let Err(err) = enigo.text(&c.to_string()) {
                eprintln!("Keyboard error: {err}");
                break;
            }

            // Notify GUI
            if tx.send(c).is_err() {
                break;
            }
        }
    });
}
