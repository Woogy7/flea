//! F5 and F6: Copy To and Move To from the keyboard, aimed at the other pane in the dual view.
use crate::{state::Shell, window::startup::View};
use gpui::{Context, Window};

impl Shell {
    /// The folder the other pane shows, while the dual view draws both.
    pub(super) fn other_pane_path(&self, side: usize) -> Option<String> {
        if self.view != View::Dual || side > 1 {
            return None;
        }
        self.panes[1 - side]
            .as_ref()
            .map(|host| host.path.clone())
            .filter(|path| !path.is_empty())
    }

    // The marked rows, or the cursor, are captured on a snapshot of their own as a menu row's are,
    // and the Copy To card opens on it with the other pane's folder, so Enter confirms.
    pub(super) fn fileops_to_other(
        &mut self,
        side: usize,
        moving: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = self.panes[side].as_ref() else {
            return;
        };
        if host.backend.is_none() {
            return;
        }
        let (listing, rows) = match self.fileops_targets(side) {
            Ok(targets) => targets,
            Err(text) => return self.fileops_say(side, &text, false, cx),
        };
        let cursor = host.pane.cursor;
        let dest = self
            .other_pane_path(side)
            .unwrap_or_else(|| host.path.clone());
        self.menu.sequence += 1;
        let id = self.menu.sequence;
        let rows = rows
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let line = format!(
            r#"{{"c":"menuaction","op":"snapshot","id":{id},"listing":{listing},"rows":[{rows}],"cursor":{cursor}}}"#
        );
        self.fileops_send(side, line, cx);
        let Some(view) = self.operation_overlay(side, window, cx) else {
            return;
        };
        view.update(cx, |overlay, cx| {
            overlay.model.held_listing = listing as u64;
            overlay.copy_to(id, moving, &dest, cx);
        });
        self.show_operation(&view, cx);
        self.flush_operations(side, cx);
    }
}
