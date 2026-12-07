//! The catalog a store serves: one JSON file naming the carts on offer.
//!
//! ```json
//! { "name": "My carts",
//!   "carts": [ { "name": "Jelpi", "author": "zep", "url": "carts/jelpi.p8.png",
//!                "sha256": "…" } ] }
//! ```
//!
//! `url` may be absolute or relative to the catalog. `author`, `file` (the name the cart is saved
//! under, when the last part of `url` is not it) and `sha256` are optional.
//!
//! A cart that loads other carts by name lists them under `with`, each with `url` and optionally
//! `file` and `sha256`. They are saved beside it under exactly that name and kept off the shelf.

use std::path::Path;

use slot_store::Platform;

use super::{Fail, STORE_CART};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub author: String,
    pub file: String,
    pub url: String,
    pub sha256: Option<[u8; 32]>,
    pub with: Vec<Extra>,
}

/// A cart another cart loads by name.
#[derive(Clone, Debug, PartialEq)]
pub struct Extra {
    pub file: String,
    pub url: String,
    pub sha256: Option<[u8; 32]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    pub name: String,
    pub carts: Vec<Entry>,
}

/// Reads a catalog fetched from `base`. Entries slot could not play or save are left out.
pub fn parse(json: &str, base: &str) -> Result<Catalog, Fail> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| Fail::Bad)?;
    let carts = v["carts"].as_array().ok_or(Fail::Bad)?;
    Ok(Catalog {
        name: v["name"].as_str().unwrap_or("store").trim().to_string(),
        carts: carts.iter().filter_map(|c| entry(c, base)).collect(),
    })
}

fn entry(v: &serde_json::Value, base: &str) -> Option<Entry> {
    let link = v["url"].as_str()?.trim();
    let file = file_name(v["file"].as_str().unwrap_or(link))?;
    let sha256 = match &v["sha256"] {
        serde_json::Value::Null => None,
        given => Some(hex32(given.as_str()?)?),
    };
    let stem = file.to_ascii_lowercase();
    let stem = stem.trim_end_matches(".png").trim_end_matches(".p8");
    let with = v["with"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|e| extra(e, base))
                .filter(|e| !e.file.eq_ignore_ascii_case(&file))
                .collect()
        })
        .unwrap_or_default();
    Some(Entry {
        name: v["name"].as_str().unwrap_or(stem).trim().to_string(),
        author: v["author"].as_str().unwrap_or("").trim().to_string(),
        url: resolve(base, link),
        with,
        file,
        sha256,
    })
}

fn extra(v: &serde_json::Value, base: &str) -> Option<Extra> {
    let link = v["url"].as_str()?.trim();
    Some(Extra {
        file: file_name(v["file"].as_str().unwrap_or(link))?,
        url: resolve(base, link),
        sha256: match &v["sha256"] {
            serde_json::Value::Null => None,
            given => Some(hex32(given.as_str()?)?),
        },
    })
}

/// The name a cart is saved under: the last part of a path, if it is a PICO-8 cart's name and
/// not the store's own.
fn file_name(from: &str) -> Option<String> {
    let path = from.split(['?', '#']).next().unwrap_or("");
    let name = path.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let plain = !name.starts_with('.') && !name.chars().any(|c| c.is_control() || c == ':');
    (plain && Platform::Pico8.accepts(Path::new(name)) && !name.eq_ignore_ascii_case(STORE_CART))
        .then(|| name.to_string())
}

pub fn resolve(base: &str, link: &str) -> String {
    if link.contains("://") {
        return link.to_string();
    }
    let base = base.split(['?', '#']).next().unwrap_or("");
    let host_at = base.find("://").map_or(0, |i| i + 3);
    let path_at = base[host_at..]
        .find('/')
        .map_or(base.len(), |i| host_at + i);
    if link.starts_with('/') {
        return format!("{}{link}", &base[..path_at]);
    }
    let dir_end = base[path_at..]
        .rfind('/')
        .map_or(base.len(), |i| path_at + i);
    format!("{}/{link}", &base[..dir_end])
}

fn hex32(text: &str) -> Option<[u8; 32]> {
    let text = text.trim();
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://carts.example/store/catalog.json";

    #[test]
    fn links_resolve_against_the_catalog() {
        assert_eq!(
            resolve(BASE, "carts/a.p8"),
            "https://carts.example/store/carts/a.p8"
        );
        assert_eq!(resolve(BASE, "/a.p8"), "https://carts.example/a.p8");
        assert_eq!(resolve(BASE, "http://other/a.p8"), "http://other/a.p8");
        assert_eq!(resolve("http://host", "a.p8"), "http://host/a.p8");
        assert_eq!(
            resolve("http://host/c.json?x=1/2", "a.p8"),
            "http://host/a.p8"
        );
    }

    #[test]
    fn a_catalog_lists_its_carts() {
        let sha = "ab".repeat(32);
        let json = format!(
            r#"{{"name":"Mine","carts":[
                {{"name":"Jelpi","author":"zep","url":"carts/jelpi.p8.png","sha256":"{sha}"}},
                {{"url":"https://x.y/dl?id=3","file":"Dank Tomb.p8"}}]}}"#
        );
        let catalog = parse(&json, BASE).unwrap();
        assert_eq!(catalog.name, "Mine");
        assert_eq!(
            catalog.carts[0],
            Entry {
                name: "Jelpi".into(),
                author: "zep".into(),
                file: "jelpi.p8.png".into(),
                url: "https://carts.example/store/carts/jelpi.p8.png".into(),
                sha256: Some([0xab; 32]),
                with: Vec::new(),
            }
        );
        assert_eq!(catalog.carts[1].name, "dank tomb");
        assert_eq!(catalog.carts[1].file, "Dank Tomb.p8");
        assert_eq!(catalog.carts[1].url, "https://x.y/dl?id=3");
    }

    #[test]
    fn a_cart_lists_the_carts_it_loads_by_name() {
        let sha = "cd".repeat(32);
        let json = format!(
            r#"{{"carts":[{{"url":"ball.p8.png","with":[
                {{"url":"dl?id=7","file":"ball_match.p8.png","sha256":"{sha}"}},
                {{"url":"../../System/slot"}}, {{"url":"x","file":"Store.p8"}},
                {{"url":"BALL.P8.PNG"}}]}}]}}"#
        );
        let catalog = parse(&json, BASE).unwrap();
        assert_eq!(
            catalog.carts[0].with,
            [Extra {
                file: "ball_match.p8.png".into(),
                url: "https://carts.example/store/dl?id=7".into(),
                sha256: Some([0xcd; 32]),
            }]
        );
    }

    #[test]
    fn carts_slot_could_not_save_safely_are_left_out() {
        let json = r#"{"carts":[
            {"url":"a.gba"}, {"url":"../../System/slot.p8/"}, {"url":"x","file":"Store.p8"},
            {"url":"a.p8","sha256":"short"}, {"url":"x","file":"../up.p8"}, {"name":"no url"},
            {"url":"ok.p8"}]}"#;
        let files: Vec<String> = parse(json, BASE)
            .unwrap()
            .carts
            .into_iter()
            .map(|c| c.file)
            .collect();
        assert_eq!(files, ["up.p8", "ok.p8"]);
    }

    #[test]
    fn something_that_is_not_a_catalog_is_refused() {
        assert_eq!(parse("<html>", BASE), Err(Fail::Bad));
        assert_eq!(parse(r#"{"name":"x"}"#, BASE), Err(Fail::Bad));
    }
}
