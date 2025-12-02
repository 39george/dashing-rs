use crate::config::Config;
use crate::selectors::SelectorMap;
use html5ever::QualName;
use kuchiki::{Attribute, traits::*};
use kuchiki::{ExpandedName, NodeRef};
use rusqlite::{Connection, params};
use std::{collections::HashSet, fs, path::Path};
use urlencoding::encode;
use walkdir::WalkDir;

pub fn build_index(
    src: &str,
    docset_docs: &str,
    cfg: &Config,
    transforms: &SelectorMap,
    conn: &Connection,
) -> anyhow::Result<()> {
    let ignores: HashSet<_> = cfg.ignore.iter().cloned().collect();

    for entry in WalkDir::new(src) {
        let entry = entry?;
        let path = entry.path();

        if path.to_string_lossy().contains(".docset") {
            continue;
        }

        if entry.file_type().is_file() && is_html(path) {
            handle_html(path, src, docset_docs, &ignores, transforms, conn)?;
        } else if entry.file_type().is_file() {
            copy_asset(path, src, docset_docs)?;
        }
    }

    Ok(())
}

fn handle_html(
    path: &Path,
    src_root: &str,
    docset_docs: &str,
    ignores: &HashSet<String>,
    selectors: &SelectorMap,
    conn: &Connection,
) -> anyhow::Result<()> {
    let rel = path.strip_prefix(src_root)?.to_string_lossy().to_string();
    let dest_path = Path::new(docset_docs).join(&rel);
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let html = fs::read_to_string(path)?;
    let document = kuchiki::parse_html().one(html);

    let mut refs = Vec::new();

    for (selector, transforms) in selectors {
        let nodes = match document.select(selector) {
            Ok(n) => n,
            Err(()) => {
                eprintln!("Bad selector {}", selector);
                continue;
            }
        };

        for node in nodes {
            let element = node.as_node().clone();

            for t in transforms {
                if let Some(re) = &t.matchpath {
                    if !re.is_match(&rel) {
                        continue;
                    }
                }

                let text_content = element.text_contents();

                if let Some(re) = &t.requiretext {
                    if !re.is_match(&text_content) {
                        continue;
                    }
                }

                let mut name = if let Some(attr) = &t.attr {
                    element
                        .as_element()
                        .and_then(|el| {
                            el.attributes
                                .borrow()
                                .get(attr.as_str())
                                .map(|s| s.to_string())
                        })
                        .unwrap_or_else(|| text_content.trim().to_string())
                } else {
                    text_content.trim().to_string()
                };

                if name.is_empty() || ignores.contains(&name) {
                    continue;
                }

                if let (Some(re), Some(rep)) = (&t.regexp, &t.replacement) {
                    name = re.replace_all(&name, rep.as_str()).to_string();
                }

                let anchor_id = format!("autolink-{}", refs.len());
                let auto_anchor = create_anchor(&anchor_id);
                let dash_anchor = create_dash_anchor(&name, &t.kind);

                element.insert_before(auto_anchor);
                element.insert_before(dash_anchor);

                let path_with_anchor = format!("{}#{}", rel, anchor_id);
                refs.push((name.clone(), t.kind.clone(), path_with_anchor));
            }
        }
    }

    let mut out = Vec::new();
    document.serialize(&mut out)?;
    fs::write(&dest_path, out)?;

    for (name, kind, path) in refs {
        conn.execute(
            "INSERT OR IGNORE INTO searchIndex(name, type, path) VALUES (?, ?, ?)",
            params![name, kind, path],
        )?;
    }

    Ok(())
}

fn create_anchor(id: &str) -> NodeRef {
    NodeRef::new_element(
        QualName::new(None, "".into(), "a".into()),
        vec![
            (
                ExpandedName::new("", "class"),
                Attribute {
                    prefix: None,
                    value: "dashingAutolink".into(),
                },
            ),
            (
                ExpandedName::new("", "name"),
                Attribute {
                    prefix: None,
                    value: id.into(),
                },
            ),
        ],
    )
}

fn create_dash_anchor(name: &str, kind: &str) -> NodeRef {
    let encoded_name = encode(name).replace('+', "%20");
    let target = format!("//apple_ref/cpp/{}/{}", kind, encoded_name);
    NodeRef::new_element(
        QualName::new(None, "".into(), "a".into()),
        vec![
            (
                ExpandedName::new("", "class"),
                Attribute {
                    prefix: None,
                    value: "dashAnchor".into(),
                },
            ),
            (
                ExpandedName::new("", "name"),
                Attribute {
                    prefix: None,
                    value: target.into(),
                },
            ),
        ],
    )
}

fn copy_asset(
    path: &Path,
    src_root: &str,
    docset_docs: &str,
) -> anyhow::Result<()> {
    let rel = path.strip_prefix(src_root)?.to_string_lossy().to_string();
    let dest_path = Path::new(docset_docs).join(&rel);
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(path, dest_path)?;
    Ok(())
}

fn is_html(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default()
            .as_str(),
        "html" | "htm" | "xhtml" | "html5"
    )
}
