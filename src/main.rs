mod assets;
mod format;
mod model;
mod scanner;
mod theme;
mod treemap;
mod ui;

use crate::assets::EmbeddedAssets;
use crate::ui::app_view::MacTreeSizeView;
use crate::ui::{
    ActivateSelected, ClearOrEscape, CollapseSelected, CopyPath, ExpandSelected, ExportCsv,
    FocusSearch, NavBack, NavForward, NavUp, OpenFolder, QuickLook, Quit, RequestTrash, Rescan,
    RevealInFinder, SelectNext, SelectPrev, StopScan, ToggleHidden, ToggleSidebar, ToggleSizeMode,
    ToggleTheme, ViewAnalytics, ViewList, ViewSplit, ViewTreemap,
};
use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, QuitMode, TitlebarOptions, WindowBounds,
    WindowOptions, point, px, size,
};

fn main() {
    gpui_platform::application()
        .with_assets(EmbeddedAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            register_keybindings(cx);
            register_menus(cx);

            cx.on_action(|_: &Quit, cx: &mut App| {
                cx.quit();
            });

            let bounds = Bounds::centered(None, size(px(1220.0), px(780.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(860.0), px(560.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("MacTreeSize".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.0), px(22.0))),
                }),
                ..Default::default()
            };

            cx.open_window(options, |window, cx| {
                cx.new(|cx| MacTreeSizeView::new(window, cx))
            })
            .detach();

            cx.activate(true);
        });
}

fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-o", OpenFolder, Some("MacTreeSize")),
        KeyBinding::new("cmd-r", Rescan, Some("MacTreeSize")),
        KeyBinding::new("cmd-.", StopScan, Some("MacTreeSize")),
        KeyBinding::new("cmd-\\", ToggleSidebar, Some("MacTreeSize")),
        KeyBinding::new("cmd-shift-t", ToggleTheme, Some("MacTreeSize")),
        KeyBinding::new("cmd-shift-d", ToggleSizeMode, Some("MacTreeSize")),
        KeyBinding::new("cmd-shift-.", ToggleHidden, Some("MacTreeSize")),
        KeyBinding::new("cmd-f", FocusSearch, Some("MacTreeSize")),
        KeyBinding::new("escape", ClearOrEscape, Some("MacTreeSize")),
        KeyBinding::new("cmd-[", NavBack, Some("MacTreeSize")),
        KeyBinding::new("cmd-]", NavForward, Some("MacTreeSize")),
        KeyBinding::new("cmd-up", NavUp, Some("MacTreeSize")),
        KeyBinding::new("backspace", NavUp, Some("MacTreeSize")),
        KeyBinding::new("down", SelectNext, Some("MacTreeSize")),
        KeyBinding::new("up", SelectPrev, Some("MacTreeSize")),
        KeyBinding::new("enter", ActivateSelected, Some("MacTreeSize")),
        KeyBinding::new("cmd-down", ActivateSelected, Some("MacTreeSize")),
        KeyBinding::new("right", ExpandSelected, Some("MacTreeSize")),
        KeyBinding::new("left", CollapseSelected, Some("MacTreeSize")),
        KeyBinding::new("cmd-shift-r", RevealInFinder, Some("MacTreeSize")),
        KeyBinding::new("cmd-y", QuickLook, Some("MacTreeSize")),
        KeyBinding::new("cmd-c", CopyPath, Some("MacTreeSize")),
        KeyBinding::new("cmd-backspace", RequestTrash, Some("MacTreeSize")),
        KeyBinding::new("cmd-e", ExportCsv, Some("MacTreeSize")),
        KeyBinding::new("cmd-1", ViewSplit, Some("MacTreeSize")),
        KeyBinding::new("cmd-2", ViewList, Some("MacTreeSize")),
        KeyBinding::new("cmd-3", ViewTreemap, Some("MacTreeSize")),
        KeyBinding::new("cmd-4", ViewAnalytics, Some("MacTreeSize")),
    ]);
}

fn register_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu::new("MacTreeSize").items([
            MenuItem::action("Toggle Dark / Light Theme", ToggleTheme),
            MenuItem::separator(),
            MenuItem::action("Quit MacTreeSize", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("Scan Folder…", OpenFolder),
            MenuItem::action("Rescan Current Folder", Rescan),
            MenuItem::action("Stop Scan", StopScan),
            MenuItem::action("Close Scan", ui::CloseScan),
            MenuItem::separator(),
            MenuItem::action("Reveal in Finder", RevealInFinder),
            MenuItem::action("Quick Look", QuickLook),
            MenuItem::action("Copy Full Path", CopyPath),
            MenuItem::action("Move to Trash…", RequestTrash),
            MenuItem::separator(),
            MenuItem::action("Export CSV Report…", ExportCsv),
        ]),
        Menu::new("View").items([
            MenuItem::action("Split View (List + Treemap)", ViewSplit),
            MenuItem::action("List View", ViewList),
            MenuItem::action("Treemap View", ViewTreemap),
            MenuItem::action("Analytics View", ViewAnalytics),
            MenuItem::separator(),
            MenuItem::action("Toggle Sidebar", ToggleSidebar),
            MenuItem::action("Toggle Disk / Logical Size", ToggleSizeMode),
            MenuItem::action("Show / Hide Hidden Files", ToggleHidden),
            MenuItem::action("Filter Files", FocusSearch),
        ]),
        Menu::new("Navigate").items([
            MenuItem::action("Back", NavBack),
            MenuItem::action("Forward", NavForward),
            MenuItem::action("Parent Folder", NavUp),
        ]),
    ]);
}
