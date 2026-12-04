# egui-focus-recovery

An [`egui`](https://github.com/emilk/egui) `Plugin` that moves keyboard focus to the next control when `egui` removes or disables the focused one.

Without it, `egui` drops focus when the focused widget disappears (a "Dismiss" button that hides itself) or is disabled (a "Submit" button that disables itself). Keyboard and screen-reader users are left with nothing focused, and Tab starts again from the first control. With it, focus goes to the control that took the old one's place:

- the next focusable widget in the same layer (so focus stays inside a window or modal);
- else the one before it;
- else nowhere, as in plain `egui`.

Focus that leaves a control on purpose (Escape, a click elsewhere, `surrender_focus`, Tab) is not moved.

The plugin only uses `egui`'s own focus, so it works on every platform: native, web, and through AccessKit adapters, which report the new focus to screen readers. With [`egui-web-accesskit`](https://crates.io/crates/egui-web-accesskit), the browser's DOM focus follows it too.

```rust
cc.egui_ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
```

## How it works

At the start of each pass the plugin remembers the focused widget. At the end, if that widget is gone or disabled and focus has not moved elsewhere, it requests focus for the focusable widget at the same position in that widget's layer. It uses a position, not the next widget's id, because `egui`'s automatic ids shift when a widget disappears, so the widgets after it come back with new ids.

## egui versions

| egui | egui-focus-recovery |
| ---- | ------------------- |
| 0.37 | 0.1                 |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
