//! Keyboard focus around dialogs: it moves in when one opens and goes back to the opener after.

use eframe::egui::{Context, Id, Response};

#[derive(Default)]
pub struct Return {
    opener: Option<Id>,
    was_open: bool,
    /// Frames left before focus goes back. The page stays blocked for one frame after a modal.
    wait: u8,
}

impl Return {
    /// Call once at the start of each frame.
    pub fn track(&mut self, ctx: &Context, dialog_open: bool) {
        if dialog_open {
            self.wait = 0;
        } else if self.was_open {
            self.wait = 2;
            ctx.request_repaint();
        } else if self.wait > 0 {
            self.wait -= 1;
            ctx.request_repaint();
            if let (0, Some(id)) = (self.wait, self.opener) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        } else {
            self.opener = ctx.memory(|m| m.focused());
        }
        self.was_open = dialog_open;
    }
}

/// Focuses this control when it first appears, and leaves focus alone while it stays.
pub fn on_open(response: &Response) {
    let ctx = &response.ctx;
    let key = response.id.with("shown");
    let pass = ctx.cumulative_pass_nr();
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(key);
        d.insert_temp(key, pass);
        last
    });
    if last.is_none_or(|last| last + 2 < pass) {
        response.request_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Modal, RawInput, Ui};

    /// One frame: a button on the page and, if `dialog`, a modal with its own button.
    fn frame(ctx: &Context, state: &mut Return, dialog: bool) -> Id {
        let mut opener = Id::NULL;
        let mut output = ctx.run_ui(RawInput::default(), |ui: &mut Ui| {
            state.track(ui.ctx(), dialog);
            opener = ui.button("Report").id;
            if dialog {
                Modal::new(egui::Id::unique("test")).show(ui.ctx(), |ui| {
                    on_open(&ui.button("Close"));
                });
            }
        });
        output.textures_delta.clear();
        opener
    }

    #[test]
    fn focus_returns_to_the_opener_after_a_dialog() {
        let (ctx, mut state) = (Context::default(), Return::default());
        let opener = frame(&ctx, &mut state, false);
        ctx.memory_mut(|m| m.request_focus(opener));
        frame(&ctx, &mut state, false);
        for _ in 0..3 {
            frame(&ctx, &mut state, true);
        }
        let inside = ctx.memory(|m| m.focused());
        assert!(inside.is_some() && inside != Some(opener), "{inside:?}");
        for _ in 0..4 {
            frame(&ctx, &mut state, false);
        }
        assert_eq!(ctx.memory(|m| m.focused()), Some(opener));
    }
}
