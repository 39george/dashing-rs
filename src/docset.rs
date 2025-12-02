use crate::config::Config;
use rusqlite::Connection;
use std::{fs, path::Path};

const PLIST_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>{{name}}</string>
<key>CFBundleName</key><string>{{fancy}}</string>
<key>DocSetPlatformFamily</key><string>{{name}}</string>
<key>isDashDocset</key><true/>
<key>DashDocSetFamily</key><string>dashtoc</string>
<key>dashIndexFilePath</key><string>{{index}}</string>
<key>isJavaScriptEnabled</key><{{allow_js}}/>
{{fallback}}
</dict></plist>
"#;

pub fn create_structure(cfg: &Config) -> anyhow::Result<String> {
    let root = format!("{}.docset", cfg.package);
    let docs = format!("{}/Contents/Resources/Documents", root);
    fs::create_dir_all(&docs)?;
    if let Some(icon) = &cfg.icon32x32 {
        fs::copy(icon, format!("{}/icon.png", root))?;
    }
    create_plist(cfg)?;
    Ok(docs)
}

pub fn create_plist(cfg: &Config) -> anyhow::Result<()> {
    let fancy = if cfg.name.is_empty() {
        cfg.package.to_uppercase()
    } else {
        cfg.name.clone()
    };

    let allow_js = if cfg.allow_js { "true" } else { "false" };
    let fallback = if let Some(url) = &cfg.external_url {
        format!("<key>DashDocSetFallbackURL</key><string>{}</string>", url)
    } else {
        String::new()
    };

    let xml = PLIST_TEMPLATE
        .replace("{{name}}", &cfg.package)
        .replace("{{fancy}}", &fancy)
        .replace("{{index}}", &cfg.index)
        .replace("{{allow_js}}", allow_js)
        .replace("{{fallback}}", &fallback);

    let plist_path = format!("{}.docset/Contents/Info.plist", cfg.package);
    fs::write(plist_path, xml)?;
    Ok(())
}

pub fn open_db(cfg: &Config) -> anyhow::Result<Connection> {
    let path =
        format!("{}.docset/Contents/Resources/docSet.dsidx", cfg.package);
    if Path::new(&path).exists() {
        fs::remove_file(&path)?;
    }

    let conn = Connection::open(&path)?;
    conn.execute(
            "CREATE TABLE searchIndex(id INTEGER PRIMARY KEY, name TEXT, type TEXT, path TEXT)",
            [],
        )?;
    conn.execute(
        "CREATE UNIQUE INDEX anchor ON searchIndex (name, type, path)",
        [],
    )?;
    Ok(conn)
}
