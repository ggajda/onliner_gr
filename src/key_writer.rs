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

pub enum WriterMessage {
    Character(char),
    ClearOutput,
}

pub fn write_on(text: String, running: Arc<AtomicBool>, tx: Sender<WriterMessage>) {
    if text.is_empty() {
        return;
    }

    thread::spawn(move || {
        let cycle_length = text.chars().count() + 1;

        let mut chars = text.chars().chain(std::iter::once(' ')).cycle();

        let mut new_rng = rng();
        let mut char_count = 0;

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

            while Instant::now() < deadline {
                if !running.load(Ordering::Relaxed) {
                    return;
                }

                thread::sleep(Duration::from_millis(10));
            }

            if !running.load(Ordering::Relaxed) {
                break;
            }

            if let Err(err) = enigo.text(&c.to_string()) {
                eprintln!("Keyboard error: {err}");
                break;
            }

            if tx.send(WriterMessage::Character(c)).is_err() {
                break;
            }

            char_count += 1;

            // Koniec pełnego cyklu tekstu
            if char_count == cycle_length {
                char_count = 0;

                if tx.send(WriterMessage::ClearOutput).is_err() {
                    break;
                }
            }
        }
    });
}
