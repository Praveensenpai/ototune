use crate::app::AppState;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub fn render_archive_settings_modal(frame: &mut Frame, app: &AppState) {
    let popup_area = centered_popup(frame.area(), 62, 18);
    frame.render_widget(Clear, popup_area);

    let cfg = &app.persistent_state.auto_archive;
    let items = vec![
        Line::from(Span::styled(
            " 📦 Auto-Archive Settings (AJATT Immersion) ",
            Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        archive_toggle_line(app.archive_settings_selected == 0, cfg.enabled),
        Line::from(""),
        archive_value_line(
            app.archive_settings_selected == 1,
            "Completion Threshold:  ",
            format!("< {:2}% >", cfg.completion_percent),
            " (min % track duration listened)",
        ),
        Line::from(""),
        archive_value_line(
            app.archive_settings_selected == 2,
            "Required Listens:      ",
            format!("< {} listen(s) >", cfg.required_listens),
            " (complete plays to move track)",
        ),
        Line::from(""),
        Line::from(vec![
            cursor_span(app.archive_settings_selected == 3),
            Span::styled("Archive Directory:     ", Style::default().fg(Color::White)),
            Span::styled(format!("[ {} ]", cfg.archive_dir), Style::default().fg(Color::LightCyan)),
        ]),
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            "Controls: [k/j or ↑/↓] Select field  [h/l or ←/→/Space] Adjust value  [Esc] Save & Exit",
            Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC),
        )),
    ];

    render_modal_box(frame, popup_area, None, items);
}

const HELP_BINDINGS: &[(&str, &str, Color, bool)] = &[
    (
        " Tab            ",
        "Toggle focus between Library & Playlist",
        Color::LightYellow,
        false,
    ),
    (
        " Space          ",
        "Toggle Play / Pause",
        Color::LightYellow,
        false,
    ),
    (
        " A (Shift+A)    ",
        "Open Auto-Archive Config Modal",
        Color::LightCyan,
        true,
    ),
    (
        " m              ",
        "Toggle Resume Mode (Remember exact position)",
        Color::LightYellow,
        false,
    ),
    (
        " i              ",
        "Context Immersion Mode (Folder or Root)",
        Color::LightMagenta,
        true,
    ),
    (
        " I (Shift+I)    ",
        "Global Full Library Immersion Mode",
        Color::LightMagenta,
        true,
    ),
    (
        " r              ",
        "Toggle Random Playback (ON / OFF)",
        Color::LightGreen,
        false,
    ),
    (
        " e              ",
        "Toggle Repeat Mode (ON / OFF)",
        Color::LightGreen,
        false,
    ),
    (
        " l              ",
        "Toggle Single Track Loop (ON / OFF)",
        Color::LightCyan,
        false,
    ),
    (
        " .              ",
        "Toggle Showing Hidden (.stfolder) Files",
        Color::LightCyan,
        false,
    ),
    (
        " Enter          ",
        "Play queued track / Open dir / Queue track",
        Color::LightGreen,
        false,
    ),
    (
        " d / Delete     ",
        "Remove track from Queue",
        Color::LightRed,
        false,
    ),
    (" c              ", "Clear Queue", Color::LightRed, false),
    (
        " + / -          ",
        "Volume Up / Down by 5%",
        Color::LightYellow,
        false,
    ),
    (
        " /              ",
        "Start Live Playlist Search",
        Color::LightYellow,
        false,
    ),
    (" q              ", "Quit ototune", Color::LightRed, false),
];

pub fn render_help_modal(frame: &mut Frame) {
    let popup_area = centered_popup(frame.area(), 62, 26);
    frame.render_widget(Clear, popup_area);

    let mut help_text = Vec::with_capacity(HELP_BINDINGS.len() + 4);
    help_text.push(Line::from(Span::styled(
        "🌸 ototune Keybindings Cheatsheet",
        Style::default()
            .fg(Color::LightMagenta)
            .add_modifier(Modifier::BOLD),
    )));
    help_text.push(Line::from(""));
    for &(key, desc, color, bold) in HELP_BINDINGS {
        let mut style = Style::default().fg(color);
        if bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        help_text.push(Line::from(vec![Span::styled(key, style), Span::raw(desc)]));
    }
    help_text.push(Line::from(""));
    help_text.push(Line::from(Span::styled(
        "Press Esc or ? to close this overlay",
        Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::ITALIC),
    )));

    render_modal_box(frame, popup_area, Some(" Help "), help_text);
}

fn centered_popup(area: Rect, width: u16, height: u16) -> Rect {
    Rect {
        x: area.width.saturating_sub(width) / 2,
        y: area.height.saturating_sub(height) / 2,
        width: width.min(area.width),
        height: height.min(area.height),
    }
}

fn cursor_span(selected: bool) -> Span<'static> {
    let label = if selected { "▸ " } else { "  " };
    Span::styled(
        label,
        Style::default()
            .fg(Color::LightMagenta)
            .add_modifier(Modifier::BOLD),
    )
}

fn archive_toggle_line(selected: bool, enabled: bool) -> Line<'static> {
    let status = if enabled {
        Span::styled(
            "[ ENABLED ]",
            Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            "[ DISABLED ]",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        )
    };
    Line::from(vec![
        cursor_span(selected),
        Span::styled("Auto-Archive Mode:     ", Style::default().fg(Color::White)),
        status,
    ])
}

fn archive_value_line(
    selected: bool,
    label: &'static str,
    value: String,
    hint: &'static str,
) -> Line<'static> {
    Line::from(vec![
        cursor_span(selected),
        Span::styled(label, Style::default().fg(Color::White)),
        Span::styled(
            value,
            Style::default()
                .fg(Color::LightYellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(hint, Style::default().fg(Color::DarkGray)),
    ])
}

fn render_modal_box(frame: &mut Frame, area: Rect, title: Option<&str>, lines: Vec<Line<'_>>) {
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Rgb(255, 182, 193)))
        .style(Style::default().bg(Color::Rgb(25, 25, 35)));
    if let Some(t) = title {
        block = block.title(t);
    }
    let paragraph = Paragraph::new(lines)
        .block(block)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}
