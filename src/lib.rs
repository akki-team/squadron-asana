mod asana;
mod events;
mod inbox;

use asana::{Reference, text};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Account, Agent, Extension, Request, Response, host, squadron_extension};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

struct Asana;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Source {
    account: String,
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    workspace: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct Me {
    gid: String,
    name: String,
    email: String,
    workspaces: Vec<(String, String)>,
}

fn field(account: &Account, name: &str) -> String {
    account.fields.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn account(id: &str) -> Result<Account, String> {
    host::accounts()
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| "This Asana account is no longer in Settings › Extensions.".into())
}

fn request(account: &Account, path: &str) -> Request {
    Request {
        method: "GET".into(),
        url: format!("{}{path}", asana::API),
        headers: vec![
            ("Authorization".into(), format!("Bearer {{{{{}.token}}}}", account.id)),
            ("Accept".into(), "application/json".into()),
        ],
        body: None,
    }
}

fn json_of(r: &Result<Response, String>) -> Value {
    r.as_ref()
        .ok()
        .filter(|a| (200..300).contains(&a.status))
        .and_then(|a| serde_json::from_str::<Value>(&a.body).ok())
        .unwrap_or_default()
}

fn call(account: &Account, path: &str) -> Result<Value, String> {
    let answer = host::fetch(&request(account, path))?;
    if !(200..300).contains(&answer.status) {
        return Err(asana::asana_error(answer.status, &answer.body));
    }
    serde_json::from_str(&answer.body).map_err(|e| e.to_string())
}

fn all(account: &Account, path: &str, cap: usize) -> Result<(Vec<Value>, bool), String> {
    let mut found = Vec::new();
    let mut offset: Option<String> = None;
    let sep = if path.contains('?') { '&' } else { '?' };
    loop {
        let page = call(account, &format!("{path}{sep}limit=100{}", offset.as_ref().map(|o| format!("&offset={o}")).unwrap_or_default()))?;
        found.extend(page["data"].as_array().cloned().unwrap_or_default());
        offset = page["next_page"]["offset"].as_str().map(str::to_string);
        if offset.is_none() {
            return Ok((found, false));
        }
        if found.len() >= cap {
            return Ok((found, true));
        }
    }
}

fn sources(project: &str) -> Vec<Source> {
    host::state_get(&format!("sources:{project}")).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn me(account: &Account) -> Result<Me, String> {
    let key = format!("me:{}", account.id);
    if let Some(found) = host::state_get(&key).and_then(|s| serde_json::from_str::<Me>(&s).ok()) {
        return Ok(found);
    }
    let found = me_of(&call(account, "/users/me?opt_fields=name,email,workspaces.name")?);
    host::state_set(&key, Some(&serde_json::to_string(&found).map_err(|e| e.to_string())?));
    Ok(found)
}

fn me_of(body: &Value) -> Me {
    let d = &body["data"];
    Me {
        gid: text(&d["gid"]),
        name: text(&d["name"]),
        email: text(&d["email"]),
        workspaces: d["workspaces"].as_array().into_iter().flatten().map(|w| (text(&w["gid"]), text(&w["name"]))).collect(),
    }
}

#[derive(Serialize)]
struct Sprint {
    tickets: Vec<asana::Summary>,
    sprints: Vec<String>,
    columns: Vec<String>,
    errors: Vec<String>,
    denied: Vec<String>,
}

fn sprint(project: &str) -> Sprint {
    let since = asana::iso(now().saturating_sub(7 * 86_400_000));
    let (mut tickets, mut sprints, mut columns, mut errors, mut denied) = (Vec::<asana::Summary>::new(), Vec::new(), Vec::<String>::new(), Vec::new(), Vec::new());
    for s in sources(project).into_iter().filter(|s| asana::gid(&s.key)) {
        sprints.push(s.name.clone());
        let found = account(&s.account).and_then(|a| {
            let me = me(&a).map(|m| m.gid).unwrap_or_default();
            let sections = all(&a, &format!("/projects/{}/sections?opt_fields=name", s.key), 500)?.0;
            let (tasks, _) = all(&a, &format!("/tasks?project={}&completed_since={since}&opt_fields={}", s.key, asana::LIST_FIELDS), 2000)?;
            Ok((a.id.clone(), me, sections, tasks))
        });
        match found {
            Ok((id, me, sections, tasks)) => {
                for name in sections.iter().map(|x| text(&x["name"])) {
                    if !name.is_empty() && !columns.contains(&name) {
                        columns.push(name);
                    }
                }
                for t in &tasks {
                    let summary = asana::summary(t, &id, &me, &s.key);
                    if let Some(known) = tickets.iter_mut().find(|k| k.key == summary.key) {
                        for p in summary.projects {
                            if !known.projects.contains(&p) {
                                known.projects.push(p);
                            }
                        }
                    } else {
                        tickets.push(summary);
                    }
                }
            }
            Err(e) if e.starts_with("Asana refused: ") || e.starts_with("Asana did not find") => denied.push(format!("{}:{}", s.account, s.key)),
            Err(e) => errors.push(format!("{}: {e}", s.name)),
        }
    }
    Sprint { tickets, sprints, columns, errors, denied }
}

fn ticket(account: &Account, key: &str) -> Result<asana::Ticket, String> {
    if !asana::gid(key) {
        return Err(format!("{key} is not an Asana task id."));
    }
    let asks = [
        request(account, &format!("/tasks/{key}?opt_fields={}", asana::TASK_FIELDS)),
        request(account, &format!("/tasks/{key}/subtasks?limit=100&opt_fields={}", asana::SUBTASK_FIELDS)),
        request(account, &format!("/tasks/{key}/stories?limit=100&opt_fields={}", asana::STORY_FIELDS)),
        request(account, &format!("/attachments?parent={key}&limit=100&opt_fields={}", asana::FILE_FIELDS)),
    ];
    let answers = host::fetch_many(&asks);
    let task = match &answers[0] {
        Ok(a) if (200..300).contains(&a.status) => serde_json::from_str::<Value>(&a.body).map_err(|e| e.to_string())?,
        Ok(a) => return Err(asana::asana_error(a.status, &a.body)),
        Err(e) => return Err(e.clone()),
    };
    let first = json_of(&answers[2]);
    let mut stories = first["data"].as_array().cloned().unwrap_or_default();
    if let Some(offset) = first["next_page"]["offset"].as_str()
        && let Ok((more, _)) = all(account, &format!("/tasks/{key}/stories?offset={offset}&opt_fields={}", asana::STORY_FIELDS), 900)
    {
        stories.extend(more);
    }
    Ok(asana::ticket(&task["data"], &json_of(&answers[1])["data"], &stories, &json_of(&answers[3])["data"], &account.id))
}

fn ordered(project: &str) -> Vec<Account> {
    let linked: Vec<String> = sources(project).into_iter().map(|s| s.account).collect();
    let mut list = host::accounts();
    list.sort_by_key(|a| !linked.contains(&a.id));
    list
}

fn find(project: &str, input: &str) -> Result<(Account, String), String> {
    let reference = asana::reference(input).ok_or_else(|| format!("“{input}” is not an Asana task: give its URL, its id or its custom ID like WEB-41."))?;
    let accounts = ordered(project);
    if accounts.is_empty() {
        return Err("Add an Asana account in Settings › Extensions › Asana.".into());
    }
    let mut last = String::new();
    for a in accounts {
        match &reference {
            Reference::Id(id) => match call(&a, &format!("/tasks/{id}?opt_fields=name")) {
                Ok(_) => return Ok((a, id.clone())),
                Err(e) => last = e,
            },
            Reference::Custom(custom) => {
                for (ws, _) in me(&a).map(|m| m.workspaces).unwrap_or_default() {
                    match call(&a, &format!("/workspaces/{ws}/tasks/custom_id/{custom}?opt_fields=name")) {
                        Ok(found) => return Ok((a, text(&found["data"]["gid"]))),
                        Err(e) => last = e,
                    }
                }
            }
        }
    }
    Err(if last.is_empty() { format!("No Asana account sees {input}.") } else { format!("No Asana account sees {input}: {last}") })
}

fn search(project: &str, query: &str, mine: bool, completed: Option<bool>) -> Result<String, String> {
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let q: String = query.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    for a in ordered(project) {
        let me = match me(&a) {
            Ok(me) => me,
            Err(e) => {
                notes.push(format!("{}: {e}", field(&a, "email")));
                continue;
            }
        };
        for (ws, ws_name) in &me.workspaces {
            let mut path = format!("/workspaces/{ws}/tasks/search?text={q}&limit=100&sort_by=modified_at&opt_fields={}", asana::LIST_FIELDS);
            if mine {
                path.push_str("&assignee.any=me");
            }
            if let Some(c) = completed {
                path.push_str(&format!("&completed={c}"));
            }
            let (list, quick) = match call(&a, &path) {
                Ok(found) => (found["data"].as_array().cloned().unwrap_or_default(), false),
                Err(e) if e.starts_with("This needs a paid") => match call(&a, &format!("/workspaces/{ws}/typeahead?resource_type=task&query={q}&count=100&opt_fields={}", asana::LIST_FIELDS)) {
                    Ok(found) => (found["data"].as_array().cloned().unwrap_or_default(), true),
                    Err(e) => {
                        notes.push(format!("{ws_name}: {e}"));
                        continue;
                    }
                },
                Err(e) => {
                    notes.push(format!("{ws_name}: {e}"));
                    continue;
                }
            };
            let found: Vec<asana::Summary> = list
                .iter()
                .map(|t| asana::summary(t, &a.id, &me.gid, ""))
                .filter(|t| !quick || ((!mine || t.mine) && completed.is_none_or(|c| t.completed == c)))
                .collect();
            if found.is_empty() {
                continue;
            }
            out.push(format!("## {ws_name} ({}){}", me.email, if quick { " · quick search, this workspace has no advanced search" } else { "" }));
            out.extend(found.iter().map(asana::summary_line));
        }
    }
    if out.is_empty() {
        if !notes.is_empty() {
            return Err(notes.join("\n"));
        }
        return Ok("No task matches.".into());
    }
    Ok(out.into_iter().chain(notes).collect::<Vec<_>>().join("\n"))
}

fn projects(account: &Account) -> Result<Vec<Value>, String> {
    let me = me(account)?;
    let mut found = Vec::new();
    for (ws, ws_name) in &me.workspaces {
        let (list, _) = all(account, &format!("/projects?workspace={ws}&archived=false&opt_fields=name,team.name,color"), 2000)?;
        found.extend(list.iter().map(|p| json!({ "key": text(&p["gid"]), "name": text(&p["name"]), "team": text(&p["team"]["name"]), "workspace": ws_name, "color": asana::color(&text(&p["color"])) })));
    }
    Ok(found)
}

fn mentions(dir: &str) -> BTreeMap<String, u32> {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        host::exec("git", &args, Some(dir)).ok().filter(|o| o.code == 0).map(|o| o.stdout).unwrap_or_default()
    };
    let mut found = BTreeMap::new();
    for line in run(&["log", "-300", "--format=%s %b%x00"]).split('\0') {
        for key in asana::projects_in(line) {
            *found.entry(key).or_default() += 1;
        }
    }
    found
}

fn download_url(account: &Account, id: &str) -> Result<(String, String), String> {
    if !asana::gid(id) {
        return Err("Invalid attachment.".into());
    }
    let found = call(account, &format!("/attachments/{id}?opt_fields=name,download_url,host"))?;
    let url = text(&found["data"]["download_url"]);
    if !url.starts_with("https://") {
        return Err("Asana gives no file for this attachment: open it in Asana.".into());
    }
    Ok((url, text(&found["data"]["name"])))
}

fn plain(account: &Account, url: &str) -> Request {
    if url.starts_with("https://app.asana.com/") {
        return Request { url: url.into(), ..request(account, "") };
    }
    Request { method: "GET".into(), url: url.into(), headers: vec![], body: None }
}

fn unreachable(url: &str, error: String) -> String {
    let host = url.strip_prefix("https://").and_then(|r| r.split(['/', '?']).next()).unwrap_or_default();
    if error.contains("not allowed") || error.contains("permission") || error.contains("network") {
        format!("Asana keeps this file on {host}, which the extension cannot reach yet.")
    } else {
        error
    }
}

fn picture(account: &Account, id: &str) -> Result<String, String> {
    let (url, _) = download_url(account, id)?;
    let answer = host::fetch_bytes(&plain(account, &url)).map_err(|e| unreachable(&url, e))?;
    if answer.status != 200 {
        return Err(format!("The file answered {}.", answer.status));
    }
    Ok(data_url(&answer))
}

fn avatar(url: &str) -> Result<String, String> {
    if !url.starts_with("https://") {
        return Err("Invalid photo.".into());
    }
    let answer = host::fetch_bytes(&Request { method: "GET".into(), url: url.into(), headers: vec![], body: None })?;
    if answer.status != 200 {
        return Err(format!("Photo answered {}.", answer.status));
    }
    Ok(data_url(&answer))
}

fn data_url(answer: &host::BytesResponse) -> String {
    let mime = answer
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.split(';').next().unwrap_or_default().trim().to_string())
        .filter(|m| m.starts_with("image/"))
        .unwrap_or_else(|| "image/png".into());
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&answer.body))
}

