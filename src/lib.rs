//! An [`egui::Plugin`] that moves keyboard focus to the next control when `egui` removes or
//! disables the focused one.
//!
//! Without it, `egui` drops focus when the focused widget disappears (for example a "Dismiss"
//! button that hides itself) or is disabled (a "Submit" button that disables itself). Keyboard
//! and screen-reader users are then left with nothing focused, and Tab starts again from the
//! first control. With it, focus goes to the control that took the old one's place: the next
//! focusable widget in the same layer, else the one before it. When no control is left in that
//! layer, focus stays dropped, as in plain `egui`.
//!
//! The plugin only uses `egui`'s own focus, so it works on every platform: native, web, and with
//! AccessKit adapters, which report the new focus to screen readers.
//!
//! ```
//! let ctx = egui::Context::default();
//! ctx.add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
//! ```

use egui::{Context, Id, Ui, WidgetRect};

/// Moves keyboard focus to the next control when `egui` removes or disables the focused one.
///
/// See the [crate documentation](crate) for details.
#[derive(Debug, Default)]
pub struct FocusRecoveryPlugin {
    /// The widget that had focus when the pass began.
    focused_at_start: Option<Id>,
}

impl egui::Plugin for FocusRecoveryPlugin {
    fn debug_name(&self) -> &'static str {
        "egui_focus_recovery"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        // `egui` drops focus from a disabled widget while the pass draws it, so remember it now.
        self.focused_at_start = ui.ctx().memory(|mem| mem.focused());
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();
        if let Some(lost) = self.focused_at_start.take()
            && let Some(next) = replacement(ctx, lost)
        {
            ctx.memory_mut(|mem| mem.request_focus(next));
        }
    }
}

/// Whether `egui` lets a widget take keyboard focus (the same test as its own Tab order).
fn focusable(widget: &WidgetRect) -> bool {
    widget.enabled && widget.sense.is_focusable()
}

/// The control to focus instead of `lost`, when this pass removed or disabled it while it had
/// focus. `None` when focus left it on purpose, or no control is left in its layer.
fn replacement(ctx: &Context, lost: Id) -> Option<Id> {
    if ctx.memory(|mem| mem.focused()).is_some_and(|id| id != lost) {
        return None; // Focus moved to another widget during the pass.
    }
    ctx.viewport(|viewport| {
        let before = viewport.prev_pass.widgets.get(lost)?;
        if !focusable(before) {
            return None; // Focus was requested for a widget that had not been drawn yet.
        }
        if viewport.this_pass.widgets.get(lost).is_some_and(focusable) {
            return None; // Still there and enabled: focus was surrendered on purpose.
        }
        let layer = before.layer_id;
        let now: Vec<Id> = viewport
            .this_pass
            .widgets
            .get_layer(layer)
            .filter(|widget| focusable(widget))
            .map(|widget| widget.id)
            .collect();
        // A position, not the next widget's id: `egui`'s automatic ids shift when a widget
        // disappears, so the controls after the lost one come back with new ids.
        let position = viewport
            .prev_pass
            .widgets
            .get_layer(layer)
            .take_while(|widget| widget.id != lost)
            .filter(|widget| now.contains(&widget.id))
            .count();
        now.get(position).or(now.last()).copied()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, RawInput};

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
        let ctx = context();
        let ids = pass(&ctx, RawInput::default(), start);
        let id = ids.iter().find(|(label, _)| *label == target).unwrap().1;
        ctx.memory_mut(|mem| mem.request_focus(id));
        pass(&ctx, RawInput::default(), start);
        let ids = pass(&ctx, RawInput::default(), end);
        focused_label(&ctx, &ids)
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
}
