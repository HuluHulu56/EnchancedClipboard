# Enhanced Clipboard (Windows)

Lightweight keyboard-driven clipboard history helper in Rust.

Core idea: keep using your muscle memory (Ctrl+V) for the latest copy, but gain instant access to older entries with one extra number key.

## Quick Use

Copy stuff normally (Ctrl+C). Then:

* Ctrl+V (release V) – paste the most recently copied text (normal behavior simulated).
* Hold Ctrl+V and press a number 2–9 (while still holding V) – paste older entries:
	* 2 = previous item (one step back)
	* 3 = two steps back
	* …
	* 9 = eight steps back


You never overwrite your current clipboard permanently: for a historical paste the program temporarily swaps in the requested entry, simulates the paste, then restores your original clipboard content after an optional delay.

## How It Works

    1. Global keyboard events are grabbed via `rdev` (with the `unstable_grab` feature).
    2. On Ctrl+C release the current clipboard text is read (if available) and appended to an in‑memory history (deduplicating consecutive identical entries).
    3. When you start a Ctrl+V chord, the physical V key press is swallowed so a literal `v` doesn’t appear in the target app.
    4. If you press a number 2–9 while still holding V, the corresponding older entry is written to the clipboard, a synthetic V press/release is generated so the target app pastes it, then the original clipboard is restored after `RESTORE_DELAY_MS` milliseconds.
    5. If you simply release V (without a number) a normal paste (latest entry) is simulated.

All history stays in RAM only; nothing is written to disk.

## Configuration

These constants live near the top of `src/main.rs`:

* `HISTORY_CAPACITY`: max number of stored entries (newest at end). Default: 9.
* `RESTORE_DELAY_MS`: delay before restoring the original clipboard after a historical paste. Some slower / Electron apps read the clipboard slightly after the key event; set e.g. 60 if you ever see the wrong (latest) item pasted. Default: 0 for fastest path.

Change them and rebuild.

## Build

Prerequisites: Recent Rust toolchain (stable) on Windows.

```cmd
cd clipboard_manager
cargo build --release
```

The executable will be at `clipboard_manager/target/release/clipboard_manager.exe`.

Run it (optionally place a shortcut in Startup to auto‑launch):

```cmd
target\release\clipboard_manager.exe
```

> If you already have another global keyboard hook tool, conflicts are possible. Close others if events are missed.

## Performance & Lag

The grab callback minimizes lock hold time. However if you still feel lag:
* Ensure no antivirus is aggressively scanning the executable.
* Avoid very large clipboard text blobs (MBs) – trimming or skipping could be a future enhancement.
* Try lowering `HISTORY_CAPACITY`.

## Troubleshooting

| Symptom | Possible Cause | Fix |
|---------|----------------|-----|
| Number hotkeys paste the wrong (latest) item | App reads clipboard late; restore too soon | Set `RESTORE_DELAY_MS` to 40–80 |
| Number key types a digit instead of pasting history | V not held when number pressed | Hold Ctrl, press V, keep holding V, then press number |
| Duplicate consecutive entries | Normal if same text copied twice | Working as intended (duplicates suppressed only if immediate previous identical) |
| Nothing captured | Copy produced non-text or app delays population | Try copying again; only plain text is stored |

## Privacy

All clipboard text stays in process memory only. No networking, no files. Quit the program to clear history.

## Limitations / Future Ideas

* Persist history across restarts (opt‑in, encrypted file?)
* GUI overlay to preview history
* Configurable hotkey range / mapping
* Copying of files/other non-plaintext elements.
* 

## Development Notes

Crates:
* `rdev` for global key grab + simulation
* `arboard` for reading/writing the system clipboard

Global hooks can require elevated privileges in some locked‑down environments; normally not needed on a standard Windows desktop session.

## Appendix
Give it a star because literally why not :P Also feel free to reach out with any idea/suggestions on my discord @HuluHulu56
