# egui-focus-recovery

An [`egui`](https://github.com/emilk/egui) `Plugin` that moves keyboard focus to the next control when `egui` removes or disables the focused one.

Without it, `egui` drops focus when the focused widget disappears (a "Dismiss" button that hides itself) or is disabled (a "Submit" button that disables itself). Keyboard and screen-reader users are left with nothing focused, and Tab starts again from the first control. With it, focus goes to the control that took the old one's place:

- the next focusable widget in the same layer (so focus stays inside a window or modal);
- else the one before it;
- else nowhere, as in plain `egui`.

Focus that leaves a control on purpose (Escape, a click elsewhere, `surrender_focus`, Tab) is not moved.

The plugin only uses `egui`'s own focus, so it works on every platform: native, web, and through AccessKit adapters, which report the new focus to screen readers. With [`egui-web-accesskit`](https://crates.io/crates/egui-web-accesskit), the browser's DOM focus follows it too.

## Quick start

Add the branch matching your `egui` version to `Cargo.toml`, and register the plugin once during app setup (for example inside `eframe`'s `CreationContext` callback):

```toml
[dependencies]
# For egui 0.37 (use branch = "egui-0.36" or "egui-0.35" for older egui):
egui-focus-recovery = { git = "https://github.com/Spodeian/egui-focus-recovery" }
```

```rust
cc.egui_ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
```

## How it works

At the start of each pass the plugin remembers the focused widget. At the end, if that widget is gone or disabled and focus has not moved elsewhere, it requests focus for the focusable widget at the same position in that widget's layer. It uses a position, not the next widget's id, because `egui`'s automatic ids shift when a widget disappears, so the widgets after it come back with new ids.

## Version compatibility

This repository mirrors `egui`'s minor version:

| `egui` | `egui-focus-recovery` | Branch      |
| ------ | --------------------- | ----------- |
| `0.37` | `0.37`                | `main`      |
| `0.36` | `0.36`                | `egui-0.36` |
| `0.35` | `0.35`                | `egui-0.35` |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
