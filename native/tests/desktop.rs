#![cfg(windows)]

use serde_json::{json, Value};
use std::{
    net::{ TcpStream},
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
struct DevTools(WebSocket<MaybeTlsStream<TcpStream>>, u32, u32);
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

fn with_player(check: impl FnOnce(&mut DevTools, &std::path::Path)) {
    let profile = tempfile::tempdir().unwrap();
    let mut player = Player(
        Command::new(
            std::env::var_os("SOUNDPLAYER_NATIVE_EXECUTABLE")
                .unwrap_or_else(|| env!("CARGO_BIN_EXE_soundplayer-library").into()),
        )
        .env("WEBVIEW2_USER_DATA_FOLDER", profile.path())
        .env(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--remote-debugging-port=0 --mute-audio",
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
        let port = ["EBWebView/DevToolsActivePort", "DevToolsActivePort"]
            .iter()
            .filter_map(|file| std::fs::read_to_string(profile.path().join(file)).ok())
            .find_map(|contents| contents.lines().next()?.trim().parse::<u16>().ok());
        let targets = port.and_then(|port| {
            client
                .get(format!("http://127.0.0.1:{port}/json/list"))
                .send()
                .ok()?
                .json::<Vec<Value>>()
                .ok()
        });
        if let Some(url) = targets
            .iter()
            .flatten()
            .filter(|target| target["type"] == "page")
            .find_map(|target| target["webSocketDebuggerUrl"].as_str())
        {
            break url.to_owned();
        }
        assert!(
            Instant::now() < deadline,
            "WebView2 did not publish a debug page (player PID {}, assigned port: {port:?})",
            player.0.id(),
        );
        std::thread::sleep(Duration::from_millis(150));
    };
    let (mut ws, _) = tungstenite::connect(url.as_str()).unwrap();
    if let MaybeTlsStream::Plain(stream) = ws.get_mut() {
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
    }
    let mut dev = DevTools(ws, 0, player.0.id());
    dev.wait("Boolean(window.soundPlayer?.ready)");
    dev.evaluate("soundPlayer.ready.then(()=>true)");
    check(&mut dev, profile.path());
}

fn with_tracks(check: impl FnOnce(&mut DevTools)) {
    with_player(|dev, profile| {
        let tracks = ["one.wav", "two.wav", "three.wav"].map(|name| profile.join(name));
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
        check(dev);
    });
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

#[test]
fn legacy_arraybuffer_audio_survives_reload_and_plays_on_demand() {
    with_tracks(|dev| {
        let track = dev.evaluate(
            r#"(async () => {
            const p = soundPlayer;
            const track = p.files.keys().next().value;
            const blob = await p.getFile(track);
            await p.storeFile(track, await blob.arrayBuffer());
            return track;
        })()"#,
        );
        dev.reload();
        assert_eq!(dev.evaluate("soundPlayer.activeObjectURLs.size"), 0);
        assert_eq!(
            dev.evaluate(&format!(
                "soundPlayer.getFile({track}).then(v => v instanceof ArrayBuffer)"
            )),
            true
        );
        dev.evaluate(&format!("soundPlayer.playFile({track}).then(()=>true)"));
        dev.wait("soundPlayer.isPlaying && soundPlayer.audioElement.currentTime > 0");
    });
}

#[test]
fn native_player_loads_bundled_scripts_fonts_and_zip_library() {
    with_player(|dev, _| {
        assert_eq!(dev.evaluate("typeof JSZip"), "function");
        assert_eq!(dev.evaluate("[...document.scripts].every(s => !s.src || new URL(s.src).origin === location.origin)"), true);
        assert_eq!(dev.evaluate(r#"document.fonts.load('24px "Material Icons"').then(fonts => fonts.some(f => f.status === 'loaded'))"#), true);
    });
}

#[test]
fn unselected_files_are_denied_and_folder_labels_are_literal_text() {
    with_player(|dev, profile| {
        let path = profile.join("unselected.zip");
        std::fs::write(&path, b"fixture").unwrap();
        let path = json!(path);
        let denied = dev.evaluate(&format!(
            "window.electronAPI.loadFile({path}).then(() => false, e => String(e).includes('Open dialog'))"
        ));
        assert_eq!(denied, true);
        dev.evaluate(
            r#"
            const label = '<strong>Example folder</strong>';
            soundPlayer.folders.set('fixture', {name: label, files: new Set()});
            soundPlayer.updateFoldersList();
            soundPlayer.handleSearch('<strong>');
        "#,
        );
        assert_eq!(
            dev.evaluate("document.querySelector('#folders').textContent.includes(label)"),
            true
        );
        assert_eq!(
            dev.evaluate("document.querySelectorAll('#folders strong').length"),
            0
        );
    });
}

#[test]
fn incomplete_and_cancelled_restores_preserve_the_saved_library() {
    with_tracks(|dev| {
        let before = dev.evaluate("[...soundPlayer.files.keys()].sort()");
        for cancel in [false, true] {
            dev.evaluate(&format!("window.cancelRestore = {cancel}"));
            let outcome = dev.evaluate(r#"(async () => {
                const p = soundPlayer;
                const zip = new JSZip();
                const files = [{id:'first',name:'one.wav'}, {id:'second',name:'two.wav'}];
                zip.file('metadata.json', JSON.stringify({folders:[],fileInfo:files}));
                zip.file('first', new Uint8Array([1,2,3]));
                if (window.cancelRestore) zip.file('second', new Uint8Array([4,5,6]));
                const bytes = await zip.generateAsync({type:'arraybuffer'});
                // Supply the selected archive at the file bridge. Restore and IndexedDB use the real player.
                window.electronAPI.showOpenDialog = async () => 'fixture.zip';
                window.electronAPI.loadFile = async () => bytes;
                let staged = 0, cancel;
                let notice = '';
                const dialog = p.showLoadingDialog.bind(p), store = p.storeFile.bind(p);
                p.showLoadingDialog = async (...args) => {
                    const controls = await dialog(...args);
                    cancel = () => controls.cancelBtn.click();
                    return controls;
                };
                p.storeFile = async (...args) => {
                    await store(...args);
                    staged++;
                    if (window.cancelRestore) cancel();
                };
                p.showNotification = text => { notice = text; };
                await p.loadFromFile();
                return {staged, notice};
            })()"#);
            assert_eq!(outcome["staged"], if cancel { 1 } else { 0 });
            if !cancel {
                assert!(outcome["notice"]
                    .as_str()
                    .unwrap()
                    .contains("Library not restored"));
            }
            assert_eq!(dev.evaluate("[...soundPlayer.files.keys()].sort()"), before);
            dev.reload();
            assert_eq!(dev.evaluate("[...soundPlayer.files.keys()].sort()"), before);
            let stored = dev.evaluate("new Promise((ok,fail)=>{const r=soundPlayer.db.transaction('files').objectStore('files').getAllKeys();r.onsuccess=()=>ok(r.result.sort());r.onerror=()=>fail(r.error)})");
            assert_eq!(stored, before);
        }
    });
}

#[test]
fn missing_track_prevents_overwriting_an_existing_backup() {
    with_tracks(|dev| {
        let folder = tempfile::tempdir().unwrap();
        let backup = folder.path().join("existing.zip");
        std::fs::write(&backup, b"original-backup").unwrap();
        dev.evaluate(&format!(
            "window.electronAPI.showSaveDialog = async () => {}; true",
            json!(backup)
        ));
        let outcome = dev.evaluate(
            r#"(async () => {
            const player = soundPlayer;
            const ids = [...player.files.keys()];
            const transaction = player.db.transaction('files', 'readwrite');
            transaction.objectStore('files').delete(ids[ids.length - 1]);
            await new Promise((ok, fail) => {
                transaction.oncomplete = ok;
                transaction.onerror = () => fail(transaction.error);
            });
            let alertText = '', writes = 0;
            window.alert = text => { alertText = text; };
            const save = window.electronAPI.saveFile;
            window.electronAPI.saveFile = (...args) => { writes++; return save(...args); };
            await player.saveToFile();
            return {alertText, writes};
        })()"#,
        );
        assert!(outcome["alertText"]
            .as_str()
            .unwrap()
            .contains("Stored audio is missing"));
        assert_eq!(outcome["writes"], 0);
        assert_eq!(std::fs::read(backup).unwrap(), b"original-backup");
    });
}

