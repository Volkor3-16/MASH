# egui app

- Shows nodes on a map
    - https://github.com/podusowski/walkers ?
- Notifications for unhandled events / errors / important stuff
    - https://crates.io/crates/egui-notify ?
    - https://crates.io/crates/egui-toast ?
- Nice graphs
    - https://github.com/emilk/egui_plot
    - use https://github.com/hacknus/serial-monitor-rust they have nice plots, we should steal it
- 'Tiling' UI, make it piss easy to change the UI to each user's liking.
    - Pop out windows to new ones? Can we also tile them??
    - List of Presets, with naming?
    - One single context/alt/top bar for file, edit, whatever.
- Logging view
    - https://github.com/RegenJacob/egui_logger



## Node Info notes

I fucking hate this.
I'm a midwit who can't properly code.

Widgets are all stored as a big enum `WidgetType`

`NodeInfo` Widgets have a extra saved? struct under them.

`WidgetType` -> `NodeInfo(NodeInfoWidget)` -> `NodeInfoWidget<selected_node>`

When creating a new NodeInfo Widget, we must pass through a selected node (which is a `Option<i64>`)

(the i64 is the node's `nodenum`)

the rendering function reads that `selected_node`, and correctly sets the node, if existant.