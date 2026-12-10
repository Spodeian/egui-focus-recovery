//! An [`egui::Plugin`] that moves keyboard focus to the next control when `egui` removes or
//! disables the focused one.
//!
//! Without it, `egui` drops focus when the focused widget disappears (for example a "Dismiss"
//! button that hides itself) or is disabled (a "Submit" button that disables itself). Keyboard
//! and screen-reader users are then left with nothing focused, and Tab starts again from the
//! first control. With it, focus goes to the control that took the old one's place: the next
//! focusable widget in the same layer, else the one before it (the one before it first when the
//! user pressed Shift+Tab, Up or Left in that frame). When no control is left in that layer, or
//! a modal covers it, focus stays dropped, as in plain `egui`.
//!
//! The plugin only uses `egui`'s own focus, so it works on every platform: native, web, and with
//! AccessKit adapters, which report the new focus to screen readers.
//!
//! ```
//! let ctx = egui::Context::default();
//! ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
//! ```
//!
//! # Version compatibility
//!
//! This crate mirrors `egui`'s minor version: `egui-focus-recovery` `0.38` works with `egui` `0.38`.
//!
//! # On the web
//!
//! [`egui-web-accesskit`](https://docs.rs/egui-web-accesskit/0.38) mirrors `egui`'s AccessKit tree to
//! the browser's DOM, so screen readers and the browser's Tab order follow the focus this plugin
//! moves.

#![warn(missing_docs)]

use egui::{Context, Event, FocusDirection, Id, Key, Ui, ViewportIdMap, WidgetRect};

/// Moves keyboard focus to the next control when `egui` removes or disables the focused one.
///
/// See the [crate documentation](crate) for details.
#[derive(Debug)]
pub struct FocusRecoveryPlugin {
    /// Whether focus is recovered. Switched at run time by [`FocusRecoveryPlugin::set_enabled`].
    enabled: bool,
    /// The widget that had focus when each viewport's pass began. Keyed by viewport because an
    /// immediate viewport runs its whole pass inside its parent's.
    focused_at_start: ViewportIdMap<Id>,
}

impl Default for FocusRecoveryPlugin {
    fn default() -> Self {
        Self {
            enabled: true,
            focused_at_start: ViewportIdMap::default(),
        }
    }
}

impl FocusRecoveryPlugin {
    /// Turns focus recovery on or off while the app runs (it starts on). Returns `false` when
    /// the plugin was never added to `ctx`. Useful for a settings toggle or a demo that
    /// compares `egui`'s own behaviour with this plugin's.
    pub fn set_enabled(ctx: &Context, enabled: bool) -> bool {
        ctx.with_plugin(|plugin: &mut Self| {
            plugin.enabled = enabled;
            if !enabled {
                plugin.focused_at_start.clear();
            }
        })
        .is_some()
    }

    /// Whether focus recovery is on. `false` when the plugin was never added to `ctx`.
    pub fn is_enabled(ctx: &Context) -> bool {
        ctx.with_plugin(|plugin: &mut Self| plugin.enabled)
            .unwrap_or(false)
    }
}

impl egui::Plugin for FocusRecoveryPlugin {
    fn debug_name(&self) -> &'static str {
        "egui_focus_recovery"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        // `egui` drops focus from a disabled widget while the pass draws it, so remember it now.
        if !self.enabled {
            return;
        }
        let ctx = ui.ctx();
        match ctx.memory(|mem| mem.focused()) {
            Some(id) => self.focused_at_start.insert(ctx.viewport_id(), id),
            None => self.focused_at_start.remove(&ctx.viewport_id()),
        };
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();
        if let Some(lost) = self.focused_at_start.remove(&ctx.viewport_id())
            && let Some(next) = replacement(ctx, lost)
        {
            ctx.memory_mut(|mem| {
                mem.request_focus(next);
                // An arrow key pressed this pass would move on from `next`: it already lands
                // where that key was heading.
                mem.move_focus(FocusDirection::None);
            });
        }
    }
}

/// Whether `egui` lets a widget take keyboard focus (the same test as its own Tab order, apart
/// from the layer test that [`replacement`] makes once for the whole layer).
fn focusable(widget: &WidgetRect) -> bool {
    widget.enabled && widget.sense.is_focusable()
}

