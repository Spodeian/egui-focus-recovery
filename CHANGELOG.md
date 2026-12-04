# Changelog

All notable changes to `egui-focus-recovery` are documented here. The crate versions mirror `egui`'s minor version:

- `0.37.x` (`main` branch) targets `egui` `0.37`
- `0.36.x` (`egui-0.36` branch) targets `egui` `0.36`
- `0.35.x` (`egui-0.35` branch) targets `egui` `0.35`

## 0.37.0 / 0.36.0 / 0.35.0

### Added

- `FocusRecoveryPlugin`: moves keyboard focus to the next control (else the one before it) in the same layer when `egui` removes or disables the focused one. Shift+Tab, Up or Left pressed in that frame pick the control before it instead; focus never goes behind a modal; each viewport, immediate ones included, keeps its own record.
