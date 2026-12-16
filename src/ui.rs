mod header;
mod modals;
mod panes;

use crate::app::AppState;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn render_ui(frame: &mut Frame, app: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(frame.area());

    header::render_header(frame, app, chunks[0]);
    panes::render_body(frame, app, chunks[1]);
    panes::render_footer(frame, chunks[2]);

    if app.show_help {
        modals::render_help_modal(frame);
    } else if app.show_archive_settings {
        modals::render_archive_settings_modal(frame, app);
    }
}