fn select_archive(pid: u32, title: &str, path: &std::path::Path) {
    use std::{os::windows::ffi::OsStrExt, ptr::null_mut};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe extern "system" fn filename_edit(
        hwnd: windows_sys::Win32::Foundation::HWND,
        output: isize,
    ) -> i32 {
        let mut class = [0u16; 16];
        if matches!(GetDlgCtrlID(hwnd), 1001 | 1148)
            && GetClassNameW(hwnd, class.as_mut_ptr(), 16) == 4
            && class[..4].iter().copied().eq("Edit".encode_utf16())
        {
            *(output as *mut windows_sys::Win32::Foundation::HWND) = hwnd;
            return 0;
        }
        1
    }
    let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        // Limit automation to the file dialog owned by this isolated test process.
        unsafe {
            let mut dialog = null_mut();
            loop {
                dialog = FindWindowExW(
                    null_mut(),
                    dialog,
                    windows_sys::w!("#32770"),
                    title.as_ptr(),
                );
                if dialog.is_null() {
                    break;
                }
                let mut owner = 0;
                GetWindowThreadProcessId(dialog, &mut owner);
                if owner != pid {
                    continue;
                }
                let mut edit: windows_sys::Win32::Foundation::HWND = null_mut();
                EnumChildWindows(
                    dialog,
                    Some(filename_edit),
                    std::ptr::addr_of_mut!(edit) as isize,
                );
                let ok = GetDlgItem(dialog, 1);
                if !edit.is_null() && !ok.is_null() {
                    // Shell initialization can replace the filename while the dialog opens.
                    std::thread::sleep(Duration::from_millis(500));
                    SendMessageW(edit, WM_SETTEXT, 0, path.as_ptr() as isize);
                    let mut actual = vec![0u16; path.len() + 1];
                    std::thread::sleep(Duration::from_millis(150));
                    let count =
                        SendMessageW(edit, WM_GETTEXT, actual.len(), actual.as_mut_ptr() as isize);
                    if count < 0 || actual[..count as usize] != path[..path.len() - 1] {
                        break;
                    }
                    assert_ne!(PostMessageW(dialog, WM_COMMAND, 1, ok as isize), 0);
                    std::thread::sleep(Duration::from_millis(350));
                    if IsWindow(dialog) == 0 {
                        return;
                    }
                    break;
                }
            }
        }
        assert!(
            Instant::now() < deadline,
            "Could not select archive in the test player's file dialog"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn portable_archive_round_trip_through_windows_dialogs() {
    with_tracks(|dev| {
        let folder = tempfile::tempdir().unwrap();
        let archive = folder.path().join("library.zip");
        let fingerprint = r#"(async () => {
            const result = [];
            for (const [id, track] of soundPlayer.files) {
                const data = await (await soundPlayer.getFile(id)).arrayBuffer();
                const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', data));
                result.push([track.name, Array.from(digest).join(',')]);
            }
            return result.sort();
        })()"#;
        let original = dev.evaluate(fingerprint);
        dev.evaluate("window.operation=soundPlayer.saveToFile(); true");
        select_archive(dev.2, "Save Library", &archive);
        dev.evaluate("window.operation.then(()=>true)");
        assert!(std::fs::read(&archive).unwrap().starts_with(b"PK\x03\x04"));
        let archive_data = std::fs::read(&archive).unwrap();
        // Match ZIP metadata to the audio entries independently of the restore workflow.
        use std::io::Read;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive_data)).unwrap();
        let metadata: Value =
            serde_json::from_reader(zip.by_name("metadata.json").unwrap()).unwrap();
        let mut exported = Vec::new();
        for track in metadata["fileInfo"].as_array().unwrap() {
            let mut audio = Vec::new();
            zip.by_name(track["id"].as_str().unwrap())
                .unwrap()
                .read_to_end(&mut audio)
                .unwrap();
            use sha2::{Digest, Sha256};
            let digest = Sha256::digest(audio)
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(",");
            exported.push(json!([track["name"], digest]));
        }
        exported.sort_by(|a, b| a[0].as_str().cmp(&b[0].as_str()));
        assert_eq!(json!(exported), original);
        dev.evaluate("soundPlayer.clearAll().then(()=>true)");
        assert_eq!(dev.evaluate("soundPlayer.files.size"), 0);
        dev.evaluate("window.operation=soundPlayer.loadFromFile(); true");
        select_archive(dev.2, "Load Library", &archive);
        dev.evaluate("window.operation.then(()=>true)");
        dev.reload();
        assert_eq!(dev.evaluate(fingerprint), original);
    });
}
