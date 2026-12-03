use enigo::{Enigo, Keyboard, Settings};
use rand::{RngExt, rng};

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread,
    time::{Duration, Instant},
};

pub fn write_on(text: String, running: Arc<AtomicBool>, tx: Sender<char>) {
    // Nie uruchamiaj wątku dla pustego tekstu
    if text.is_empty() {
        return;
    }

    thread::spawn(move || {
        // Iterator cykliczny
        let mut chars = text.chars().chain(std::iter::once(' ')).cycle();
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
            let c = chars.next().unwrap();

            let delay = new_rng.random_range(150..=1500);
            let deadline = Instant::now() + Duration::from_millis(delay);

            // Czekaj, ale kontroluj możliwość zatrzymania
            while Instant::now() < deadline {
                if !running.load(Ordering::Relaxed) {
                    return;
                }

                thread::sleep(Duration::from_millis(10));
            }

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
