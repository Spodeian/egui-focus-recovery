# Changelog

All notable changes to `egui-focus-recovery` are documented here. The crate versions mirror `egui`'s minor version:

- `0.38.x` (`main` branch) targets `egui` `0.38`
- `0.37.x` (`egui-0.37` branch) targets `egui` `0.37`
- `0.36.x` (`egui-0.36` branch) targets `egui` `0.36`
- `0.35.x` (`egui-0.35` branch) targets `egui` `0.35`

## 0.38.1

### Changed
- When the focused control disappears and its layer has no control left (a window, popup or notice closed), focus now returns to the control most recently focused outside it, else goes to the first control on screen. It used to stay dropped.

### Fixed
- An arrow key pressed as a focused text field disappears no longer picks the control before it.
- When every control before the lost one is new in the same frame, and as many controls remain, focus keeps the lost control's position instead of going to the first control.

## 0.38.0

### Changed
- Updated `egui` dependency and demo to `0.38` (`E1`).
- Added unit tests covering `egui::EmbeddedView` focus recovery and `FocusDirection` / `Memory::focused_via()` behavior on Shift+Tab vs recovery.
- Added CI `MSRV (1.95)` and wasm32 documentation checks.

## 0.37.3

### Changed
- Release automation: added tag-triggered crates.io trusted publishing workflow (`.github/workflows/release.yml`) and `docs.rs` wasm32 target metadata.

## 0.37.2 / 0.36.2 / 0.35.2

### Added
- `FocusRecoveryPlugin::set_enabled` and `is_enabled`: turn recovery on or off while the app runs (it starts on), for a settings toggle or to compare with plain `egui`.
- Browser demo (`examples/demo`, published to GitHub Pages from `main`) with a "Focus recovery" checkbox, controls that remove or disable themselves, and `egui-web-accesskit` so focus is visible to the keyboard and screen readers.

## 0.37.1 / 0.36.1 / 0.35.1

### Changed
- Documentation only: source comments that read as informal notes now say "Known limitation", and one constant's documentation sentence is corrected. No behaviour change.

## 0.37.0 / 0.36.0 / 0.35.0

### Added

- `FocusRecoveryPlugin`: moves keyboard focus to the next control (else the one before it) in the same layer when `egui` removes or disables the focused one. Shift+Tab, Up or Left pressed in that frame pick the control before it instead; focus never goes behind a modal; each viewport, immediate ones included, keeps its own record.
