use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub name: String,
    pub package: String,
    pub index: String,
    pub selectors: HashMap<String, serde_json::Value>,
    pub ignore: Vec<String>,
    pub icon32x32: Option<String>,
    pub allow_js: bool,
    pub external_url: Option<String>,
}

pub fn cmd_init(config_path: Option<String>) -> anyhow::Result<()> {
    let cfg = Config {
        name: "Dashing".into(),
        package: "dashing".into(),
        index: "index.html".into(),
        selectors: {
            let mut m = HashMap::new();
            m.insert(
                "title".into(),
                serde_json::Value::String("Package".into()),
            );
            m.insert(
                "dt a".into(),
                serde_json::Value::String("Command".into()),
            );
            m
        },
        ignore: vec!["ABOUT".into()],
        icon32x32: None,
        allow_js: false,
        external_url: None,
    };

    let path = config_path.unwrap_or_else(|| "dashing.json".to_string());
    let s = serde_json::to_string_pretty(&cfg)?;
    fs::write(&path, s)?;
    println!("You may now edit {}", &path);
    Ok(())
}

pub fn load(path: &str) -> anyhow::Result<Config> {
    let data = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&data)?)
}
