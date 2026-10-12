use kanban_tui::theme::colors::SELECTED_BG;
use kanban_tui::{
    components::panel::PanelConfig,
    scroll_indicators::{render_above_indicator, render_below_indicator},
};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{List, ListItem},
    Frame,
};

/// The fixed parts of a scrolling list panel; the visible rows come from the caller.
pub(crate) struct ListPanel<'a> {
    pub title: &'a str,
    pub noun: &'a str,
    pub header: Vec<Line<'a>>,
    pub trailer: Vec<Line<'a>>,
}

/// Renders `panel` around the rows of `list` that are visible in `area`.
/// `row(index, selected)` returns the lines of one item.
pub(crate) fn render_list_panel<'a>(
    f: &mut Frame,
    area: Rect,
    list: &ListComponent,
    panel: ListPanel<'a>,
    row: impl Fn(usize, bool) -> Vec<Line<'a>>,
) {
    let config = PanelConfig::new(panel.title).focused(true);
    let viewport = config.block().inner(area).height as usize;
    let info = list.get_render_info(list.get_adjusted_viewport_height(viewport));

    let mut lines = panel.header;
    lines.extend(render_above_indicator(
        info.show_above_indicator,
        info.items_above,
        panel.noun,
    ));
    for idx in &info.visible_indices {
        lines.extend(row(*idx, list.get_selected_index() == Some(*idx)));
    }
    lines.extend(render_below_indicator(
        info.show_below_indicator,
        info.items_below,
        panel.noun,
    ));
    lines.extend(panel.trailer);
    draw_lines(f, area, &config, lines);
}

fn draw_lines(f: &mut Frame, area: Rect, config: &PanelConfig, lines: Vec<Line>) {
    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(config.block()),
        area,
    );
}

/// Background highlight for the selected row.
pub(crate) fn row_style(selected: bool) -> Style {
    if selected {
        Style::default().bg(SELECTED_BG)
    } else {
        Style::default()
    }
}
