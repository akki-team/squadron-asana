use crate::asana::{markdown, text};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const KEEP_MS: u64 = 14 * 86_400_000;
const CAP: usize = 400;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    pub id: String,
    pub account: String,
    pub kind: String,
    pub key: String,
    #[serde(default)]
    pub code: String,
    pub title: String,
    pub who: String,
    #[serde(default)]
    pub text: String,
    pub at: u64,
    pub unread: bool,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub mentions: Vec<String>,
    #[serde(default)]
    pub projects: Vec<String>,
    #[serde(default)]
    pub workspace: String,
}

pub fn option_of(kind: &str) -> &'static str {
    match kind {
        "assigned" => "assigned",
        "comment" => "comments",
        "mention" => "mentions",
        "done" | "status" => "status",
        "due" => "due",
        _ => "other",
    }
}

pub fn millis(stamp: &str) -> Option<u64> {
    let b = stamp.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| stamp.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hh, mm, ss) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut rest = &stamp[19..];
    let mut ms = 0;
    if let Some(frac) = rest.strip_prefix('.') {
        let digits: String = frac.chars().take_while(char::is_ascii_digit).collect();
        ms = format!("{digits:0<3}")[..3].parse::<i64>().ok()?;
        rest = &frac[digits.len()..];
    }
    let offset = match rest {
        "" | "Z" => 0,
        _ => {
            let sign = if rest.starts_with('-') { -1 } else { 1 };
            let r = rest[1..].replace(':', "");
            sign * (r.get(0..2)?.parse::<i64>().ok()? * 60 + r.get(2..4)?.parse::<i64>().ok()?)
        }
    };
    let (yy, mo) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mo + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hh * 3600 + mm * 60 + ss - offset * 60;
    u64::try_from(secs * 1000 + ms).ok()
}

fn quote(body: &str) -> String {
    let plain = body.replace("**", "").replace("~~", "").replace('`', "");
    let flat = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 200 {
        format!("{}…", flat.chars().take(199).collect::<String>())
    } else {
        flat
    }
}

pub fn kind_of(subtype: &str, html: &str, me: &str) -> &'static str {
    match subtype {
        "comment_added" if !me.is_empty() && html.contains(&format!("data-asana-gid=\"{me}\"")) => "mention",
        "comment_added" => "comment",
        "assigned" => "assigned",
        "marked_complete" => "done",
        s if s.contains("section") || s == "marked_incomplete" || s.contains("added_to_project") => "status",
        s if s.contains("due") || s.contains("overdue") => "due",
        _ => "other",
    }
}

pub fn task_of(n: &Value) -> Option<&Value> {
    n["work_objects"].as_array()?.iter().find(|w| w["resource_type"] == "task" || w["resource_type"].is_null())
}

pub fn from_notification(account: &str, workspace: &str, n: &Value, html: &str, me: &str) -> Option<Event> {
    let task = task_of(n)?;
    let subtype = n["story_resource_subtype"].as_str().or(n["story"]["resource_subtype"].as_str()).unwrap_or_default();
    let kind = kind_of(subtype, html, me);
    let (body, mentions) = if html.is_empty() { (text(&n["story"]["text"]), Vec::new()) } else { markdown(html, &BTreeMap::new()) };
    let said = match kind {
        "comment" | "mention" | "due" | "status" | "done" | "other" => quote(&body),
        _ => String::new(),
    };
    Some(Event {
        id: format!("{account}:{}", text(&n["gid"])),
        account: account.into(),
        kind: kind.into(),
        key: text(&task["gid"]),
        code: String::new(),
        title: text(&task["name"]),
        who: n["created_by"]["name"].as_str().unwrap_or_default().to_string(),
        text: said,
        at: millis(&text(&n["created_at"]))?,
        unread: n["is_read"] != true,
        avatar: String::new(),
        mentions,
        projects: Vec::new(),
        workspace: workspace.into(),
    })
}

pub fn merge(saved: &mut Vec<Event>, found: Vec<Event>, now: u64) -> Vec<Event> {
    let mut fresh = Vec::new();
    for e in found {
        if !saved.iter().any(|s| s.id == e.id) {
            fresh.push(e.clone());
            saved.push(e);
        }
    }
    saved.retain(|e| now.saturating_sub(e.at) < KEEP_MS);
    saved.sort_by_key(|e| std::cmp::Reverse(e.at));
    saved.truncate(CAP);
    fresh.retain(|e| saved.iter().any(|s| s.id == e.id));
    fresh
}

pub type Overrides = BTreeMap<String, BTreeMap<String, bool>>;

pub fn resolve(options: &Value, overrides: &Overrides, folder: Option<&str>, option: &str) -> bool {
    folder
        .and_then(|f| overrides.get(f))
        .and_then(|o| o.get(option).copied())
        .unwrap_or_else(|| options[option].as_bool().unwrap_or(true))
}

pub fn tally(list: &[&Event]) -> String {
    let mut parts = Vec::new();
    for (kind, one, many) in [
        ("mention", "mention", "mentions"),
        ("comment", "comment", "comments"),
        ("assigned", "assigned", "assigned"),
        ("done", "completed", "completed"),
        ("status", "moved", "moved"),
        ("due", "due date", "due dates"),
        ("other", "update", "updates"),
    ] {
        let n = list.iter().filter(|e| e.kind == kind).count();
        if n > 0 {
            parts.push(format!("{n} {}", if n == 1 { one } else { many }));
        }
    }
    let mut out = parts.join(" · ");
    while out.chars().count() > 60 {
        parts.pop();
        out = format!("{}…", parts.join(" · "));
    }
    out
}

