use rand::{RngExt, rng};

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread,
    time::Duration,
};

pub fn write_on_screen(text: String, running: Arc<AtomicBool>, tx: Sender<bool>) {
    thread::spawn(move || {
        let mut chars = text.chars();
        let mut new_rng = rng();
        let mut left_hand = true;

        while running.load(Ordering::Relaxed) {
            let Some(c) = chars.next() else {
                break;
            };

            let delay = new_rng.random_range(150..=2500);

            thread::sleep(Duration::from_millis(delay));

            if !running.load(Ordering::Relaxed) {
                break;
            }

            println!("{c}");

            // Notify GUI about hand change
            if tx.send(left_hand).is_err() {
                break;
            }

            left_hand = !left_hand;
        }
    });
}
