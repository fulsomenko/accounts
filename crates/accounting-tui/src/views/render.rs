use super::table::{render_table, ReportTable};
use super::{FiscalYearsState, HuvudbokState, ReportsState};
use kanban_tui::components::panel::PanelConfig;
use kanban_tui::components::popup::centered_rect_abs;
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    widgets::{Clear, Paragraph},
    Frame,
};

pub(crate) fn render_reports(
    f: &mut Frame,
    area: Rect,
    state: &ReportsState,
    list: &ListComponent,
) {
    let loaded = state.loaded.as_ref().map(|view| view.table());
    render_or_empty(f, area, loaded, state.kind.title(), list);
    if let Some(text) = &state.input {
        render_input(f, area, "As-of date (YYYY-MM-DD)", text);
    }
}

pub(crate) fn render_huvudbok(
    f: &mut Frame,
    area: Rect,
    state: &HuvudbokState,
    list: &ListComponent,
) {
    let loaded = state.loaded.as_ref().map(|model| &model.table);
    render_or_empty(f, area, loaded, "Huvudbok", list);
    if let Some(text) = &state.input {
        render_input(f, area, "Range (YYYY-MM-DD..YYYY-MM-DD)", text);
    }
}

pub(crate) fn render_fiscal_years(
    f: &mut Frame,
    area: Rect,
    state: &FiscalYearsState,
    list: &ListComponent,
) {
    let loaded = state.loaded.as_ref().map(|model| &model.table);
    render_or_empty(f, area, loaded, "Räkenskapsår", list);
}

fn render_or_empty(
    f: &mut Frame,
    area: Rect,
    table: Option<&ReportTable>,
    empty_title: &str,
    list: &ListComponent,
) {
    match table {
        Some(table) => render_table(f, area, table, list),
        None => {
            let block = PanelConfig::new(empty_title).focused(true).block();
            f.render_widget(Paragraph::new("Ingen data").block(block), area);
        }
    }
}

fn render_input(f: &mut Frame, area: Rect, title: &str, text: &str) {
    let popup = centered_rect_abs(50, 3, area);
    let block = PanelConfig::new(title).focused(true).block();
    f.render_widget(Clear, popup);
    f.render_widget(Paragraph::new(format!("{text}_")).block(block), popup);
}
