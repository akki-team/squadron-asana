use crate::asana::{self, text};
use crate::events::{self, Event, Overrides};
use crate::{account, field, json_of, me, now, request, sources};
use serde_json::{Value, json};
use squadron_extension_api::{Account, host};

pub const PAGE: &str = "inbox";
pub const SET: [&str; 8] = ["assigned", "comments", "mentions", "status", "due", "other", "overview", "notify"];
const FIELDS: &str = "created_at,created_by.name,is_read,story_resource_subtype,story.resource_subtype,story.text,story.html_text,work_objects.name,work_objects.resource_type";
const BASIC: &str = "created_at,created_by,created_by.name,is_read,story,story_resource_subtype,work_objects,work_objects.name";

fn load<T: serde::de::DeserializeOwned + Default>(key: &str) -> T {
    host::state_get(key).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn store<T: serde::Serialize>(key: &str, value: &T, keep: bool) {
    let saved = serde_json::to_string(value).unwrap_or_default();
    host::state_set(key, keep.then_some(saved.as_str()));
}

pub fn saved() -> Vec<Event> {
    load("events")
}

fn keep(list: &[Event]) {
    store("events", &list, !list.is_empty());
}

pub fn linked() -> Vec<String> {
    load("linked")
}

pub fn link(folder: &str, on: bool) {
    let mut list = linked();
    list.retain(|f| f != folder);
    if on {
        list.push(folder.to_string());
    }
    store("linked", &list, !list.is_empty());
}

pub fn overrides() -> Overrides {
    load("overrides")
}

pub fn set_override(folder: &str, option: &str, value: Option<bool>) {
    if !SET.contains(&option) {
        return;
    }
    let mut all = overrides();
    let one = all.entry(folder.to_string()).or_default();
    match value {
        Some(v) => one.insert(option.to_string(), v),
        None => one.remove(option),
    };
    all.retain(|_, o| !o.is_empty());
    store("overrides", &all, !all.is_empty());
}

fn off() -> Vec<String> {
    load("accounts-off")
}

pub fn watch(id: &str, on: bool) {
    let mut list = off();
    list.retain(|a| a != id);
    if !on {
        list.push(id.to_string());
    }
    store("accounts-off", &list, !list.is_empty());
}

pub fn options() -> Value {
    serde_json::from_str(&host::options()).unwrap_or_default()
}

pub fn folder_of(projects: &[String]) -> Option<String> {
    linked().into_iter().find(|f| sources(f).iter().any(|s| projects.contains(&s.key)))
}

fn allowed(opts: &Value, ov: &Overrides, e: &Event) -> bool {
    events::resolve(opts, ov, folder_of(&e.projects).as_deref(), events::option_of(&e.kind))
}

fn notifications(account: &Account, workspace: &str) -> Result<Vec<Value>, String> {
    let mut last = String::new();
    for fields in [FIELDS, BASIC] {
        let answer = host::fetch(&request(account, &format!("/users/me/notifications?workspace={workspace}&limit=50&opt_fields={fields}")))?;
        if (200..300).contains(&answer.status) {
            let body: Value = serde_json::from_str(&answer.body).map_err(|e| e.to_string())?;
            return Ok(body["data"].as_array().cloned().unwrap_or_default());
        }
        last = asana::asana_error(answer.status, &answer.body);
        if answer.status != 400 {
            break;
        }
    }
    Err(last)
}

fn check(account: &Account, opts: &Value, ov: &Overrides, known: &[Event]) -> Result<(Vec<Event>, bool), String> {
    let me = me(account)?;
    let first_key = format!("polled:{}", account.id);
    let first = host::state_get(&first_key).is_none();
    let mut raw: Vec<(String, Value)> = Vec::new();
    let mut errors = Vec::new();
    for (ws, ws_name) in &me.workspaces {
        match notifications(account, ws) {
            Ok(list) => raw.extend(list.into_iter().map(|n| (ws.clone(), n))),
            Err(e) => errors.push(format!("{ws_name}: {e}")),
        }
    }
    if raw.is_empty() && !errors.is_empty() {
        return Err(format!("{}: {}", me.email, errors.join(" · ")));
    }
    raw.retain(|(_, n)| {
        let id = format!("{}:{}", account.id, text(&n["gid"]));
        events::task_of(n).is_some() && !known.iter().any(|e| e.id == id)
    });
    let mut asks = Vec::new();
    let mut tasks: Vec<String> = Vec::new();
    for (_, n) in &raw {
        let key = text(&events::task_of(n).map(|t| t["gid"].clone()).unwrap_or_default());
        if asana::gid(&key) && !tasks.contains(&key) {
            tasks.push(key);
        }
    }
    for key in &tasks {
        asks.push(request(account, &format!("/tasks/{key}?opt_fields=memberships.project.name,custom_fields.display_value,custom_fields.representation_type")));
    }
    let stories: Vec<usize> = raw
        .iter()
        .enumerate()
        .filter(|(_, (_, n))| n["story"]["html_text"].is_null() && asana::gid(&text(&n["story"]["gid"])) && text(&n["story_resource_subtype"]) == "comment_added")
        .map(|(i, _)| i)
        .collect();
    for i in &stories {
        asks.push(request(account, &format!("/stories/{}?opt_fields=html_text", text(&raw[*i].1["story"]["gid"]))));
    }
    let answers = host::fetch_many(&asks);
    let found: Vec<Value> = answers.iter().map(|r| json_of(r)["data"].clone()).collect();
    let mut out = Vec::new();
    for (i, (ws, n)) in raw.iter().enumerate() {
        let html = match stories.iter().position(|s| *s == i) {
            Some(at) => text(&found[tasks.len() + at]["html_text"]),
            None => text(&n["story"]["html_text"]),
        };
        let Some(mut e) = events::from_notification(&account.id, ws, n, &html, &me.gid) else { continue };
        if let Some(t) = tasks.iter().position(|k| *k == e.key).map(|t| &found[t]) {
            e.code = asana::code(t);
            e.projects = t["memberships"].as_array().into_iter().flatten().map(|m| text(&m["project"]["gid"])).filter(|g| !g.is_empty()).collect();
        }
        out.push(e);
    }
    out.retain(|e| allowed(opts, ov, e));
    if errors.is_empty() {
        host::state_set(&first_key, Some("1"));
    }
    for e in errors {
        host::log(&e);
    }
    Ok((out, first))
}

pub fn poll() -> Vec<String> {
    let (opts, ov, skip) = (options(), overrides(), off());
    let mut list = saved();
    let mut errors = Vec::new();
    let mut fresh = Vec::new();
    for a in host::accounts().into_iter().filter(|a| !skip.contains(&a.id)) {
        match check(&a, &opts, &ov, &list) {
            Ok((found, first)) => {
                let new = events::merge(&mut list, found, now());
                if !first {
                    fresh.extend(new);
                }
            }
            Err(e) => errors.push(e),
        }
    }
    keep(&list);
    notify(&fresh, &ov);
    errors
}

fn notify(fresh: &[Event], ov: &Overrides) {
    let loud: Vec<&Event> = fresh
        .iter()
        .filter(|e| e.unread && matches!(e.kind.as_str(), "mention" | "assigned"))
        .filter(|e| events::resolve(&Value::Null, ov, folder_of(&e.projects).as_deref(), "notify"))
        .collect();
    if loud.len() >= 3 {
        host::notify("Asana", &format!("{} new for you: {}", loud.len(), events::tally(&loud)));
        return;
    }
    for e in loud {
        let body = if e.text.is_empty() { e.title.clone() } else { e.text.clone() };
        let _ = host::notify_page(&format!("Asana · {}", events::headline(e)), &body, PAGE, Some(&json!({ "account": e.account, "key": e.key }).to_string()));
    }
}

pub fn name_of(folder: &str) -> String {
    folder.trim_end_matches('/').rsplit('/').next().unwrap_or(folder).to_string()
}

pub fn view() -> Value {
    let list: Vec<Value> = saved()
        .into_iter()
        .map(|e| {
            let folder = folder_of(&e.projects);
            let mut v = serde_json::to_value(&e).unwrap_or_default();
            v["folder"] = json!(folder);
            v["project"] = json!(folder.as_deref().map(name_of));
            v
        })
        .collect();
    json!(list)
}

fn waited(result: Result<(), String>) {
    if let Err(e) = result {
        host::log(&format!("set_waiting: {e}"));
    }
}

pub fn publish() {
    let ov = overrides();
    let list = saved();
    let unread: Vec<(&Event, Option<String>)> = list.iter().filter(|e| e.unread).map(|e| (e, folder_of(&e.projects))).collect();
    let shown: Vec<&(&Event, Option<String>)> = unread.iter().filter(|(_, f)| events::resolve(&Value::Null, &ov, f.as_deref(), "overview")).collect();
    for tab in host::project_tabs().unwrap_or_default() {
        let n = unread.iter().filter(|(_, f)| f.as_deref() == Some(tab.dir.as_str())).count();
        host::set_project_badge("tasks", &tab.dir, (n > 0).then(|| n.to_string()).as_deref());
    }
    if shown.is_empty() {
        waited(host::set_waiting(PAGE, 0, None, None));
        host::set_badge(PAGE, (!unread.is_empty()).then(|| unread.len().to_string()).as_deref());
    } else {
        let first = shown[0].1.clone();
        let project = first.filter(|f| shown.iter().all(|(_, g)| g.as_deref() == Some(f.as_str())));
        let detail = events::tally(&shown.iter().map(|(e, _)| *e).collect::<Vec<_>>());
        host::set_badge(PAGE, None);
        waited(host::set_waiting(PAGE, shown.len() as u32, Some(&detail), project.as_deref()));
    }
    let message = json!({ "type": "events", "to": "*", "events": view() }).to_string();
    host::panel_post(PAGE, &message);
    host::panel_post("main", &message);
}

pub fn read(ids: &[String], all: bool, folder: Option<&str>, unread: bool) {
    let mut list = saved();
    for e in list.iter_mut().filter(|e| e.unread != unread) {
        if (all && !unread && folder.is_none_or(|f| folder_of(&e.projects).as_deref() == Some(f))) || ids.contains(&e.id) {
            e.unread = unread;
        }
    }
    keep(&list);
    publish();
}

pub fn every() -> u32 {
    options()["every"].as_str().and_then(|s| s.parse::<u32>().ok()).unwrap_or(2).clamp(1, 60) * 60
}

pub fn ticket_for(account_id: &str, key: &str) -> Result<asana::Ticket, String> {
    crate::ticket(&account(account_id)?, key)
}

pub fn settings() -> Value {
    let ov = overrides();
    let skip = off();
    json!({
        "type": "settings",
        "projects": crate::links().into_iter().map(|mut p| {
            let f = text(&p["folder"]);
            p["overrides"] = json!(ov.get(&f).cloned().unwrap_or_default());
            p
        }).collect::<Vec<_>>(),
        "sites": host::accounts().iter().map(|a| json!({ "id": a.id, "site": field(a, "email"), "on": !skip.contains(&a.id) })).collect::<Vec<_>>(),
        "hidden": host::item_hidden_projects("tasks").unwrap_or_default(),
    })
}
