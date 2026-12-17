### Overview

<sup>Since: 25.01</sup>

Floating windows in niri always show on top of the tiled windows.
The floating layout does not scroll.
Each workspace/monitor has its own floating layout, just like each workspace/monitor has its own tiling layout.

New windows will automatically float if they have a parent (e.g. dialogs) or if they are fixed size (e.g. splash screens).
To change a window between floating and tiling, you can use the `toggle-window-floating` bind or right click while dragging/moving the window.
You can also use the `open-floating true/false` window rule to either force a window to open as floating, or to disable the automatic floating logic.

Use `switch-focus-between-floating-and-tiling` to switch the focus between the two layouts.
When focused on the floating layout, binds (like `focus-column-right`) will operate on the floating window.

You can precisely position a floating window with a command like `niri msg action move-floating-window -x 100 -y 200`.

### Pinned windows

<sup>Since: next release</sup>

Floating windows can also be *pinned*.
Pinned windows live in a separate layer on each monitor which is drawn above all workspaces, including fullscreen windows and the overview.
They are only drawn below the layer-shell `overlay` layer (e.g. notifications and on-screen displays), and above the `top` layer (e.g. bars).
Pinned windows keep their position on screen when you switch workspaces or open and close the overview.

Use the `toggle-window-pinned` bind to pin or unpin a window, or the `open-pinned true` window rule to open a window pinned.
Unpinning a window moves it into the tiling layout of the active workspace.

```kdl
binds {
    Mod+P { toggle-window-pinned; }
}
```

A focused pinned window keeps the focus when you switch workspaces or open the overview.
Focus a window on the workspace (for example, by clicking it, or with `focus-tiling` or `focus-floating`) to move the focus back.
While a pinned window is focused, binds like `focus-column-right` and `move-column-left` operate on the pinned windows, the same way they do for floating windows.

Some actions unpin the window:

- making the window fullscreen or maximized,
- moving the window to a workspace (for example, with `move-window-to-workspace-down`),
- `toggle-window-floating`, since pinned windows are always floating.

Moving a pinned window to a different monitor keeps it pinned.
Floating dialogs of pinned windows open pinned too.

