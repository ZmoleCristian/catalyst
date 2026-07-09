use std::sync::atomic::{AtomicBool, Ordering};

use leptos::prelude::*;
use leptos_router::{
    hooks::{use_location, use_navigate, use_query_map},
    NavigateOptions,
};

use crate::structs::vendored::leptos::QueryDialog;

impl QueryDialog {
    pub fn open(&self) {
        let name = self.name;
        replace_query(move |params| {
            params.upsert("dialog".to_string(), name.to_string());
            params.drop_key("dialog_id");
        });
    }

    pub fn open_with_id(&self, id: i64) {
        let name = self.name;
        replace_query(move |params| {
            params.upsert("dialog".to_string(), name.to_string());
            params.upsert("dialog_id".to_string(), id.to_string());
        });
    }

    pub fn close(&self) {
        replace_query(|params| {
            params.drop_key("dialog");
            params.drop_key("dialog_id");
        });
    }
}

#[track_caller]
pub fn use_query_dialog(name: &'static str) -> QueryDialog {
    let query_map = use_query_map();
    let visible = Memo::new(move |_| query_map.with(|map| map.get_str("dialog").is_some_and(|v| v == name)));
    let id = Memo::new(move |_| query_map.with(|map| parse_dialog_id(map.get_str("dialog_id"))));
    QueryDialog { name, visible, id }
}

fn parse_dialog_id(raw: Option<&str>) -> Option<i64> {
    let s = raw?;
    let Ok(n) = s.parse::<i64>() else {
        return None;
    };
    Some(n)
}

fn map_pairs(map: &leptos_router::params::ParamsMap) -> Vec<(String, String)> {
    let qs = map.to_query_string();
    if qs.is_empty() {
        return Vec::new();
    }
    let trimmed = strip_leading_question(&qs);
    trimmed.split('&').filter(|s| !s.is_empty()).map(decode_pair).collect()
}

fn strip_leading_question(qs: &str) -> &str {
    match qs.strip_prefix('?') {
        Some(rest) => rest,
        None => qs,
    }
}

fn decode_pair(pair: &str) -> (String, String) {
    match pair.split_once('=') {
        Some((k, v)) => (decode(k), decode(v)),
        None => {
            let only = decode(pair);
            (only, String::new())
        }
    }
}

fn decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &s[i + 1..i + 3];
                let Ok(b) = u8::from_str_radix(hex, 16) else {
                    out.push('%');
                    i += 1;
                    continue;
                };
                out.push(b as char);
                i += 3;
            }
            b => {
                out.push(b as char);
                i += 1;
            }
        }
    }
    out
}

fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            other => out.push_str(&format!("%{:02X}", other)),
        }
    }
    out
}

fn replace_query(mutate: impl FnOnce(&mut Vec<(String, String)>)) {
    let location = use_location();
    let pathname = location.pathname.get_untracked();
    let hash = location.hash.get_untracked();
    let mut pairs = map_pairs(&location.query.get_untracked());
    mutate(&mut pairs);

    let qs = render_qs(&pairs);
    let new_url = format!("{}{}{}", pathname, qs, hash);
    do_navigate(&new_url);
}

fn render_qs(pairs: &[(String, String)]) -> String {
    if pairs.is_empty() {
        return String::new();
    }
    let mut qs = String::from("?");
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 {
            qs.push('&');
        }
        qs.push_str(&encode(k));
        qs.push('=');
        qs.push_str(&encode(v));
    }
    qs
}

fn do_navigate(new_url: &str) {
    IS_NAVIGATING.store(true, Ordering::Relaxed);
    let navigate = use_navigate();
    let opts = NavigateOptions {
        replace: true,
        scroll: false,
        resolve: false,
        ..Default::default()
    };
    navigate(new_url, opts);
    IS_NAVIGATING.store(false, Ordering::Relaxed);
}

trait MutVecExt {
    fn upsert(&mut self, key: String, value: String);
    fn drop_key(&mut self, key: &str);
}

impl MutVecExt for Vec<(String, String)> {
    fn upsert(&mut self, key: String, value: String) {
        let mut found = false;
        for slot in self.iter_mut() {
            if slot.0 == key {
                slot.1 = value.clone();
                found = true;
                break;
            }
        }
        if !found {
            self.push((key, value));
        }
    }

    fn drop_key(&mut self, key: &str) {
        self.retain(|pair| pair.0 != key);
    }
}

static IS_NAVIGATING: AtomicBool = AtomicBool::new(false);
