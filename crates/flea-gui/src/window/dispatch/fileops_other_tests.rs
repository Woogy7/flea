//! In the Commander preset, F5 and F6 open Copy To and Move To on a fresh snapshot, aimed at the other pane in Dual.
use super::fileops_tests::wire;
use super::menus_tests::{home, settle};
use super::test_shell::{asked_on, land, land_on, open_with};
use crate::{g2::file_ops::model::Dialog, state::Shell};
use gpui::{Entity, TestAppContext, VisualTestContext};

// A Commander Dual launch selecting notes.txt on the left, both panes listed.
fn dual(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open_with(
        cx,
        r#""keys":"commander","view":"dual""#,
        Some("/files/notes.txt"),
    );
    land(&shell, cx, "/files", home(), 1);
    let right = asked_on(&shell, cx, 1);
    land_on(&shell, cx, 1, &right, home(), 4, 1);
    settle(cx);
    (shell, cx)
}

// The card side 0 shows: its snapshot id, whether it moves, and the folder it names.
fn card(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<(u64, bool, String)> {
    let view = shell.read_with(cx, |shell, _| shell.operation_view(0))?;
    view.read_with(cx, |view, _| match &view.model.dialog {
        Some(Dialog::CopyTo {
            menu, moving, path, ..
        }) => Some((*menu, *moving, path.clone())),
        _ => None,
    })
}

fn snapshot_id(sent: &[String]) -> u64 {
    let line = sent
        .iter()
        .find(|line| flea::json::field_str(line, "op").as_deref() == Some("snapshot"))
        .unwrap_or_else(|| panic!("a snapshot request: {sent:?}"));
    assert_eq!(
        flea::json::field_usize_array(line, "rows"),
        [2],
        "the selected row: {line}"
    );
    flea::json::field_usize(line, "id").expect("a snapshot id") as u64
}

fn press(key: &str, moving: bool, cx: &mut TestAppContext) {
    let (shell, cx) = dual(cx);
    let mut sent = wire(&shell, cx);
    // The fixture lists one folder in both panes; naming the right one apart tells the two sides apart.
    let other = "/elsewhere".to_string();
    shell.update(cx, |shell, _| {
        assert_eq!(shell.focus_side, 0);
        shell.panes[1].as_mut().unwrap().path = other.clone();
    });
    cx.simulate_keystrokes(key);
    settle(cx);
    let id = snapshot_id(&sent());
    assert_eq!(
        card(&shell, cx),
        Some((id, moving, other)),
        "{key} opens the card on its snapshot, aimed at the other pane"
    );
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}

#[gpui::test]
fn f5_copies_to_the_other_pane(cx: &mut TestAppContext) {
    press("f5", false, cx);
}

#[gpui::test]
fn f6_moves_to_the_other_pane(cx: &mut TestAppContext) {
    press("f6", true, cx);
}

// Outside Dual there is no other pane, so the card names the current folder, as the menu row does.
#[gpui::test]
fn f5_outside_dual_names_the_current_folder(cx: &mut TestAppContext) {
    let (shell, cx) = open_with(
        cx,
        r#""keys":"commander","view":"list""#,
        Some("/files/notes.txt"),
    );
    land(&shell, cx, "/files", home(), 1);
    settle(cx);
    let mut sent = wire(&shell, cx);
    cx.simulate_keystrokes("f5");
    settle(cx);
    let id = snapshot_id(&sent());
    assert_eq!(card(&shell, cx), Some((id, false, "/files".into())));
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}

// The dual launch with the right pane moved on to /elsewhere, so the two panes show different folders.
fn apart(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = dual(cx);
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            let step = crate::window::navigate::Step::Open("/elsewhere".into());
            assert_eq!(shell.step(1, step, window, cx), Ok(true));
        });
    });
    land_on(&shell, cx, 1, "/elsewhere", home(), home().len(), 2);
    settle(cx);
    assert_eq!(asked_on(&shell, cx, 1), "/elsewhere");
    (shell, cx)
}

fn follow(key: &str, from: usize, cx: &mut TestAppContext) {
    let (shell, cx) = apart(cx);
    shell.update(cx, |shell, _| shell.focus_side = from);
    let here = asked_on(&shell, cx, from);
    cx.simulate_keystrokes(key);
    settle(cx);
    assert_eq!(
        asked_on(&shell, cx, 1 - from),
        here,
        "{key} on side {from} points the other pane at its folder"
    );
    assert_eq!(asked_on(&shell, cx, from), here, "the focused pane stays");
    shell.read_with(cx, |shell, _| assert_eq!(shell.focus_side, from));
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}

#[gpui::test]
fn ctrl_right_points_the_right_pane_at_the_left_folder(cx: &mut TestAppContext) {
    follow("ctrl-right", 0, cx);
}

#[gpui::test]
fn ctrl_left_points_the_left_pane_at_the_right_folder(cx: &mut TestAppContext) {
    follow("ctrl-left", 1, cx);
}

// Outside Dual, Commander's Ctrl+Right sends what Default's open in place sends.
#[gpui::test]
fn ctrl_right_outside_dual_keeps_open_in_place(cx: &mut TestAppContext) {
    let mut lines = Vec::new();
    for keys in ["default", "commander"] {
        let (shell, cx) = super::test_shell::open_root(cx, keys);
        land(&shell, cx, "/files", vec![super::test_shell::row("A", true)], 1);
        super::test_shell::sent();
        cx.simulate_keystrokes("ctrl-right");
        settle(cx);
        lines.push(super::test_shell::sent());
        shell.update(cx, |shell, _| shell.stop_for_app_quit());
    }
    assert!(!lines[0].is_empty(), "open in place asks for the folder's rows");
    assert_eq!(lines[0], lines[1]);
}
