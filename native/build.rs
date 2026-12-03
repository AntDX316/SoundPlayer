use std::{fs, path::Path};

fn main() {
    let output = Path::new("web");
    for asset in [
        "app.js",
        "styles.css",
        "index.html",
        "node_modules/jszip/dist/jszip.min.js",
        "node_modules/@fontsource/material-icons/index.css",
        "node_modules/@fontsource/material-icons/files/material-icons-latin-400-normal.woff2",
        "node_modules/@fontsource/material-icons/files/material-icons-latin-400-normal.woff",
    ] {
        let input = Path::new("..").join(asset);
        println!("cargo:rerun-if-changed={}", input.display());
        let dest = output.join(asset);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        if asset == "index.html" {
            let html = fs::read_to_string(input)
                .unwrap()
                .replace(
                    "connect-src 'self'",
                    "connect-src 'self' ipc: http://ipc.localhost",
                )
                .replace(
                    "<script src=\"app.js\">",
                    "<script src=\"native-bridge.js\"></script>\n    <script src=\"app.js\">",
                );
            fs::write(dest, html).unwrap();
        } else {
            fs::copy(input, dest).unwrap();
        }
    }
    println!("cargo:rerun-if-changed=native-bridge.js");
    fs::copy("native-bridge.js", output.join("native-bridge.js")).unwrap();
    tauri_build::build()
}
