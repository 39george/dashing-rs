use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;

use crate::config::Config;

#[derive(Deserialize)]
struct TransformDef {
    #[serde(rename = "type")]
    kind: String,
    attr: Option<String>,
    regexp: Option<String>,
    replacement: Option<String>,
    requiretext: Option<String>,
    matchpath: Option<String>,
}

pub struct Transform {
    pub kind: String,
    pub attr: Option<String>,
    pub regexp: Option<Regex>,
    pub replacement: Option<String>,
    pub requiretext: Option<Regex>,
    pub matchpath: Option<Regex>,
}

pub type SelectorMap = HashMap<String, Vec<Transform>>;

pub fn decode_selectors(cfg: &Config) -> anyhow::Result<SelectorMap> {
    let mut result = SelectorMap::new();

    for (selector, value) in &cfg.selectors {
        let transforms = match value {
            serde_json::Value::String(kind) => {
                vec![Transform {
                    kind: kind.clone(),
                    attr: None,
                    regexp: None,
                    replacement: None,
                    requiretext: None,
                    matchpath: None,
                }]
            }
            serde_json::Value::Object(map) => {
                vec![decode_one(map.clone())?]
            }
            serde_json::Value::Array(arr) => {
                let mut v = Vec::new();
                for item in arr {
                    let obj = item.as_object().ok_or_else(|| {
                        anyhow::anyhow!("selector array element must be object")
                    })?;
                    v.push(decode_one(obj.clone())?);
                }
                v
            }
            _ => return Err(anyhow::anyhow!("Invalid selector value type")),
        };
        result.insert(selector.clone(), transforms);
    }

    Ok(result)
}

fn decode_one(
    map: serde_json::Map<String, serde_json::Value>,
) -> anyhow::Result<Transform> {
    let def: TransformDef =
        serde_json::from_value(serde_json::Value::Object(map))?;
    Ok(Transform {
        kind: def.kind,
        attr: def.attr,
        regexp: def.regexp.map(|s| Regex::new(&s)).transpose()?,
        replacement: def.replacement,
        requiretext: def.requiretext.map(|s| Regex::new(&s)).transpose()?,
        matchpath: def.matchpath.map(|s| Regex::new(&s)).transpose()?,
    })
}
