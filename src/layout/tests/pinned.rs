use super::*;

fn monitors(layout: &Layout<TestWindow>) -> &[Monitor<TestWindow>] {
    let MonitorSet::Normal { monitors, .. } = &layout.monitor_set else {
        unreachable!()
    };
    monitors
}

fn pinned_pos(layout: &Layout<TestWindow>, id: usize) -> Point<f64, Logical> {
    layout
        .monitors()
        .find_map(|mon| {
            mon.pinned()
                .tiles_with_offsets()
                .find(|(tile, _)| *tile.window().id() == id)
                .map(|(_, pos)| pos)
        })
        .unwrap()
}

#[test]
fn pin_and_unpin_window() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::ToggleWindowPinned { id: None },
    ];

    let mut layout = check_ops(ops);
    assert!(layout.is_window_pinned(&2));
    assert!(!layout.is_window_pinned(&1));
    assert_eq!(layout.focus().map(|win| win.0.id), Some(2));
    assert!(!layout.active_workspace().unwrap().has_window(&2));

    check_ops_on_layout(&mut layout, [Op::ToggleWindowPinned { id: None }]);
    assert!(!layout.is_window_pinned(&2));
    assert_eq!(layout.focus().map(|win| win.0.id), Some(2));

    // Unpinning puts the window into the tiling layout.
    let ws = layout.active_workspace().unwrap();
    assert!(ws.has_window(&2));
    assert!(!ws.is_floating(&2));
}

#[test]
fn pinned_window_stays_across_workspace_switch_and_overview() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::ToggleWindowPinned { id: Some(2) },
        Op::Communicate(2),
        Op::CompleteAnimations,
    ];

    let mut layout = check_ops(ops);
    let pos = pinned_pos(&layout, 2);

    check_ops_on_layout(
        &mut layout,
        [
            Op::FocusWorkspaceDown,
            Op::CompleteAnimations,
            Op::ToggleOverview,
            Op::CompleteAnimations,
        ],
    );

    assert!(layout.is_window_pinned(&2));
    assert_eq!(pinned_pos(&layout, 2), pos);
    assert_eq!(monitors(&layout)[0].active_workspace_idx, 1);

    // Focus stays on the pinned window.
    assert_eq!(layout.focus().map(|win| win.0.id), Some(2));

    check_ops_on_layout(
        &mut layout,
        [
            Op::ToggleOverview,
            Op::FocusWorkspaceUp,
            Op::CompleteAnimations,
        ],
    );
    assert_eq!(pinned_pos(&layout, 2), pos);
    assert_eq!(layout.focus().map(|win| win.0.id), Some(2));

    // Focusing a workspace window moves the focus away from the pinned window.
    check_ops_on_layout(&mut layout, [Op::FocusWindow(1)]);
    assert_eq!(layout.focus().map(|win| win.0.id), Some(1));
    assert!(layout.is_window_pinned(&2));
}

#[test]
fn pinned_window_above_fullscreen() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::ToggleWindowPinned { id: Some(2) },
        Op::FullscreenWindow(1),
        Op::Communicate(1),
        Op::CompleteAnimations,
    ];

    let layout = check_ops(ops);
    let mon = &monitors(&layout)[0];
    assert!(mon.render_above_top_layer());
    assert!(layout.is_window_pinned(&2));

    // The pinned window is hit before the fullscreen window.
    let pos = pinned_pos(&layout, 2) + Point::from((5., 5.));
    let (win, _) = mon.window_under(pos).unwrap();
    assert_eq!(win.0.id, 2);
}

#[test]
fn fullscreen_unpins_window() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::ToggleWindowPinned { id: None },
        Op::FullscreenWindow(1),
    ];

    let layout = check_ops(ops);
    assert!(!layout.is_window_pinned(&1));
    assert!(layout.active_workspace().unwrap().has_window(&1));
}