pub fn headline(e: &Event) -> String {
    let did = match e.kind.as_str() {
        "mention" => "mentioned you on",
        "comment" => "commented on",
        "assigned" => "assigned you",
        "done" => "completed",
        "due" => "changed the due date of",
        _ => "updated",
    };
    let name = if e.code.is_empty() { e.title.chars().take(60).collect::<String>() } else { e.code.clone() };
    format!("{} {did} {name}", if e.who.is_empty() { "Asana" } else { &e.who })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn asana_dates_become_utc_millis() {
        assert_eq!(millis("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(millis("2026-12-01T09:00:00Z"), Some(1_796_115_600_000));
        assert_eq!(millis("2024-02-29T23:59:59.999-05:00"), Some(1_709_269_199_999));
        assert_eq!(millis("bad"), None);
    }

    fn note(subtype: &str, read: bool) -> Value {
        json!({
            "gid": "n1", "created_at": "2026-12-01T09:00:00.000Z", "is_read": read,
            "story_resource_subtype": subtype,
            "created_by": { "gid": "8", "name": "Grace Hopper" },
            "story": { "gid": "s1", "resource_subtype": subtype, "text": "changed the due date to Dec 11" },
            "work_objects": [{ "gid": "1209", "resource_type": "task", "name": "Checkout fails" }]
        })
    }

    #[test]
    fn notifications_become_events() {
        let mention = "<body><a data-asana-type=\"user\" data-asana-gid=\"9\">@Ada Lovelace</a> the  retry</body>";
        let e = from_notification("a1", "w1", &note("comment_added", false), mention, "9").unwrap();
        assert_eq!((e.id.as_str(), e.kind.as_str(), e.key.as_str(), e.who.as_str()), ("a1:n1", "mention", "1209", "Grace Hopper"));
        assert_eq!(e.text, "@Ada Lovelace the retry");
        assert_eq!(e.mentions, ["Ada Lovelace"]);
        assert!(e.unread);
        let c = from_notification("a1", "w1", &note("comment_added", true), "<body>Hi</body>", "9").unwrap();
        assert_eq!((c.kind.as_str(), c.unread), ("comment", false));
        let d = from_notification("a1", "w1", &note("due_date_changed", false), "", "9").unwrap();
        assert_eq!((d.kind.as_str(), d.text.as_str()), ("due", "changed the due date to Dec 11"));
        assert_eq!(kind_of("assigned", "", "9"), "assigned");
        assert_eq!(kind_of("section_changed", "", "9"), "status");
        assert_eq!(kind_of("marked_complete", "", "9"), "done");
        assert_eq!(kind_of("liked", "", "9"), "other");
        let mut project = note("added_to_project", false);
        project["work_objects"] = json!([{ "gid": "1", "resource_type": "project", "name": "Web" }]);
        assert!(from_notification("a1", "w1", &project, "", "9").is_none());
        assert_eq!(headline(&e), "Grace Hopper mentioned you on Checkout fails");
    }

    fn event(id: &str, at: u64) -> Event {
        Event {
            id: id.into(),
            account: "a".into(),
            kind: "comment".into(),
            key: "1".into(),
            code: String::new(),
            title: String::new(),
            who: String::new(),
            text: String::new(),
            at,
            unread: true,
            avatar: String::new(),
            mentions: Vec::new(),
            projects: Vec::new(),
            workspace: String::new(),
        }
    }

    #[test]
    fn merge_keeps_known_events_and_prunes_old_ones() {
        let now = KEEP_MS + 1000;
        let mut saved = vec![
            {
                let mut e = event("x", now - 10);
                e.unread = false;
                e
            },
            event("old", 500),
        ];
        let fresh = merge(&mut saved, vec![event("x", now - 10), event("y", now - 5)], now);
        assert_eq!(fresh.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["y"]);
        assert_eq!(saved.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["y", "x"]);
        assert!(!saved[1].unread);
    }

    #[test]
    fn overrides_win_over_general_options() {
        let options = json!({ "assigned": true, "due": false });
        let mut overrides = Overrides::new();
        overrides.insert("/web".into(), BTreeMap::from([("assigned".to_string(), false)]));
        assert!(!resolve(&options, &overrides, Some("/web"), "assigned"));
        assert!(resolve(&options, &overrides, Some("/pay"), "assigned"));
        assert!(!resolve(&options, &overrides, None, "due"));
        overrides.insert("/web".into(), BTreeMap::from([("overview".to_string(), false)]));
        assert!(!resolve(&Value::Null, &overrides, Some("/web"), "overview"));
        assert!(resolve(&Value::Null, &overrides, Some("/pay"), "overview"));
    }

    #[test]
    fn tally_fits_in_sixty_characters() {
        let many: Vec<Event> = (0..1400)
            .map(|i| {
                let mut e = event(&i.to_string(), 0);
                e.kind = ["mention", "comment", "assigned", "done", "status", "due", "other"][i % 7].into();
                e
            })
            .collect();
        assert!(tally(&many.iter().collect::<Vec<_>>()).chars().count() <= 60);
        let two = [event("a", 0), event("b", 0)];
        assert_eq!(tally(&two.iter().collect::<Vec<_>>()), "2 comments");
    }
}
