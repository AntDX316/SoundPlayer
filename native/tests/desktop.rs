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
            json!({"expression":expression,"awaitPromise":true,"returnByValue":true}),
        );
        assert!(
            result["exceptionDetails"].is_null(),
            "{}",
            result["exceptionDetails"]
        );
        result["result"]["value"].clone()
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

#[test]
fn native_player_imports_a_track_and_restores_it_after_reload() {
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
    let wav = profile.path().join("fixture.wav");
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(16036u32.to_le_bytes());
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
    bytes.extend(16000u32.to_le_bytes());
    bytes.resize(16044, 0);
    std::fs::write(&wav, bytes).unwrap();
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
        json!({"objectId":input["result"]["objectId"],"files":[wav]}),
    );
    dev.wait("soundPlayer.files.size===1 && !soundPlayer.libraryBusy");
    dev.evaluate("soundPlayer.saveState().then(()=>true)");
    dev.evaluate("window.__beforeReload=true");
    dev.command("Page.reload", json!({}));
    dev.wait("!window.__beforeReload && Boolean(window.soundPlayer?.ready)");
    dev.evaluate("soundPlayer.ready.then(()=>true)");
    assert_eq!(
        dev.evaluate("[...soundPlayer.files.values()][0].name"),
        "fixture.wav"
    );
}