#[test]
fn pinned_windows_move_to_remaining_output() {
    let ops = [
        Op::AddOutput(1),
        Op::AddOutput(2),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::ToggleWindowPinned { id: None },
        Op::RemoveOutput(1),
    ];

    let mut layout = check_ops(ops);
    assert!(layout.is_window_pinned(&1));
    assert_eq!(monitors(&layout).len(), 1);
    assert!(monitors(&layout)[0].has_pinned_window(&1));

    // Without outputs, the window is kept as floating, and pinned again once an output connects.
    check_ops_on_layout(&mut layout, [Op::RemoveOutput(2)]);
    assert!(!layout.is_window_pinned(&1));
    assert!(layout.has_window(&1));

    check_ops_on_layout(&mut layout, [Op::AddOutput(3)]);
    assert!(layout.is_window_pinned(&1));
    assert!(monitors(&layout)[0].has_pinned_window(&1));
}

#[test]
fn move_pinned_window_to_output() {
    let ops = [
        Op::AddOutput(1),
        Op::AddOutput(2),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::ToggleWindowPinned { id: None },
        Op::MoveWindowToOutput {
            window_id: None,
            output_id: 2,
            target_ws_idx: None,
        },
    ];

    let layout = check_ops(ops);
    assert!(monitors(&layout)[1].has_pinned_window(&1));
}

#[test]
fn move_pinned_window_to_workspace_unpins() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::ToggleWindowPinned { id: Some(2) },
        Op::MoveWindowToWorkspaceDown(true),
    ];

    let layout = check_ops(ops);
    assert!(!layout.is_window_pinned(&2));
    let (_, ws) = layout
        .find_workspace_by_id(monitors(&layout)[0].workspaces[1].id())
        .unwrap();
    assert!(ws.has_window(&2));
}

#[test]
fn floating_dialog_of_pinned_window_is_pinned() {
    let mut dialog = TestWindowParams::new(2);
    dialog.parent_id = Some(1);
    dialog.is_floating = true;

    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::ToggleWindowPinned { id: None },
        Op::AddWindowNextTo {
            params: dialog,
            next_to_id: 1,
        },
    ];

    let layout = check_ops(ops);
    assert!(layout.is_window_pinned(&2));
}

#[test]
fn open_pinned() {
    let mut params = TestWindowParams::new(1);
    params.is_pinned = true;

    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::AddWindow { params },
    ];

    let layout = check_ops(ops);
    assert!(layout.is_window_pinned(&1));
    assert_eq!(layout.focus().map(|win| win.0.id), Some(1));
}

#[test]
fn interactive_move_pinned_window() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::ToggleWindowPinned { id: None },
        Op::Communicate(1),
    ];

    let mut layout = check_ops(ops);
    let pos = pinned_pos(&layout, 1);

    check_ops_on_layout(
        &mut layout,
        [
            Op::InteractiveMoveBegin {
                window: 1,
                output_idx: 1,
                px: 0.,
                py: 0.,
            },
            Op::InteractiveMoveUpdate {
                window: 1,
                dx: 30.,
                dy: 20.,
                output_idx: 1,
                px: 0.,
                py: 0.,
            },
            Op::InteractiveMoveEnd { window: 1 },
        ],
    );

    assert!(layout.is_window_pinned(&1));
    assert_eq!(pinned_pos(&layout, 1), pos + Point::from((30., 20.)));
}

#[test]
fn dnd_hold_over_pinned_window() {
    let mut params = TestWindowParams::new(1);
    params.is_pinned = true;

    let ops = [
        Op::AddWindow { params },
        Op::AddOutput(3),
        Op::DndUpdate {
            output_idx: 3,
            px: 0.0,
            py: 14531.51637376043,
        },
        Op::AdvanceAnimations { msec_delta: -1000 },
        Op::AdvanceAnimations { msec_delta: 1000 },
    ];

    check_ops(ops);
}
