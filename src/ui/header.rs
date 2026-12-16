use crate::app::AppState;
use crate::mpd_client::PlaybackState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, Paragraph},
    Frame,
};

pub fn render_header(frame: &mut Frame, app: &AppState, area: Rect) {
    let header_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(255, 182, 193)))
        .title(Span::styled(
            " 🌸 ototune MPD Player ",
            Style::default()
                .fg(Color::Rgb(255, 192, 203))
                .add_modifier(Modifier::BOLD),
        ));

    let inner = header_block.inner(area);
    frame.render_widget(header_block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    render_title_row(frame, app, layout[0]);
    render_status_row(frame, app, layout[1]);
    render_progress_gauge(frame, app, layout[2]);

    if let Some(notif) = app.get_active_notification() {
        let toast = Paragraph::new(format!("✨ {}", notif)).style(
            Style::default()
                .fg(Color::LightYellow)
                .add_modifier(Modifier::ITALIC),
        );
        frame.render_widget(toast, layout[3]);
    }
}

fn render_title_row(frame: &mut Frame, app: &AppState, area: Rect) {
    let (song_title, song_artist) = if let Some(song) = &app.status.current_song {
        (song.title.as_str(), song.artist.as_str())
    } else {
        ("No track playing", "Unknown Artist")
    };

    let title_spans = vec![
        Span::styled("🎵 ", Style::default().fg(Color::LightMagenta)),
        Span::styled(
            song_title,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  —  ", Style::default().fg(Color::DarkGray)),
        Span::styled(song_artist, Style::default().fg(Color::LightCyan)),
    ];
    frame.render_widget(Paragraph::new(Line::from(title_spans)), area);
}

fn render_status_row(frame: &mut Frame, app: &AppState, area: Rect) {
    let song_album = app
        .status
        .current_song
        .as_ref()
        .map(|s| s.album.as_str())
        .unwrap_or("Unknown Album");

    let state_badge = match app.status.state {
        PlaybackState::Playing => Span::styled(
            " ▶ PLAYING ",
            Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        ),
        PlaybackState::Paused => Span::styled(
            " ⏸ PAUSED ",
            Style::default()
                .bg(Color::Yellow)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        ),
        PlaybackState::Stopped => Span::styled(
            " ⏹ STOPPED ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ),
        PlaybackState::Disconnected => Span::styled(
            " ❌ OFFLINE ",
            Style::default()
                .bg(Color::Red)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
    };

    let row2_spans = vec![
        state_badge,
        Span::raw("  📁 "),
        Span::styled(song_album, Style::default().fg(Color::Gray)),
        Span::raw("  │ "),
        flag_badge(" [Repeat", app.status.repeat, Color::LightGreen),
        flag_badge("[Random", app.status.random, Color::LightGreen),
        flag_badge("[Single", app.status.single, Color::LightMagenta),
        flag_badge("[Resume", app.resume_mode, Color::LightYellow),
        archive_badge(app),
        Span::raw("│ "),
        Span::styled(
            volume_label(app.status.volume),
            Style::default().fg(Color::LightYellow),
        ),
    ];
    frame.render_widget(Paragraph::new(Line::from(row2_spans)), area);
}

fn render_progress_gauge(frame: &mut Frame, app: &AppState, area: Rect) {
    let elapsed_sec = app.status.elapsed.map(|d| d.as_secs()).unwrap_or(0);
    let total_sec = app.status.total.map(|d| d.as_secs()).unwrap_or(0);
    let ratio = if total_sec > 0 {
        (elapsed_sec as f64 / total_sec as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let label = format!(
        "{:02}:{:02} / {:02}:{:02}",
        elapsed_sec / 60,
        elapsed_sec % 60,
        total_sec / 60,
        total_sec % 60
    );
    let gauge = Gauge::default()
        .gauge_style(
            Style::default()
                .fg(Color::Rgb(255, 105, 180))
                .bg(Color::Rgb(40, 40, 50)),
        )
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, area);
}

fn flag_badge(prefix: &str, enabled: bool, active_color: Color) -> Span<'static> {
    if enabled {
        Span::styled(
            format!("{}: ON] ", prefix),
            Style::default().fg(active_color),
        )
    } else {
        Span::styled(
            format!("{}: OFF] ", prefix),
            Style::default().fg(Color::DarkGray),
        )
    }
}

fn archive_badge(app: &AppState) -> Span<'static> {
    let cfg = &app.persistent_state.auto_archive;
    if cfg.enabled {
        Span::styled(
            format!(
                "[Archive: {}%/{}x] ",
                cfg.completion_percent, cfg.required_listens
            ),
            Style::default().fg(Color::LightCyan),
        )
    } else {
        Span::styled("[Archive: OFF] ", Style::default().fg(Color::DarkGray))
    }
}

fn volume_label(volume: i8) -> String {
    if volume >= 0 {
        format!("🔊 {}%", volume)
    } else {
        "🔊 N/A".to_string()
    }
}
