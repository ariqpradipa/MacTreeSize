pub mod analytics_view;
pub mod app_view;
pub mod file_table;
pub mod filter_bar;
pub mod header;
pub mod sidebar;
pub mod status_bar;
pub mod treemap_view;
pub mod welcome_view;

gpui::actions!(
    mactreesize,
    [
        Quit,
        OpenFolder,
        CloseScan,
        Rescan,
        StopScan,
        ToggleSidebar,
        ToggleTheme,
        ToggleSizeMode,
        ToggleHidden,
        FocusSearch,
        ClearOrEscape,
        NavBack,
        NavForward,
        NavUp,
        SelectNext,
        SelectPrev,
        ActivateSelected,
        ExpandSelected,
        CollapseSelected,
        RevealInFinder,
        QuickLook,
        CopyPath,
        RequestTrash,
        ExportCsv,
        ViewSplit,
        ViewList,
        ViewTreemap,
        ViewAnalytics,
    ]
);

const SIDEBAR_WIDTH: f32 = 224.0;

impl app_view::MacTreeSizeView {
    fn workspace_width(&self, window: &gpui::Window) -> f32 {
        f32::from(window.viewport_size().width) - if self.sidebar_open { SIDEBAR_WIDTH } else { 0. }
    }
}

struct Hint {
    text: gpui::SharedString,
    theme: crate::theme::Theme,
}

impl gpui::Render for Hint {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{div, prelude::*, px};
        div()
            .py(px(5.))
            .px(px(9.))
            .rounded(px(6.))
            .shadow_md()
            .bg(self.theme.bg_elevated)
            .border_1()
            .border_color(self.theme.border)
            .text_size(px(12.))
            .text_color(self.theme.text_primary)
            .child(self.text.clone())
    }
}

fn hint(
    theme: crate::theme::Theme,
    text: impl Into<gpui::SharedString>,
) -> impl Fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView {
    use gpui::AppContext;
    let text = text.into();
    move |_, cx| {
        cx.new(|_| Hint {
            theme,
            text: text.clone(),
        })
        .into()
    }
}