/// Whether the last focus-moving key this pass went backwards (Shift+Tab, Up or Left), the same
/// keys `egui` reads.
///
/// Known limitation: this ignores the lost widget's event filter (`egui` keeps it private), so an arrow key a
/// vanished text field would have kept still picks the neighbour on that side.
fn moving_back(ctx: &Context) -> bool {
    ctx.input(|input| {
        let mut back = false;
        for event in &input.events {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                match key {
                    Key::Tab if modifiers.shift_only() => back = true,
                    Key::ArrowUp | Key::ArrowLeft if !modifiers.any() => back = true,
                    Key::Tab | Key::ArrowDown | Key::ArrowRight if !modifiers.any() => back = false,
                    _ => {}
                }
            }
        }
        back
    })
}

/// The control to focus instead of `lost`, when this pass removed or disabled it while it had
/// focus: the next focusable widget in its layer (the one before when the user was moving focus
/// backwards), else the nearest one left. `None` when focus left it on purpose, or no control is
/// left in its layer.
fn replacement(ctx: &Context, lost: Id) -> Option<Id> {
    if ctx.memory(|mem| mem.focused()).is_some_and(|id| id != lost) {
        return None; // Focus moved to another widget during the pass.
    }
    // `None` when focus was requested for a widget that had not been drawn yet.
    let layer = ctx.viewport(|viewport| {
        let before = viewport.prev_pass.widgets.get(lost)?;
        focusable(before).then_some(before.layer_id)
    })?;
    if !ctx.memory(|mem| mem.allows_interaction(layer)) {
        return None; // A modal now covers the layer, so none of its controls can take focus.
    }
    let back = moving_back(ctx);
    ctx.viewport(|viewport| {
        if viewport.this_pass.widgets.get(lost).is_some_and(focusable) {
            return None; // Still there and enabled: focus was surrendered on purpose.
        }
        let now: Vec<Id> = viewport
            .this_pass
            .widgets
            .get_layer(layer)
            .filter(|widget| focusable(widget))
            .map(|widget| widget.id)
            .collect();
        // Find the place by the last control before the lost one that is still there. Automatic
        // ids shift after a widget that is added or removed, so the controls after the lost one
        // may come back with new ids, while those before it keep theirs unless one was added
        // ahead of them (then only widgets with their own id, like text fields, still match).
        let anchor = viewport
            .prev_pass
            .widgets
            .get_layer(layer)
            .take_while(|widget| widget.id != lost)
            .filter_map(|widget| now.iter().position(|&id| id == widget.id))
            .last();
        let index = match anchor {
            Some(anchor) if back => anchor,
            Some(anchor) => (anchor + 1).min(now.len() - 1),
            None => 0,
        };
        now.get(index).copied()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::RawInput;

    /// One control: its label, whether it is drawn, and whether it is enabled.
    type Control = (&'static str, bool, bool);

    fn context() -> Context {
        let ctx = Context::default();
        ctx.add_plugin(FocusRecoveryPlugin::default());
        ctx
    }

    /// Draws each shown control with a stable id, so removing one does not shift the others'
    /// automatic ids (which would hand the lost id, and with it focus, to the next control).
    fn draw(ui: &mut Ui, controls: &[Control], ids: &mut Vec<(&'static str, Id)>) {
        for &(label, shown, enabled) in controls {
            if shown {
                let button = ui.push_id(label, |ui| {
                    ui.add_enabled(enabled, egui::Button::new(label))
                });
                ids.push((label, button.inner.id));
            }
        }
    }

    /// Runs one pass with `controls` in the background layer and returns each drawn label's id.
    fn pass(ctx: &Context, input: RawInput, controls: &[Control]) -> Vec<(&'static str, Id)> {
        let mut ids = Vec::new();
        ctx.run_ui(input, |ui| draw(ui, controls, &mut ids))
            .drop_without_applying_deltas();
        ids
    }

    fn focused_label(ctx: &Context, ids: &[(&'static str, Id)]) -> Option<&'static str> {
        let focused = ctx.memory(|mem| mem.focused())?;
        Some(
            ids.iter()
                .find(|(_, id)| *id == focused)
                .map_or("?", |(label, _)| label),
        )
    }

    /// Draws `start`, focuses `target`, draws `start` again so the focus settles, then draws
    /// `end` and returns the label that has focus afterwards.
    fn focus_after(start: &[Control], target: &str, end: &[Control]) -> Option<&'static str> {
        focus_after_keys(start, target, end, &[])
    }

    /// [`focus_after`], with `keys` pressed in the pass that draws `end`.
    fn focus_after_keys(
        start: &[Control],
        target: &str,
        end: &[Control],
        keys: &[(Key, egui::Modifiers)],
    ) -> Option<&'static str> {
        let ctx = context();
        let ids = pass(&ctx, RawInput::default(), start);
        let id = ids.iter().find(|(label, _)| *label == target).unwrap().1;
        ctx.memory_mut(|mem| mem.request_focus(id));
        pass(&ctx, RawInput::default(), start);
        let ids = pass(&ctx, keys_input(keys), end);
        focused_label(&ctx, &ids)
    }

    fn keys_input(keys: &[(Key, egui::Modifiers)]) -> RawInput {
        RawInput {
            events: keys
                .iter()
                .map(|&(key, modifiers)| Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                })
                .collect(),
            ..Default::default()
        }
    }

    const NONE: egui::Modifiers = egui::Modifiers::NONE;
    const SHIFT: egui::Modifiers = egui::Modifiers::SHIFT;

    /// "Before", "Dismiss", "After" and "Last", and the same with "Dismiss" removed.
    const DISMISS: [Control; 4] = [
        ("Before", true, true),
        ("Dismiss", true, true),
        ("After", true, true),
        ("Last", true, true),
    ];
    const DISMISSED: [Control; 4] = [
        ("Before", true, true),
        ("Dismiss", false, true),
        ("After", true, true),
        ("Last", true, true),
    ];

    #[test]
    fn can_be_switched_off_and_on_at_run_time() {
        let ctx = context();
        assert!(FocusRecoveryPlugin::is_enabled(&ctx));
        let ids = pass(&ctx, RawInput::default(), &DISMISS);
        let id = ids.iter().find(|(label, _)| *label == "Dismiss").unwrap().1;
        ctx.memory_mut(|mem| mem.request_focus(id));
        pass(&ctx, RawInput::default(), &DISMISS);

        assert!(FocusRecoveryPlugin::set_enabled(&ctx, false));
        assert!(!FocusRecoveryPlugin::is_enabled(&ctx));
        let ids = pass(&ctx, RawInput::default(), &DISMISSED);
        assert_eq!(focused_label(&ctx, &ids), None, "plain egui drops focus");

        FocusRecoveryPlugin::set_enabled(&ctx, true);
        let ids = pass(&ctx, RawInput::default(), &DISMISS);
        let id = ids.iter().find(|(label, _)| *label == "Dismiss").unwrap().1;
        ctx.memory_mut(|mem| mem.request_focus(id));
        pass(&ctx, RawInput::default(), &DISMISS);
        let ids = pass(&ctx, RawInput::default(), &DISMISSED);
        assert_eq!(focused_label(&ctx, &ids), Some("After"));
    }

    #[test]
    fn switching_a_missing_plugin_reports_false() {
        let ctx = Context::default();
        assert!(!FocusRecoveryPlugin::set_enabled(&ctx, false));
        assert!(!FocusRecoveryPlugin::is_enabled(&ctx));
    }

    #[test]
    fn tab_as_the_control_vanishes_goes_to_the_next() {
        let keys = [(Key::Tab, NONE)];
        let focus = focus_after_keys(&DISMISS, "Dismiss", &DISMISSED, &keys);
        assert_eq!(focus, Some("After"));
    }

    #[test]
    fn shift_tab_as_the_control_vanishes_goes_to_the_one_before() {
        let keys = [(Key::Tab, SHIFT)];
        let focus = focus_after_keys(&DISMISS, "Dismiss", &DISMISSED, &keys);
        assert_eq!(focus, Some("Before"));
    }

    #[test]
    fn arrow_keys_as_the_control_vanishes_go_one_step() {
        // `egui` moves focus by arrow key after the plugin runs: it must not move on again.
        let down = focus_after_keys(&DISMISS, "Dismiss", &DISMISSED, &[(Key::ArrowDown, NONE)]);
        assert_eq!(down, Some("After"));
        let up = focus_after_keys(&DISMISS, "Dismiss", &DISMISSED, &[(Key::ArrowUp, NONE)]);
        assert_eq!(up, Some("Before"));
    }

    #[test]
    fn the_last_navigation_key_wins() {
        let keys = [(Key::Tab, SHIFT), (Key::Tab, NONE)];
        let focus = focus_after_keys(&DISMISS, "Dismiss", &DISMISSED, &keys);
        assert_eq!(focus, Some("After"));
    }

    #[test]
    fn a_control_added_before_does_not_shift_the_choice() {
        // Text fields with their own id salt keep their ids when a control is added before them.
        let ctx = context();
        let run = |labels: &[&'static str]| {
            let mut ids = Vec::new();
            ctx.run_ui(RawInput::default(), |ui| {
                for &label in labels {
                    let mut text = String::new();
                    let field = egui::TextEdit::singleline(&mut text).id_salt(label);
                    ids.push((label, ui.add(field).id));
                }
            })
            .drop_without_applying_deltas();
            ids
        };
        let ids = run(&["Name", "Submit", "Cancel"]);
        ctx.memory_mut(|mem| mem.request_focus(ids[1].1));
        run(&["Name", "Submit", "Cancel"]);
        let ids = run(&["New", "Name", "Cancel"]);
        assert_eq!(focused_label(&ctx, &ids), Some("Cancel"));
    }

    #[test]
    fn focus_is_recovered_while_an_immediate_viewport_is_shown() {
        // A backend's renderer runs the child viewport's whole pass inside the parent's.
        Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
            let mut input = RawInput {
                viewport_id: viewport.ids.this,
                ..Default::default()
            };
            input
                .viewports
                .insert(viewport.ids.this, Default::default());
            ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui))
                .drop_without_applying_deltas();
        });
        let ctx = context();
        ctx.set_embed_viewports(false);
        let run = |controls: &[Control]| {
            let mut ids = Vec::new();
            ctx.run_ui(RawInput::default(), |ui| {
                draw(ui, controls, &mut ids);
                ui.ctx().show_viewport_immediate(
                    egui::ViewportId::from_hash_of("child"),
                    egui::ViewportBuilder::default(),
                    |ui, _| ui.label("child"),
                );
            })
            .drop_without_applying_deltas();
            ids
        };
        let ids = run(&DISMISS);
        ctx.memory_mut(|mem| mem.request_focus(ids[1].1));
        run(&DISMISS);
        let ids = run(&DISMISSED);
        assert_eq!(focused_label(&ctx, &ids), Some("After"));
    }

    #[test]
    fn focus_does_not_go_behind_a_modal() {
        let ctx = context();
        let run = |controls: &[Control]| {
            let mut ids = Vec::new();
            ctx.run_ui(RawInput::default(), |ui| {
                draw(ui, controls, &mut ids);
                egui::Modal::new(Id::unique("modal")).show(ui.ctx(), |ui| ui.label("Confirm"));
            })
            .drop_without_applying_deltas();
            ids
        };
        let ids = pass(&ctx, RawInput::default(), &DISMISS);
        ctx.memory_mut(|mem| mem.request_focus(ids[1].1));
        pass(&ctx, RawInput::default(), &DISMISS);
        run(&DISMISS); // The modal opens over the focused control.
        let ids = run(&DISMISSED);
        assert_eq!(focused_label(&ctx, &ids), None);
    }

    #[test]
    fn removed_control_passes_focus_to_the_next() {
        let start = [
            ("Before", true, true),
            ("Dismiss", true, true),
            ("After", true, true),
        ];
        let end = [
            ("Before", true, true),
            ("Dismiss", false, true),
            ("After", true, true),
        ];
        assert_eq!(focus_after(&start, "Dismiss", &end), Some("After"));
    }

    #[test]
    fn removed_control_passes_focus_to_the_next_when_later_ids_shift() {
        // A control in its own id scope, followed by controls with automatic ids: removing the
        // scope shifts their ids, so the next control comes back as a new widget.
        let draw = |ui: &mut Ui, show: bool, ids: &mut Vec<(&'static str, Id)>| {
            if show {
                ids.push((
                    "Dismiss",
                    ui.push_id("dismiss", |ui| ui.button("Dismiss")).inner.id,
                ));
            }
            ids.push(("After", ui.button("After").id));
            ids.push(("Last", ui.button("Last").id));
        };
        let ctx = context();
        let run = |show: bool| {
            let mut ids = Vec::new();
            ctx.run_ui(RawInput::default(), |ui| draw(ui, show, &mut ids))
                .drop_without_applying_deltas();
            ids
        };
        let ids = run(true);
        ctx.memory_mut(|mem| mem.request_focus(ids[0].1));
        let before = run(true);
        let after = run(false);
        assert_ne!(
            before[1].1, after[0].1,
            "the test needs \"After\" to change id"
        );
        assert_eq!(focused_label(&ctx, &after), Some("After"));
    }

    #[test]
    fn removed_last_control_passes_focus_to_the_one_before() {
        let start = [("Before", true, true), ("Last", true, true)];
        let end = [("Before", true, true), ("Last", false, true)];
        assert_eq!(focus_after(&start, "Last", &end), Some("Before"));
    }

    #[test]
    fn disabled_control_passes_focus_to_the_next() {
        let start = [
            ("Before", true, true),
            ("Submit", true, true),
            ("After", true, true),
        ];
        let end = [
            ("Before", true, true),
            ("Submit", true, false),
            ("After", true, true),
        ];
        assert_eq!(focus_after(&start, "Submit", &end), Some("After"));
    }

    #[test]
    fn removed_and_disabled_neighbours_are_skipped() {
        let start = [
            ("A", true, true),
            ("B", true, true),
            ("C", true, true),
            ("D", true, true),
            ("E", true, true),
        ];
        let end = [
            ("A", false, true),
            ("B", false, true),
            ("C", true, false),
            ("D", true, true),
            ("E", true, true),
        ];
        assert_eq!(focus_after(&start, "B", &end), Some("D"));
    }

    #[test]
    fn focus_stays_dropped_when_no_control_is_left() {
        let start = [("Only", true, true)];
        let end = [("Only", false, true)];
        assert_eq!(focus_after(&start, "Only", &end), None);
    }

    #[test]
    fn escape_still_clears_focus() {
        let ctx = context();
        let controls = [("A", true, true), ("B", true, true)];
        let ids = pass(&ctx, RawInput::default(), &controls);
        ctx.memory_mut(|mem| mem.request_focus(ids[0].1));
        pass(&ctx, RawInput::default(), &controls);
        let escape = RawInput {
            events: vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        };
        pass(&ctx, escape, &controls);
        assert_eq!(ctx.memory(|mem| mem.focused()), None);
    }

    #[test]
    fn surrendered_focus_is_not_moved() {
        let ctx = context();
        let controls = [("A", true, true), ("B", true, true)];
        let ids = pass(&ctx, RawInput::default(), &controls);
        ctx.memory_mut(|mem| mem.request_focus(ids[0].1));
        pass(&ctx, RawInput::default(), &controls);
        ctx.run_ui(RawInput::default(), |ui| {
            let mut drawn = Vec::new();
            draw(ui, &controls, &mut drawn);
            ui.memory_mut(|mem| mem.surrender_focus(drawn[0].1));
        })
        .drop_without_applying_deltas();
        assert_eq!(ctx.memory(|mem| mem.focused()), None);
    }

    #[test]
    fn focus_on_a_widget_that_was_never_drawn_is_not_moved() {
        let ctx = context();
        let controls = [("A", true, true)];
        pass(&ctx, RawInput::default(), &controls);
        ctx.memory_mut(|mem| mem.request_focus(Id::unique("never drawn")));
        pass(&ctx, RawInput::default(), &controls);
        // `egui` drops it; the plugin must not hand it to "A".
        assert_eq!(ctx.memory(|mem| mem.focused()), None);
    }

    #[test]
    fn focus_stays_in_the_lost_control_s_layer() {
        let ctx = context();
        let run = |ctx: &Context, show_b: bool| {
            let mut ids = Vec::new();
            ctx.run_ui(RawInput::default(), |ui| {
                draw(ui, &[("Background", true, true)], &mut ids);
                egui::Window::new("Window").show(ui.ctx(), |ui| {
                    draw(ui, &[("A", true, true), ("B", show_b, true)], &mut ids);
                });
            })
            .drop_without_applying_deltas();
            ids
        };
        let ids = run(&ctx, true);
        let b = ids.iter().find(|(label, _)| *label == "B").unwrap().1;
        ctx.memory_mut(|mem| mem.request_focus(b));
        run(&ctx, true);
        let ids = run(&ctx, false);
        assert_eq!(focused_label(&ctx, &ids), Some("A"));
    }

    #[test]
    fn accesskit_reports_the_new_focus() {
        let ctx = context();
        ctx.enable_accesskit();
        let start = [("Dismiss", true, true), ("After", true, true)];
        let ids = pass(&ctx, RawInput::default(), &start);
        ctx.memory_mut(|mem| mem.request_focus(ids[0].1));
        pass(&ctx, RawInput::default(), &start);
        let mut after = None;
        let output = ctx.run_ui(RawInput::default(), |ui| {
            let mut drawn = Vec::new();
            draw(
                ui,
                &[("Dismiss", false, true), ("After", true, true)],
                &mut drawn,
            );
            after = Some(drawn[0].1);
        });
        let focus = output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .focus;
        output.drop_without_applying_deltas();
        assert_eq!(focus, after.unwrap().accesskit_id());
    }

    #[test]
    fn recovers_focus_when_embedded_view_disappears() {
        let ctx = context();
        let embedded_id = Id::unique("embedded");
        let run = |show_embedded: bool| {
            let mut ids = Vec::new();
            let mut embedded_resp_id = None;
            ctx.run_ui(RawInput::default(), |ui| {
                draw(ui, &[("Before", true, true)], &mut ids);
                if show_embedded {
                    let resp =
                        ui.add(egui::EmbeddedView::new(embedded_id).size(egui::vec2(100.0, 40.0)));
                    embedded_resp_id = Some(resp.id);
                }
                draw(ui, &[("After", true, true)], &mut ids);
            })
            .drop_without_applying_deltas();
            (ids, embedded_resp_id)
        };

        let (_, embedded) = run(true);
        ctx.memory_mut(|mem| mem.request_focus(embedded.unwrap()));
        run(true);

        let (ids, _) = run(false);
        assert_eq!(focused_label(&ctx, &ids), Some("After"));
    }

    #[test]
    fn preserves_focused_via_on_shift_tab_and_reports_none_on_recovery() {
        let ctx = context();
        let controls = [("A", true, true), ("B", true, true)];
        let ids = pass(&ctx, RawInput::default(), &controls);
        ctx.memory_mut(|mem| mem.request_focus(ids[1].1));
        pass(&ctx, RawInput::default(), &controls);

        // Shift+Tab onto an earlier control defers focus via `FocusDirection::Previous` to next pass.
        pass(&ctx, keys_input(&[(Key::Tab, SHIFT)]), &controls);
        let mut via_inside_pass = None;
        ctx.run_ui(RawInput::default(), |ui| {
            let mut drawn = Vec::new();
            draw(ui, &controls, &mut drawn);
            via_inside_pass = ui.memory(|mem| mem.focused_via());
        })
        .drop_without_applying_deltas();
        assert_eq!(focused_label(&ctx, &ids), Some("A"));
        assert_eq!(via_inside_pass, Some(FocusDirection::Previous));

        // Disappearing focused control recovers focus via `request_focus`, so `focused_via` is `None`.
        let after = pass(
            &ctx,
            RawInput::default(),
            &[("A", false, true), ("B", true, true)],
        );
        assert_eq!(focused_label(&ctx, &after), Some("B"));
        assert_eq!(
            ctx.memory(|mem| mem.focused_via()),
            Some(FocusDirection::None)
        );
    }
}