fn save(account: &Account, id: &str, name: &str) -> Result<String, String> {
    let (url, _) = download_url(account, id)?;
    let saved = host::download(&plain(account, &url), &format!("attachments/{}/{id}/{}", account.id, asana::file_name(name))).map_err(|e| unreachable(&url, e))?;
    if !(200..300).contains(&saved.status) {
        return Err(format!("The file answered {}.", saved.status));
    }
    Ok(saved.path)
}

fn brief(dir: &str, context: &str) -> Result<(String, String), String> {
    let args: Vec<String> = ["-p", "--model", "haiku", "--output-format", "json", "--tools", "", "--strict-mcp-config", "--no-session-persistence", "--append-system-prompt", asana::BRIEF]
        .iter()
        .map(|a| a.to_string())
        .collect();
    let out = host::exec_input("claude", &args, Some(dir), context)?;
    let (prompt, goal) = asana::brief(&out.stdout).ok_or_else(|| {
        let err = out.stderr.trim();
        if err.is_empty() { "Haiku did not answer.".to_string() } else { err.to_string() }
    })?;
    let goal = if inbox::options()["goal"].as_bool().unwrap_or(true) { goal } else { String::new() };
    Ok((prompt, goal))
}

#[derive(Serialize, Deserialize)]
struct Draft {
    account: String,
    key: String,
    project: String,
    dir: String,
}

