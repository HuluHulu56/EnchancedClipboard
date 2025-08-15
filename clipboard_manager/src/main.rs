use rdev::{grab, simulate, Event, EventType, Key, SimulateError};
use std::sync::{Arc, Mutex};

fn send_v_only() -> Result<(), SimulateError> {
    simulate(&EventType::KeyPress(Key::KeyV))?;
    simulate(&EventType::KeyRelease(Key::KeyV))?;
    Ok(())
}

fn is_ctrl(k: Key) -> bool {
    matches!(k, Key::ControlLeft | Key::ControlRight)
}

fn main() {
    let ctrl_down = Arc::new(Mutex::new(false));
    let ctrl_down_c = Arc::clone(&ctrl_down);

    if let Err(e) = grab(move |event: Event| {
        match event.event_type {
            EventType::KeyPress(key) if is_ctrl(key) => {
                *ctrl_down_c.lock().unwrap() = true;
                return Some(event);
            }
            EventType::KeyRelease(key) if is_ctrl(key) => {
                *ctrl_down_c.lock().unwrap() = false;
                return Some(event);
            }
            EventType::KeyPress(Key::KeyV) if *ctrl_down_c.lock().unwrap() => {
                //here i literally have to swallow the v press event so it doesnt type "v"
                return None;
            }
            EventType::KeyRelease(Key::KeyV) if *ctrl_down_c.lock().unwrap() => {
                //simulating just the v, so ctrl stays down
                if let Err(err) = send_v_only() {
                    eprintln!("v press (simulated) failed: {err}");
                }
                return None;
            }
            _ => {}
        }
        Some(event)
    }) {
        eprintln!("global keyboard grab failed: {e:?}");
    }
}
