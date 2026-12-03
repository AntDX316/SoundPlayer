#![cfg(windows)]

use serde_json::{json, Value};
use std::{
    net::{TcpListener, TcpStream},
    process::{Child, Command},
    time::{Duration, Instant},
};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};

struct Player(Child);
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct DevTools(WebSocket<MaybeTlsStream<TcpStream>>, u32);
impl DevTools {
    fn command(&mut self, method: &str, params: Value) -> Value {
        self.1 += 1;
        self.0
            .send(Message::Text(
                json!({"id":self.1,"method":method,"params":params})
                    .to_string()
                    .into(),
            ))
            .unwrap();
        loop {
            let frame = self.0.read().unwrap();
            if !frame.is_text() {
                continue;
            }
            let msg: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
            if msg["id"] == self.1 {
                assert!(msg["error"].is_null(), "{method}: {}", msg["error"]);
                return msg["result"].clone();
            }
        }
    }
    fn evaluate(&mut self, expression: &str) -> Value {
        let result = self.command(
            "Runtime.evaluate",
            json!({"expression":expression,"userGesture":true,"awaitPromise":true,"returnByValue":true}),
        );
        assert!(
            result["exceptionDetails"].is_null(),
            "{}",
            result["exceptionDetails"]
        );
        result["result"]["value"].clone()
    }
    fn reload(&mut self) {
        self.evaluate("window.__beforeReload=true");
        self.command("Page.reload", json!({}));
        self.wait("!window.__beforeReload && Boolean(window.soundPlayer?.ready)");
        self.evaluate("soundPlayer.ready.then(()=>true)");
    }
    fn wait(&mut self, condition: &str) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while self.evaluate(condition) != true {
            assert!(
                Instant::now() < deadline,
                "Timed out waiting for {condition}"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn with_tracks(check: impl FnOnce(&mut DevTools)) {
    let profile = tempfile::tempdir().unwrap();
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut player = Player(
        Command::new(env!("CARGO_BIN_EXE_soundplayer-library"))
            .env("WEBVIEW2_USER_DATA_FOLDER", profile.path())
            .env(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                format!("--remote-debugging-port={port} --mute-audio"),
            )
            .spawn()
            .unwrap(),
    );
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(40);
    let url = loop {
        assert!(
            player.0.try_wait().unwrap().is_none(),
            "SoundPlayer exited during startup"
        );
        if let Some(targets) = client
            .get(format!("http://127.0.0.1:{port}/json/list"))
            .send()
            .ok()
            .and_then(|r| r.json::<Vec<Value>>().ok())
        {
            if let Some(url) = targets
                .iter()
                .filter(|t| t["type"] == "page")
                .find_map(|t| t["webSocketDebuggerUrl"].as_str())
            {
                break url.to_owned();
            }
        }
        assert!(Instant::now() < deadline, "WebView2 did not start");
        std::thread::sleep(Duration::from_millis(150));
    };
    let (mut ws, _) = tungstenite::connect(url.as_str()).unwrap();
    if let MaybeTlsStream::Plain(stream) = ws.get_mut() {
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
    }
    let mut dev = DevTools(ws, 0);
    dev.wait("Boolean(window.soundPlayer?.ready)");
    dev.evaluate("soundPlayer.ready.then(()=>true)");
    let tracks = ["one.wav", "two.wav", "three.wav"].map(|name| profile.path().join(name));
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(160036u32.to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    for n in [1u16, 1] {
        bytes.extend(n.to_le_bytes());
    }
    for n in [8000u32, 16000] {
        bytes.extend(n.to_le_bytes());
    }
    for n in [2u16, 16] {
        bytes.extend(n.to_le_bytes());
    }
    bytes.extend(b"data");
    bytes.extend(160000u32.to_le_bytes());
    bytes.resize(160044, 0);
    for track in &tracks {
        std::fs::write(track, &bytes).unwrap();
    }
    // Capture the detached input created by the real upload button without opening an OS dialog.
    let input = dev.command(
        "Runtime.evaluate",
        json!({"expression":r#"(() => {
        const original = HTMLInputElement.prototype.click;
        let input;
        try {
            HTMLInputElement.prototype.click = function() { input = this; };
            document.getElementById('fileUpload').click();
        } finally { HTMLInputElement.prototype.click = original; }
        return input;
    })()"#}),
    );
    dev.command(
        "DOM.setFileInputFiles",
        json!({"objectId":input["result"]["objectId"],"files":tracks}),
    );
    dev.wait("soundPlayer.files.size===3 && !soundPlayer.libraryBusy");
    check(&mut dev);
}

#[test]
fn native_player_restores_library_and_resumes_playback() {
    with_tracks(|dev| {
        dev.evaluate("soundPlayer.playFile([...soundPlayer.files.keys()][0]).then(()=>true)");
        dev.wait("soundPlayer.isPlaying && soundPlayer.audioElement.duration >= 9.9");
        dev.evaluate("soundPlayer.setVolume(35); soundPlayer.seek(50); soundPlayer.pause(); true");
        dev.wait("soundPlayer.audioElement.currentTime > 4");
        dev.evaluate("soundPlayer.saveState().then(()=>true)");
        dev.evaluate("const search=document.getElementById('searchInput'); search.value='two'; search.dispatchEvent(new Event('input')); true");
        dev.wait("document.querySelectorAll('.file-card').length===1 && document.querySelector('.file-card').textContent.includes('two')");
        dev.reload();
        dev.wait("soundPlayer.files.size===3 && soundPlayer.activeObjectURLs.size===0 && soundPlayer.resumePosition>4 && Math.abs(soundPlayer.audioElement.volume-.35)<.001");
        dev.evaluate("document.getElementById('playBtn').click(); true");
        dev.wait("soundPlayer.isPlaying && soundPlayer.audioElement.currentTime>4");
    });
}

#[test]
fn shuffle_cycle_and_previous_track() {
    with_tracks(|dev| {
        dev.evaluate("soundPlayer.playFile([...soundPlayer.files.keys()][0]).then(()=>true)");
        let first = dev.evaluate("soundPlayer.currentTrack");
        let mut sequence = vec![first];
        for _ in 0..2 {
            dev.evaluate(
                "window.lastTrack=soundPlayer.currentTrack; soundPlayer.playRandomTrack()",
            );
            dev.wait("soundPlayer.isPlaying && soundPlayer.currentTrack!==window.lastTrack");
            let next = dev.evaluate("soundPlayer.currentTrack");
            assert!(!sequence.contains(&next));
            sequence.push(next);
        }
        dev.evaluate("soundPlayer.playPrevious().then(()=>true)");
        assert_eq!(dev.evaluate("soundPlayer.currentTrack"), sequence[1]);
    });
}

#[test]
fn folder_selection_and_cleared_library_survive_reload() {
    with_tracks(|dev| {
        dev.evaluate("soundPlayer.folders.set('favorites',{name:'Favorites',files:new Set([soundPlayer.files.keys().next().value])}); soundPlayer.switchFolder('favorites'); soundPlayer.saveState().then(()=>true)");
        dev.reload();
        assert_eq!(
            dev.evaluate("document.getElementById('currentFolderName').textContent"),
            "Favorites"
        );
        assert_eq!(
            dev.evaluate("document.querySelectorAll('.file-card').length"),
            1
        );
        dev.evaluate("soundPlayer.clearAll().then(()=>true)");
        dev.reload();
        assert_eq!(dev.evaluate("soundPlayer.files.size"), 0);
    });
}
