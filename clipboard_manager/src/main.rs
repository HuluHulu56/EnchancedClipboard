use arboard::Clipboard;
use rdev::{listen, Event, EventType, Key};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

const HISTORY_LIMIT: usize = 10; //enough space to code an entire EnchancedClipboard from StackOverflow code

fn main() {
    let clipboard_history = Arc::new(Mutex::new(VecDeque::new()));
    let clipboard_clone = clipboard_history.clone();

    thread::spawn(move || {
        let mut clipboard = Clipboard::new().unwrap();
        let mut last = String::new();

        loop {
            if let Ok(current) = clipboard.get_text() {
                if current != last {
                    last = current.clone();
                    let mut history = clipboard_clone.lock().unwrap();
                    history.push_front(current);
                    if history.len() > HISTORY_LIMIT {
                        history.pop_back();
                    }
                }
            }
            thread::sleep(Duration::from_millis(200));
        }
    });

    let pressed_keys = Arc::new(Mutex::new(Vec::new()));
    let keys_clone = pressed_keys.clone();
    let history_clone = clipboard_history.clone();
    let number_pressed = Arc::new(Mutex::new(None));
    let number_clone = number_pressed.clone();

    listen(move |event: Event| {
        match event.event_type {
            EventType::KeyPress(key) => {
                let mut keys = keys_clone.lock().unwrap();
                if !keys.contains(&key) {
                    keys.push(key);
                }

                if keys.contains(&Key::ControlLeft) && keys.contains(&Key::KeyV) {
                    let idx = match key {
                        Key::Num1 => Some(1),
                        Key::Num2 => Some(2),
                        Key::Num3 => Some(3),
                        Key::Num4 => Some(4),
                        Key::Num5 => Some(5),
                        Key::Num6 => Some(6),
                        Key::Num7 => Some(7),
                        Key::Num8 => Some(8),
                        Key::Num9 => Some(9),
                        _ => None,
                    };
                    if idx.is_some() {
                        *number_clone.lock().unwrap() = idx;
                    }
                }
            }
            EventType::KeyRelease(key) => {
                if key == Key::KeyV {
                    let idx_opt = number_pressed.lock().unwrap().take();
                    let history = history_clone.lock().unwrap();
                    let mut cb = Clipboard::new().unwrap();

                    if let Some(idx) = idx_opt {
                        if idx - 1 < history.len() {
                            cb.set_text(history[idx - 1].clone()).unwrap();
                        }
                    } else {
                        if !history.is_empty() {
                            cb.set_text(history[0].clone()).unwrap();
                        }
                    }
                }
                keys_clone.lock().unwrap().retain(|&k| k != key);
            }
            _ => {}
        }
    })
    .unwrap();
}