fn draft(id: &str) -> Option<Draft> {
    host::state_get(&format!("draft:{id}")).and_then(|s| serde_json::from_str(&s).ok())
}

fn launches(project: &str) -> BTreeMap<String, Vec<asana::Launch>> {
    host::state_get(&format!("launched:{project}")).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn keep_launches(project: &str, list: &BTreeMap<String, Vec<asana::Launch>>) {
    let saved = serde_json::to_string(list).unwrap_or_default();
    host::state_set(&format!("launched:{project}"), (!list.is_empty()).then_some(saved.as_str()));
}

fn launched(project: &str) -> BTreeMap<String, Vec<asana::Launched>> {
    let Ok(all) = host::all_agents() else {
        return BTreeMap::new();
    };
    let live: Vec<asana::Live> = all
        .into_iter()
        .map(|a| asana::Live { id: a.id, name: a.name, status: a.status, waiting: a.waiting, tool: a.tool, error: a.error, archived: a.archived, since: a.since })
        .collect();
    let branches = host::agents().unwrap_or_default().into_iter().filter_map(|s| Some((s.agent.id, s.branch?))).collect();
    let (kept, shown) = asana::resolve(launches(project), &live, &branches, now());
    keep_launches(project, &kept);
    shown
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

fn words(en: &str, fr: &str) -> Value {
    json!({ "en": en, "fr": fr })
}

fn choices(chosen: &[String]) -> Value {
    json!({
        "label": words("Context given to Haiku and to the agent", "Contexte donné à Haiku et à l’agent"),
        "items": asana::FIELDS.iter().map(|(id, en, fr)| json!({ "id": id, "label": words(en, fr), "on": chosen.iter().any(|c| c == id) })).collect::<Vec<_>>(),
    })
}

fn prepare(id: &str, chosen: &[String]) {
    let Some(d) = draft(id) else { return };
    let update = match account(&d.account).and_then(|a| ticket(&a, &d.key)) {
        Err(e) => json!({ "status": { "state": "error", "text": e } }),
        Ok(found) => {
            let context = asana::context_with(&found, chosen);
            match brief(&d.dir, &context) {
                Ok((text, goal)) => {
                    let mut update = json!({ "text": text, "context": context, "status": { "state": "done", "text": words("Instructions prepared by Haiku", "Consigne préparée par Haiku") } });
                    if !goal.is_empty() {
                        update["goal"] = json!(goal);
                    }
                    update
                }
                Err(e) => json!({ "context": context, "status": { "state": "error", "text": e } }),
            }
        }
    };
    host::update_new_agent(id, &update.to_string());
}

fn chip(code: &str, title: &str) -> String {
    if !code.is_empty() {
        return code.to_string();
    }
    let short: String = title.chars().take(28).collect();
    if short.chars().count() < title.chars().count() { format!("{}…", short.trim_end()) } else { short }
}

fn launch(agent: Option<&str>, project: &str, dir: &str, account: &Account, key: &str) -> Result<(), String> {
    let found = ticket(account, key)?;
    let all: Vec<String> = asana::FIELDS.iter().map(|f| f.0.to_string()).collect();
    let draft = json!({
        "name": format!("{} {}", found.code, found.title).trim(),
        "link": { "key": chip(&found.code, &found.title), "title": found.title, "url": found.url },
        "choices": choices(&all),
        "status": { "state": "running", "text": words("Haiku is preparing the instructions…", "Haiku prépare la consigne…") },
    })
    .to_string();
    let id = match agent {
        Some(agent) => host::open_new_agent(agent, &draft),
        None => host::open_new_agent_in(project, &draft)?,
    };
    let saved = Draft { account: account.id.clone(), key: key.to_string(), project: project.to_string(), dir: dir.to_string() };
    host::state_set(&format!("draft:{id}"), Some(&serde_json::to_string(&saved).map_err(|e| e.to_string())?));
    prepare(&id, &all);
    Ok(())
}

fn check(account: &Account) -> Result<String, String> {
    let fail = |title: Value, detail: Value, field: Option<&str>| json!({ "title": title, "detail": detail, "field": field }).to_string();
    let answer = host::fetch(&request(account, "/users/me?opt_fields=name,email,workspaces.name")).map_err(|_| {
        fail(
            words("Could not reach Asana", "Impossible de joindre Asana"),
            words("Asana did not answer. Check your connection, then test again.", "Asana n’a pas répondu. Vérifiez votre connexion, puis testez à nouveau."),
            None,
        )
    })?;
    if answer.status == 401 || answer.status == 403 {
        return Err(fail(
            words("Asana refused this token", "Asana refuse ce jeton"),
            words(
                "The token may be wrong, expired or revoked: create a new one and paste it here.",
                "Le jeton est peut-être faux, expiré ou révoqué\u{a0}: créez-en un nouveau et collez-le ici.",
            ),
            Some("token"),
        ));
    }
    if answer.status != 200 {
        return Err(asana::asana_error(answer.status, &answer.body));
    }
    let me = me_of(&serde_json::from_str(&answer.body).unwrap_or_default());
    let typed = field(account, "email");
    if !me.email.eq_ignore_ascii_case(typed.trim()) {
        return Err(fail(
            words(&format!("This token belongs to {}", me.email), &format!("Ce jeton appartient à {}", me.email)),
            words("Type the email of the account the token belongs to.", "Saisissez l’e-mail du compte auquel appartient le jeton."),
            Some("email"),
        ));
    }
    let probes: Vec<Request> = me.workspaces.iter().map(|(ws, _)| request(account, &format!("/users/me/notifications?workspace={ws}&limit=1"))).collect();
    let inbox = host::fetch_many(&probes).iter().filter(|r| r.as_ref().is_ok_and(|a| a.status == 200)).count();
    let names = me.workspaces.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", ");
    let (en, fr) = if inbox == me.workspaces.len() {
        ("Inbox OK", "boîte de réception OK")
    } else if inbox == 0 {
        ("inbox unavailable", "boîte de réception indisponible")
    } else {
        ("inbox partly available", "boîte de réception en partie disponible")
    };
    if host::accounts().iter().any(|a| a.id == account.id) {
        host::state_set(&format!("me:{}", account.id), Some(&serde_json::to_string(&me).unwrap_or_default()));
    }
    Ok(json!({
        "text": words(&format!("Connected as {}", me.name), &format!("Connecté en tant que {}", me.name)),
        "detail": words(&format!("{names} · {en}"), &format!("{names} · {fr}")),
    })
    .to_string())
}

fn place_button() {
    for t in host::project_tabs().unwrap_or_default() {
        let on = !sources(&t.dir).is_empty();
        if on != inbox::linked().contains(&t.dir) {
            inbox::link(&t.dir, on);
        }
    }
    let _ = host::set_item_projects("tasks", &inbox::linked());
}

fn save_sources(folder: &str, list: &Value) -> Result<Vec<Source>, String> {
    let list: Vec<Source> = serde_json::from_value(list.clone()).map_err(|e| e.to_string())?;
    let list: Vec<Source> = list.into_iter().filter(|s| asana::gid(&s.key)).collect();
    let saved = serde_json::to_string(&list).map_err(|e| e.to_string())?;
    host::state_set(&format!("sources:{folder}"), (!list.is_empty()).then_some(saved.as_str()));
    inbox::link(folder, !list.is_empty());
    if !list.is_empty() {
        let _ = host::set_project_item_hidden("tasks", folder, false);
    }
    place_button();
    inbox::publish();
    post(json!({ "type": "changed", "to": "*" }));
    host::panel_post(inbox::PAGE, &json!({ "type": "changed", "to": "*" }).to_string());
    Ok(list)
}

fn asana_projects(account_id: &str, folder: &str) -> Result<Value, String> {
    let found = projects(&account(account_id)?)?;
    let mentions = if folder.is_empty() { BTreeMap::new() } else { mentions(folder) };
    Ok(json!({ "type": "projects", "account": account_id, "projects": found, "mentions": mentions }))
}

fn links() -> Vec<Value> {
    let mut list: Vec<Value> = host::project_tabs().unwrap_or_default().into_iter().map(|t| json!({ "folder": t.dir, "name": t.name, "color": t.color })).collect();
    for f in inbox::linked() {
        if !list.iter().any(|p| p["folder"] == f.as_str()) {
            list.push(json!({ "folder": f, "name": inbox::name_of(&f), "color": null }));
        }
    }
    for p in &mut list {
        p["sources"] = json!(sources(&text(&p["folder"])));
    }
    list
}

fn accounts_view() -> Vec<Value> {
    host::accounts()
        .iter()
        .map(|a| {
            let me = me(a).unwrap_or_default();
            json!({ "id": a.id, "email": field(a, "email"), "user": me.name, "site": field(a, "email") })
        })
        .collect()
}

fn post(message: Value) {
    host::panel_post("main", &message.to_string());
}

fn folder_for(account: &Account, key: &str) -> Option<String> {
    let found = call(account, &format!("/tasks/{key}?opt_fields=memberships.project.name")).ok()?;
    let projects: Vec<String> = found["data"]["memberships"].as_array().into_iter().flatten().map(|m| text(&m["project"]["gid"])).collect();
    inbox::folder_of(&projects)
}

fn page_answer(to: &str, kind: &str, message: &Value) -> Result<Value, String> {
    let text = |k: &str| message[k].as_str().unwrap_or_default().to_string();
    Ok(match kind {
        "ready" => json!({
            "type": "init",
            "page": true,
            "accounts": accounts_view(),
            "events": inbox::view(),
            "place": host::state_get("place:page").and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(json!({})),
        }),
        "place" => {
            let place = &message["place"];
            let saved = place.to_string();
            let keep = place.is_object() && saved.len() < 1_000;
            host::state_set("place:page", keep.then_some(saved.as_str()));
            json!({ "type": "place" })
        }
        "read" => {
            let ids: Vec<String> = message["ids"].as_array().into_iter().flatten().map(asana::text).collect();
            inbox::read(&ids, message["all"] == true, None, message["unread"] == true);
            json!({ "type": "read" })
        }
        "ticket" => {
            let found = inbox::ticket_for(&text("account"), &text("key"))?;
            let folder = inbox::folder_of(&found.projects);
            let mut found = serde_json::to_value(found).map_err(|e| e.to_string())?;
            found["folder"] = json!(folder);
            json!({ "type": "ticket", "ticket": found })
        }
        "thumb" => json!({ "type": "thumb", "id": text("id"), "url": picture(&account(&text("account"))?, &text("id"))? }),
        "avatar" => json!({ "type": "avatar", "src": text("src"), "url": avatar(&text("src"))? }),
        "image" => json!({ "type": "image", "id": text("id"), "url": picture(&account(&text("account"))?, &text("id"))? }),
        "open" => {
            host::open_file(&save(&account(&text("account"))?, &text("id"), &text("name"))?)?;
            json!({ "type": "opened", "id": text("id") })
        }
        "peers" => {
            let folder = folder_for(&account(&text("account"))?, &text("key")).unwrap_or_default();
            let list = host::agents()?;
            json!({ "type": "peers", "agents": list.iter().filter(|a| a.agent.project == folder).map(|a| json!({ "id": a.agent.id, "name": a.agent.name, "status": a.status, "since": a.since })).collect::<Vec<_>>() })
        }
        "send" => {
            host::show_agent(&text("agent"))?;
            let found = inbox::ticket_for(&text("account"), &text("key"))?;
            host::insert_prompt(&text("agent"), &asana::context(&found));
            json!({ "type": "sent", "key": found.key })
        }
        "links" => json!({ "type": "links", "projects": links() }),
        "projects" => asana_projects(&text("account"), &text("folder"))?,
        "sources" => {
            save_sources(&text("folder"), &message["sources"])?;
            json!({ "type": "links", "projects": links() })
        }
        "launch" => {
            let a = account(&text("account"))?;
            let folder = folder_for(&a, &text("key")).ok_or("No Squadron project follows this Asana project.")?;
            launch(None, &folder, &folder, &a, &text("key"))?;
            json!({ "type": "launch", "key": text("key") })
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
    .map(|mut v| {
        v["to"] = json!(to);
        v
    })
}

fn settings_answer(message: &Value) -> Value {
    match message["type"].as_str().unwrap_or_default() {
        "projects" => {
            return asana_projects(&text(&message["account"]), &text(&message["folder"]))
                .unwrap_or_else(|e| json!({ "type": "error", "for": "projects", "account": message["account"], "message": e }));
        }
        "sources" => {
            if let Err(e) = save_sources(&text(&message["folder"]), &message["sources"]) {
                return json!({ "type": "error", "for": "sources", "message": e });
            }
        }
        "mentions" => return json!({ "type": "mentions", "folder": message["folder"], "mentions": mentions(&text(&message["folder"])) }),
        "show" => {
            for f in message["folders"].as_array().into_iter().flatten().map(text) {
                if let Err(e) = host::set_project_item_hidden("tasks", &f, false) {
                    return json!({ "type": "error", "for": "show", "message": e });
                }
            }
        }
        "override" => inbox::set_override(&text(&message["folder"]), &text(&message["option"]), message["value"].as_bool()),
        "site" => {
            inbox::watch(&text(&message["id"]), message["on"] != false);
            host::set_timer(10);
        }
        _ => {}
    }
    inbox::publish();
    inbox::settings()
}

fn tick() {
    for e in inbox::poll() {
        host::log(&e);
    }
    inbox::publish();
    host::set_timer(inbox::every());
}

fn answer(to: &str, kind: &str, agent: &Agent, message: &Value) -> Result<Value, String> {
    let text = |k: &str| message[k].as_str().unwrap_or_default().to_string();
    Ok(match kind {
        "ready" => {
            place_button();
            if let Some(p) = host::state_get("pending").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
                host::state_set("pending", None);
                if p["agent"] == agent.id.as_str()
                    && now().saturating_sub(p["at"].as_u64().unwrap_or(0)) < 20_000
                    && let Ok(found) = account(&asana::text(&p["account"])).and_then(|a| ticket(&a, &asana::text(&p["key"])))
                {
                    host::insert_prompt(&agent.id, &asana::context(&found));
                }
            }
            json!({
                "type": "init",
                "project": agent.project,
                "agent": agent.id,
                "events": inbox::view(),
                "accounts": accounts_view(),
                "sources": sources(&agent.project),
                "launched": launched(&agent.project),
                "view": host::state_get("view").unwrap_or_else(|| "list".into()),
                "rail": host::state_get("rail").as_deref() != Some("off"),
                "order": host::state_get(&format!("order:{}", agent.project)).and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(json!([])),
                "filters": host::state_get(&format!("filters:{}", agent.project)).and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(json!({})),
                "place": host::state_get(&format!("place:{}", agent.project)).and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(json!({})),
            })
        }
        "read" => {
            let ids: Vec<String> = message["ids"].as_array().into_iter().flatten().map(asana::text).collect();
            inbox::read(&ids, message["all"] == true, Some(&agent.project), message["unread"] == true);
            json!({ "type": "read" })
        }
        "peers" => {
            let list = host::agents()?;
            json!({ "type": "peers", "agents": list.iter().filter(|a| a.agent.project == agent.project && a.agent.id != agent.id).map(|a| json!({ "id": a.agent.id, "name": a.agent.name, "status": a.status, "since": a.since })).collect::<Vec<_>>() })
        }
        "send" => {
            let to = text("agent");
            host::state_set("pending", Some(&json!({ "agent": to, "account": text("account"), "key": text("key"), "at": now() }).to_string()));
            if let Err(e) = host::show_agent(&to) {
                host::state_set("pending", None);
                return Err(e);
            }
            json!({ "type": "sent", "key": text("key") })
        }
        "filters" | "place" => {
            let value = &message[kind];
            let saved = value.to_string();
            let keep = value.is_object() && saved.len() < 20_000;
            host::state_set(&format!("{kind}:{}", agent.project), keep.then_some(saved.as_str()));
            json!({ "type": kind })
        }
        "rail" => {
            let on = message["on"].as_bool().unwrap_or(true);
            host::state_set("rail", (!on).then_some("off"));
            json!({ "type": "rail", "on": on })
        }
        "order" => {
            let order: Vec<String> = message["order"].as_array().into_iter().flatten().map(asana::text).filter(|s| !s.is_empty()).take(100).collect();
            let saved = serde_json::to_string(&order).map_err(|e| e.to_string())?;
            host::state_set(&format!("order:{}", agent.project), (!order.is_empty()).then_some(saved.as_str()));
            json!({ "type": "order", "order": order })
        }
        "view" => {
            let view = if text("view") == "board" { "board" } else { "list" };
            host::state_set("view", Some(view));
            json!({ "type": "view", "view": view })
        }
        "resume" => match host::show_agent(&text("agent")) {
            Err(e) if !e.contains("waits a second") => return Err(e),
            _ => json!({ "type": "resumed" }),
        },
        "agents" => json!({ "type": "agents", "launched": launched(&agent.project) }),
        "launch" => {
            launch(Some(&agent.id), &agent.project, &agent.dir, &account(&text("account"))?, &text("key"))?;
            json!({ "type": "launch", "key": text("key") })
        }
        "sprint" => {
            let mut found = serde_json::to_value(sprint(&agent.project)).map_err(|e| e.to_string())?;
            found["type"] = json!("sprint");
            found
        }
        "ticket" => json!({ "type": "ticket", "ticket": ticket(&account(&text("account"))?, &text("key"))? }),
        "thumb" => json!({ "type": "thumb", "id": text("id"), "url": picture(&account(&text("account"))?, &text("id"))? }),
        "avatar" => json!({ "type": "avatar", "src": text("src"), "url": avatar(&text("src"))? }),
        "image" => json!({ "type": "image", "id": text("id"), "url": picture(&account(&text("account"))?, &text("id"))? }),
        "open" => {
            host::open_file(&save(&account(&text("account"))?, &text("id"), &text("name"))?)?;
            json!({ "type": "opened", "id": text("id") })
        }
        "insert" => {
            let found = ticket(&account(&text("account"))?, &text("key"))?;
            host::insert_prompt(&agent.id, &asana::context(&found));
            json!({ "type": "inserted", "key": found.key })
        }
        "brief" => {
            let found = ticket(&account(&text("account"))?, &text("key"))?;
            let context = asana::context(&found);
            let (prompt, goal) = brief(&agent.dir, &context)?;
            let goal = if goal.is_empty() { String::new() } else { format!("\n\nDone when: {goal}") };
            host::insert_prompt(&agent.id, &format!("{prompt}{goal}\n\n{context}"));
            json!({ "type": "briefed", "key": found.key })
        }
        "projects" => {
            let found = projects(&account(&text("account"))?)?;
            json!({ "type": "projects", "account": text("account"), "projects": found, "mentions": mentions(&agent.dir) })
        }
        "sources" => json!({ "type": "sources", "sources": save_sources(&agent.project, &message["sources"])? }),
        _ => return Err(format!("Unknown request {kind}.")),
    })
    .map(|mut v| {
        v["to"] = json!(to);
        v
    })
}

fn tasks_text(project: &str) -> Result<String, String> {
    let linked = sources(project);
    if linked.is_empty() {
        return Err("No Asana project is linked to this Squadron project yet: open the Asana panel next to an agent and choose them.".into());
    }
    let found = sprint(project);
    let mut out = Vec::new();
    for s in &linked {
        let mine: Vec<&asana::Summary> = found.tickets.iter().filter(|t| t.account == s.account && t.projects.contains(&s.key)).collect();
        if mine.is_empty() {
            continue;
        }
        out.push(format!("## {} (Asana project {})", s.name, s.key));
        let mut sections: Vec<&str> = Vec::new();
        for t in &mine {
            if !sections.contains(&t.column.as_str()) {
                sections.push(&t.column);
            }
        }
        sections.sort_by_key(|c| found.columns.iter().position(|x| x == c).unwrap_or(usize::MAX));
        for section in sections {
            out.push(format!("### {}", if section.is_empty() { "No section" } else { section }));
            out.extend(mine.iter().filter(|t| t.column == section).map(|t| asana::summary_line(t)));
        }
    }
    if out.is_empty() {
        out.push("No open task, nor any completed in the last 7 days.".into());
    }
    out.extend(found.errors.iter().map(|e| format!("Error: {e}")));
    for d in &found.denied {
        let key = d.split_once(':').map_or(d.as_str(), |(_, k)| k);
        let name = linked.iter().find(|s| s.key == key).map_or(key, |s| s.name.as_str());
        out.push(format!("No access to {name}: this Asana account cannot see it."));
    }
    Ok(out.join("\n"))
}

impl Extension for Asana {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        match name.as_str() {
            "started" => {
                place_button();
                inbox::publish();
                host::set_timer(10);
            }
            "timer" => tick(),
            "options.changed" => {
                inbox::publish();
                host::set_timer(inbox::every());
            }
            "settings.message" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                host::settings_post(&settings_answer(&data["message"]).to_string());
            }
            "accounts.changed" => {
                let ids: BTreeSet<String> = host::accounts().into_iter().map(|a| a.id).collect();
                for id in ids {
                    host::state_set(&format!("me:{id}"), None);
                }
                post(json!({ "type": "changed", "to": "*" }));
                host::panel_post(inbox::PAGE, &json!({ "type": "changed", "to": "*" }).to_string());
                host::set_timer(10);
            }
            "notification.clicked" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                let d = &data["data"];
                if asana::gid(&text(&d["key"])) {
                    let place = json!({ "ticket": { "account": d["account"], "key": d["key"] } });
                    host::state_set("place:page", Some(&place.to_string()));
                    host::panel_post(inbox::PAGE, &json!({ "type": "open", "to": "*", "account": d["account"], "key": d["key"] }).to_string());
                }
            }
            "new-agent.regenerate" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                let chosen: Vec<String> = data["choices"].as_array().into_iter().flatten().map(asana::text).collect();
                prepare(&text(&data["draft"]), &chosen);
            }
            "new-agent.started" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                let id = text(&data["draft"]);
                let (Some(d), Some(agent)) = (draft(&id), agent) else {
                    return;
                };
                let mut list = launches(&d.project);
                list.entry(d.key.clone()).or_default().push(asana::Launch { id: agent.id.clone(), name: agent.name.clone(), at: now() });
                keep_launches(&d.project, &list);
                host::state_set(&format!("draft:{id}"), None);
                post(json!({ "type": "launched", "to": "*", "project": d.project, "key": d.key, "agent": agent.name, "launched": launched(&d.project) }));
            }
            "new-agent.closed" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                host::state_set(&format!("draft:{}", text(&data["draft"])), None);
            }
            "panel.message" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                let message = &data["message"];
                let (to, kind) = (text(&message["to"]), text(&message["type"]));
                let error = |e: String| json!({ "type": "error", "to": to, "for": kind, "account": message["account"], "key": message["key"], "id": message["id"], "message": e });
                if data["panel"] == inbox::PAGE {
                    let reply = page_answer(&to, &kind, message).unwrap_or_else(error);
                    host::panel_post(inbox::PAGE, &reply.to_string());
                    return;
                }
                let Some(agent) = agent else { return };
                post(answer(&to, &kind, &agent, message).unwrap_or_else(error));
            }
            _ => {}
        }
    }

    fn check_account(account: Account) -> Result<String, String> {
        check(&account)
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        let input: Value = serde_json::from_str(&input).unwrap_or_default();
        let project = agent.map(|a| a.project).unwrap_or_default();
        match name.as_str() {
            "task" => {
                let (account, key) = find(&project, &text(&input["task"]))?;
                Ok(asana::context(&ticket(&account, &key)?))
            }
            "attachment" => {
                let (account, key) = find(&project, &text(&input["task"]))?;
                let id = text(&input["id"]);
                let found = ticket(&account, &key)?;
                let file = found.attachments.iter().find(|a| a.id == id).ok_or_else(|| format!("{} has no attachment {id}.", asana::label(&found)))?;
                if !file.local {
                    return Ok(format!("{} is not stored in Asana: {}", file.name, file.url));
                }
                let path = save(&account, &file.id, &asana::ascii_name(&file.id, &file.name))?;
                let shown = matches!(file.mime.as_str(), "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "application/pdf") && host::tool_file(&path).is_ok();
                let readable = file.mime.starts_with("image/") || file.mime == "application/pdf";
                Ok(format!(
                    "{} ({}) saved to {path}.{}",
                    file.name,
                    file.mime,
                    if shown {
                        " It is attached below."
                    } else if readable {
                        " Read that file to see it."
                    } else {
                        ""
                    }
                ))
            }
            "tasks" => tasks_text(&project),
            "search" => {
                let query = text(&input["query"]);
                if query.trim().is_empty() {
                    return Err("Give words to search.".into());
                }
                search(&project, query.trim(), input["mine"] == true, input["completed"].as_bool())
            }
            _ => Err(format!("Unknown tool {name}.")),
        }
    }
}

squadron_extension!(Asana);
