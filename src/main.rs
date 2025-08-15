use rdev::{grab, simulate, Event, EventType, Key, SimulateError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use arboard::Clipboard;

const HISTORY_CAPACITY: usize = 9; //how many clipboard entries to keep (i suggest 9 for default entry and number 2-8)
const RESTORE_DELAY_MS: u64 = 60; //delay before restoring original clipboard after historical paste, because i had some issues with for example electron apps, that dont paste the text right after the keybind, so thats why there is just a small preventive delay

fn send_v_only() -> Result<(), SimulateError> {
    simulate(&EventType::KeyPress(Key::KeyV))?;
    simulate(&EventType::KeyRelease(Key::KeyV))?;
    Ok(())
}

fn read_clipboard() -> Option<String> {
    let mut cb = Clipboard::new().ok()?;
    cb.get_text().ok()
}

fn write_clipboard(text: &str) -> bool {
    if let Ok(mut cb) = Clipboard::new() {
        cb.set_text(text.to_string()).is_ok()
    } else {
        false
    }
}

fn is_ctrl(k: Key) -> bool {
    matches!(k, Key::ControlLeft | Key::ControlRight)
}

struct ComboState {
    ctrl_down: bool,
    v_down: bool,
    pasted_this_combo: bool,
}

fn main() {
    //shared state for modifier tracking
    let state = Arc::new(Mutex::new(ComboState { ctrl_down: false, v_down: false, pasted_this_combo: false }));
    //clipboard history (newest at end)
    let history: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::with_capacity(HISTORY_CAPACITY)));

    let state_c = Arc::clone(&state);
    let history_c = Arc::clone(&history);

    if let Err(e) = grab(move |event: Event| {
        enum Action {
            NonePassThrough,
            CaptureClipboard,                 // ctrl + c release
            HistoricalPaste { offset: usize }, // ctrl + v + number
            NormalPaste,                      // ctrl + v release (latest)
            StartCombo,                       // ctrl + v key press
        }

        let mut action = Action::NonePassThrough;
        let mut swallow = false;

        {
            let mut st = state_c.lock().unwrap();
            match event.event_type {
                EventType::KeyPress(k) if is_ctrl(k) => {
                    st.ctrl_down = true;
                }
                EventType::KeyRelease(k) if is_ctrl(k) => {
                    st.ctrl_down = false;
                    st.v_down = false;
                    st.pasted_this_combo = false;
                }
                EventType::KeyRelease(Key::KeyC) if st.ctrl_down => {
                    action = Action::CaptureClipboard; //do outside lock
                }
                EventType::KeyPress(Key::KeyV) if st.ctrl_down => {
                    st.v_down = true;
                    st.pasted_this_combo = false;
                    action = Action::StartCombo;
                    swallow = true;
                }
                EventType::KeyPress(k) if st.ctrl_down && st.v_down && !st.pasted_this_combo => {
                    if let Some(offset) = map_number_key_to_offset(k) {
                        if offset >= 1 { //offset 1 => previous item
                            action = Action::HistoricalPaste { offset };
                            //mark as pasted so further number presses won't retrigger inside same combo
                            st.pasted_this_combo = true; //optimistic; will revert on failure inside action
                            swallow = true;
                        }
                    }
                }
                EventType::KeyRelease(Key::KeyV) if st.ctrl_down && st.v_down => {
                    if !st.pasted_this_combo {
                        action = Action::NormalPaste;
                    } else {
                        //already handled historical paste
                    }
                    st.v_down = false;
                    st.pasted_this_combo = false;
                    swallow = true;
                }
                _ => {}
            }
        } //lock scope ends here

        match action {
            Action::CaptureClipboard => {
                if let Some(text) = read_clipboard() {
                    let mut hist = history_c.lock().unwrap();
                    if hist.last().map(|s| s != &text).unwrap_or(true) {
                        hist.push(text);
                        if hist.len() > HISTORY_CAPACITY {
                            let overflow = hist.len() - HISTORY_CAPACITY;
                            hist.drain(0..overflow);
                        }
                    }
                }
            }
            Action::HistoricalPaste { offset } => {
                //find chosen text
                let chosen = {
                    let hist = history_c.lock().unwrap();
                    if hist.len() > offset { Some(hist[hist.len() - 1 - offset].clone()) } else { None }
                };
                if let Some(chosen_text) = chosen {
                    let original_clip = read_clipboard();
                    if write_clipboard(&chosen_text) {
                        if let Err(err) = send_v_only() { eprintln!("historical paste simulate failed: {err}"); }
                        if let Some(orig) = original_clip {
                            thread::spawn(move || {
                                thread::sleep(Duration::from_millis(RESTORE_DELAY_MS));
                                let _ = write_clipboard(&orig);
                            });
                        }
                    } else {
                        eprintln!("failed to write chosen history entry to clipboard");
                        // rollback pasted_this_combo flag so user can retry
                        if let Ok(mut st) = state_c.lock() { st.pasted_this_combo = false; }
                    }
                } else {
                    eprintln!("not enough history for requested offset {offset}");
                    if let Ok(mut st) = state_c.lock() { st.pasted_this_combo = false; }
                }
            }
            Action::NormalPaste => {
                if let Err(err) = send_v_only() { eprintln!("ctrl + v simulate failed: {err}"); }
            }
            Action::StartCombo | Action::NonePassThrough => {}
        }

        if swallow { None } else { Some(event) }
    }) {
        eprintln!("global keyboard grab failed: {e:?}");
    }
}

fn map_number_key_to_offset(key: Key) -> Option<usize> { //yeah i dont think there is a prettier way of doing this
    match key {
        Key::Num2 => Some(1),
        Key::Num3 => Some(2),
        Key::Num4 => Some(3),
        Key::Num5 => Some(4),
        Key::Num6 => Some(5),
        Key::Num7 => Some(6),
        Key::Num8 => Some(7),
        Key::Num9 => Some(8),
        _ => None,
    }
}
