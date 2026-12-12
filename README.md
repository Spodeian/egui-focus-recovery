# egui-focus-recovery

[![crates.io](https://img.shields.io/crates/v/egui-focus-recovery.svg)](https://crates.io/crates/egui-focus-recovery)
[![docs.rs](https://docs.rs/egui-focus-recovery/badge.svg?version=0.38)](https://docs.rs/egui-focus-recovery/0.38)
[![CI](https://github.com/Spodeian/egui-focus-recovery/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Spodeian/egui-focus-recovery/actions/workflows/ci.yml?query=branch%3Amain)
[![License: MIT OR Apache-2.0](https://img.shields.io/crates/l/egui-focus-recovery.svg)](#license)

An [`egui`](https://github.com/emilk/egui) `Plugin` that moves keyboard focus to the next control when `egui` removes or disables the focused one.

Without it, `egui` drops focus when the focused widget disappears (a "Dismiss" button that hides itself) or is disabled (a "Submit" button that disables itself). Keyboard and screen-reader users are left with nothing focused, and Tab starts again from the first control. With it, focus goes to the control that took the old one's place:

- the next focusable widget in the same layer (so focus stays inside a window or modal);
- else the one before it;
- else, when nothing is left there (a window, popup or notice closed), the control most recently focused outside it;
- else the first control on screen.

Focus stays dropped, as in plain `egui`, only when no control can take it.

If the user pressed Shift+Tab, Up or Left in the frame the control vanished, focus goes to the control before it instead, and Down or Right do not move focus on a second step. Focus that leaves a control on purpose (Escape, a click elsewhere, `surrender_focus`, Tab) is not moved, and focus never goes to a control behind a modal.

The plugin only uses `egui`'s own focus, so it works on every platform: native, web, and through AccessKit adapters, which report the new focus to screen readers. On the web, pair it with `egui-web-accesskit` (see below).

**[Try the live demo](https://spodeian.github.io/egui-focus-recovery/)**: tab to a control that removes or disables itself, and switch the recovery on and off to compare.

## Quick start

Add the crate version matching your `egui` version to `Cargo.toml`, and register the plugin once during app setup (for example inside `eframe`'s `CreationContext` callback):

```toml
[dependencies]
# For egui 0.38 (use "0.37", "0.36", or "0.35" for older egui):
egui-focus-recovery = "0.38"

# Or pin a version-mirrored branch from git:
# egui-focus-recovery = { git = "https://github.com/Spodeian/egui-focus-recovery", branch = "egui-0.37" }
```

```rust
cc.egui_ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
```

To turn it off and on while the app runs, call `FocusRecoveryPlugin::set_enabled(&ctx, false)` (and `true`); `FocusRecoveryPlugin::is_enabled(&ctx)` reads it back.

## On the web, with egui-web-accesskit

[`egui-web-accesskit`](https://github.com/Spodeian/egui-web-accesskit) mirrors `egui`'s AccessKit tree, focus included, to the browser's DOM, so screen readers and the browser's own Tab order see the focus this plugin moves. Add both plugins:

```rust
cc.egui_ctx.add_plugin(egui_web_accesskit::WebAccessKitPlugin::new("the_canvas_id"));
cc.egui_ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
```

This needs `egui-web-accesskit` 0.38 (or 0.37.5+, 0.36.5+, 0.35.5+ on older lines): earlier versions ignore a focus change made in the same frame that the focused control is removed. `egui-web-accesskit`'s end-to-end tests run both plugins together in Chrome, Firefox and WebKit.

## How it works

At the start of each pass the plugin remembers the focused widget, per viewport (an immediate viewport runs its pass inside its parent's), and keeps a short history of them. At the end, if that widget is gone or disabled and focus has not moved elsewhere, it requests focus for the focusable widget after the last control before it that is still there. It finds the place that way, not by the next widget's id, because `egui`'s automatic ids shift after a widget that is added or removed, so the widgets after the lost one can come back with new ids.

When a control is also added ahead of the lost one in the same frame, widgets with automatic ids (such as buttons) shift too, and the plugin keeps the lost one's position if the layer has as many controls as before, else takes the first. Widgets with their own id (such as a `TextEdit` with an `id_salt`) keep their place.

The same shifting limits the history: if the layout outside a window changed while it was open, the control focus returns to can be a neighbour of the one used.

## Version compatibility

This repository mirrors `egui`'s minor version:

| `egui` | `egui-focus-recovery` | Branch      | Minimum Rust |
| ------ | --------------------- | ----------- | ------------ |
| `0.38` | `0.38`                | `main`      | 1.95         |
| `0.37` | `0.37`                | `egui-0.37` | 1.95         |
| `0.36` | `0.36`                | `egui-0.36` | 1.95         |
| `0.35` | `0.35`                | `egui-0.35` | 1.92         |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
