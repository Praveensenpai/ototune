use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn spawn_mock_mpd() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock mpd");
    let addr = listener.local_addr().expect("local addr").to_string();
    std::thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let mut writer = stream.try_clone().expect("clone stream");
        let _ = writer.write_all(b"OK MPD 0.25.0\n");
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            let resp = if line.starts_with("listfiles \"missing\"") {
                "ACK [50@0] {listfiles} No such directory\n"
            } else if line.starts_with("listfiles \"\"") {
                "directory: current\nOK\n"
            } else if line.starts_with("add \"") || line.starts_with("addid \"") {
                "ACK [50@0] {add} No such song\n"
            } else {
                "OK\n"
            };
            if writer.write_all(resp.as_bytes()).is_err() {
                break;
            }
        }
    });
    addr
}

#[test]
fn falls_back_to_root_when_saved_folder_is_missing() {
    let addr = spawn_mock_mpd();
    let mut controller = MpdController::new(addr);
    let mut app = AppState::new();
    app.browser_path = "missing".to_string();

    app.load_initial_directory(&mut controller);

    assert_eq!(app.browser_path, "");
    assert_eq!(app.browser_entries.len(), 1);
    assert_eq!(app.browser_entries[0].name, "current");
    assert!(app
        .get_active_notification()
        .is_some_and(|n| n.contains("opened Root")));
}

#[test]
fn resume_does_not_claim_success_when_track_fails() {
    let addr = spawn_mock_mpd();
    let mut controller = MpdController::new(addr);
    let mut app = AppState::new();
    app.persistent_state.last_file = Some("missing/ep01.opus".to_string());
    app.persistent_state.last_elapsed_secs = 50;

    app.attempt_resume_playback(&mut controller);

    assert!(app.queue.is_empty());
    assert!(app
        .get_active_notification()
        .is_some_and(|n| n.contains("Could not resume")));
}
