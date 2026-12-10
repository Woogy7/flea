//! In the Commander preset, Alt+Left and Alt+Right move focus to the left or right list of the dual pane.
use super::menus_tests::{home, settle};
use super::test_shell::{asked_on, land, land_on, open_root, open_with};
use crate::{state::Shell, window::startup::View};
use gpui::{Entity, TestAppContext, VisualTestContext};

// A Commander Dual launch, both panes listed, the left one focused.
fn dual(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open_with(cx, r#""keys":"commander","view":"dual""#, None);
    land(&shell, cx, "/files", home(), 1);
    let right = asked_on(&shell, cx, 1);
    land_on(&shell, cx, 1, &right, home(), 4, 1);
    settle(cx);
    (shell, cx)
}

// The side holding focus, and whether that focus sits in a list rather than the rail or the chrome.
fn focused(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (usize, &'static str) {
    cx.update(|window, cx| {
        let shell = shell.read(cx);
        (shell.focus_side, shell.focus_view(window, cx))
    })
}

#[gpui::test]
fn alt_right_and_alt_left_switch_between_the_panes(cx: &mut TestAppContext) {
    let (shell, cx) = dual(cx);
    assert_eq!(focused(&shell, cx), (0, "list"));
    cx.simulate_keystrokes("alt-right");
    settle(cx);
    assert_eq!(
        focused(&shell, cx),
        (1, "list"),
        "alt-right lands on the right list"
    );
    cx.simulate_keystrokes("alt-left");
    settle(cx);
    assert_eq!(
        focused(&shell, cx),
        (0, "list"),
        "alt-left comes back to the left list"
    );
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}

#[gpui::test]
fn alt_toward_the_focused_side_stays_put(cx: &mut TestAppContext) {
    let (shell, cx) = dual(cx);
    cx.simulate_keystrokes("alt-left");
    settle(cx);
    assert_eq!(focused(&shell, cx), (0, "list"));
    cx.simulate_keystrokes("alt-right alt-right");
    settle(cx);
    assert_eq!(focused(&shell, cx), (1, "list"));
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}

// Outside Dual there is no other list, so the keys change nothing.
#[gpui::test]
fn alt_arrows_outside_dual_do_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open_root(cx, "commander");
    land(
        &shell,
        cx,
        "/files",
        vec![super::test_shell::row("A", true)],
        1,
    );
    cx.simulate_keystrokes("alt-right");
    settle(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.view, View::List);
        assert_eq!(shell.focus_side, 0);
    });
    shell.update(cx, |shell, _| shell.stop_for_app_quit());
}
