use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const API: &str = "https://app.asana.com/api/1.0";

pub const LIST_FIELDS: &str = "name,completed,assignee.name,due_on,due_at,resource_subtype,memberships.section.name,memberships.project.name,tags.name,tags.color,custom_fields.name,custom_fields.display_value,custom_fields.representation_type";

pub const TASK_FIELDS: &str = "name,html_notes,completed,completed_at,assignee.name,assignee.photo.image_60x60,created_by.name,due_on,due_at,start_on,modified_at,permalink_url,resource_subtype,memberships.project.name,memberships.section.name,parent.name,tags.name,tags.color,followers.name,followers.photo.image_60x60,custom_fields.name,custom_fields.display_value,custom_fields.representation_type,dependencies.name,dependencies.completed,dependents.name,dependents.completed,workspace.gid";

pub const SUBTASK_FIELDS: &str = "name,completed,due_on,assignee.name,custom_fields.display_value,custom_fields.representation_type";

pub const STORY_FIELDS: &str = "resource_subtype,html_text,text,created_at,created_by.name,created_by.photo.image_60x60,num_likes";

pub const FILE_FIELDS: &str = "name,size,host,download_url,view_url,permanent_url,created_at";

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Tag {
    pub name: String,
    pub color: u8,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Summary {
    pub account: String,
    pub key: String,
    pub code: String,
    pub title: String,
    pub projects: Vec<String>,
    pub status: String,
    pub column: String,
    pub category: String,
    pub kind: String,
    pub priority: String,
    pub urgency: u8,
    pub tags: Vec<Tag>,
    pub assignee: Option<String>,
    pub mine: bool,
    pub completed: bool,
    pub due: String,
}

#[derive(Serialize, Debug)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub created: String,
    pub body: String,
    pub likes: u64,
}

#[derive(Serialize, Debug)]
pub struct Link {
    pub key: String,
    pub code: String,
    pub title: String,
    pub completed: bool,
    pub due: String,
    pub assignee: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Field {
    pub name: String,
    pub value: String,
}

#[derive(Serialize, Debug)]
pub struct File {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub mime: String,
    pub created: String,
    pub url: String,
    pub local: bool,
}

#[derive(Serialize, Debug)]
pub struct Ticket {
    pub account: String,
    pub key: String,
    pub code: String,
    pub url: String,
    pub title: String,
    pub kind: String,
    pub completed: bool,
    #[serde(rename = "completedAt")]
    pub completed_at: String,
    pub section: String,
    pub priority: String,
    pub urgency: u8,
    pub assignee: Option<String>,
    pub reporter: Option<String>,
    pub due: String,
    pub start: String,
    pub updated: String,
    #[serde(rename = "projectNames")]
    pub project_names: Vec<String>,
    pub projects: Vec<String>,
    pub parent: Option<Link>,
    pub tags: Vec<Tag>,
    pub followers: Vec<String>,
    pub custom: Vec<Field>,
    pub description: String,
    pub subtasks: Vec<Link>,
    #[serde(rename = "blockedBy")]
    pub blocked_by: Vec<Link>,
    pub blocking: Vec<Link>,
    pub attachments: Vec<File>,
    pub comments: Vec<Comment>,
    pub avatars: BTreeMap<String, String>,
    pub mentions: Vec<String>,
    pub workspace: String,
}

pub fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn name(value: &Value) -> Option<String> {
    value["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string)
}

pub fn gid(text: &str) -> bool {
    !text.is_empty() && text.len() <= 30 && text.bytes().all(|b| b.is_ascii_digit())
}

pub fn color(name: &str) -> u8 {
    let n = name.to_ascii_lowercase();
    if n.contains("red") || n.contains("orange") || n.contains("coral") {
        1
    } else if n.contains("yellow") || n.contains("sand") {
        5
    } else if n.contains("green") || n.contains("teal") || n.contains("aqua") {
        3
    } else if n.contains("blue") || n.contains("purple") || n.contains("indigo") {
        4
    } else if n.contains("pink") || n.contains("magenta") || n.contains("fuchsia") {
        6
    } else {
        0
    }
}

pub fn code(task: &Value) -> String {
    list(&task["custom_fields"])
        .find(|f| f["representation_type"] == "custom_id")
        .map(|f| text(&f["display_value"]))
        .unwrap_or_default()
}

fn priority_field(f: &Value) -> bool {
    let n = text(&f["name"]).to_lowercase();
    n == "priority" || n == "priorité" || n == "priorite"
}

pub fn urgency(priority: &str) -> u8 {
    let p = priority.to_lowercase();
    if ["high", "haute", "élevée", "elevee", "urgent", "critical", "p0", "p1"].iter().any(|w| p.contains(w)) {
        3
    } else if ["medium", "moyenne", "normal", "p2"].iter().any(|w| p.contains(w)) {
        2
    } else if ["low", "basse", "faible", "p3"].iter().any(|w| p.contains(w)) {
        1
    } else {
        0
    }
}

fn priority(task: &Value) -> String {
    list(&task["custom_fields"])
        .find(|f| priority_field(f))
        .map(|f| text(&f["display_value"]))
        .unwrap_or_default()
}

fn tags(task: &Value) -> Vec<Tag> {
    list(&task["tags"])
        .filter_map(|t| Some(Tag { name: name(t)?, color: color(&text(&t["color"])) }))
        .collect()
}

pub fn due(task: &Value) -> String {
    let at = text(&task["due_at"]);
    if at.is_empty() { text(&task["due_on"]) } else { at }
}

pub fn section_in(task: &Value, project: &str) -> String {
    list(&task["memberships"])
        .find(|m| m["project"]["gid"] == project)
        .or_else(|| list(&task["memberships"]).find(|m| m["section"].is_object()))
        .and_then(|m| name(&m["section"]))
        .unwrap_or_default()
}

pub fn summary(task: &Value, account: &str, me: &str, project: &str) -> Summary {
    let section = section_in(task, project);
    let priority = priority(task);
    Summary {
        account: account.into(),
        key: text(&task["gid"]),
        code: code(task),
        title: text(&task["name"]),
        projects: list(&task["memberships"]).map(|m| text(&m["project"]["gid"])).filter(|g| !g.is_empty()).collect(),
        status: section.clone(),
        column: section,
        category: String::new(),
        kind: text(&task["resource_subtype"]),
        urgency: urgency(&priority),
        priority,
        tags: tags(task),
        assignee: name(&task["assignee"]),
        mine: !me.is_empty() && task["assignee"]["gid"] == me,
        completed: task["completed"] == true,
        due: due(task),
    }
}

fn link(task: &Value) -> Link {
    Link {
        key: text(&task["gid"]),
        code: code(task),
        title: text(&task["name"]),
        completed: task["completed"] == true,
        due: due(task),
        assignee: name(&task["assignee"]),
    }
}

pub fn mime_of(name: &str) -> String {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "csv" => "text/csv",
        "json" | "har" => "application/json",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
    .into()
}

fn file(a: &Value) -> File {
    let name = text(&a["name"]);
    let local = a["host"] == "asana";
    let url = [&a["permanent_url"], &a["view_url"]].into_iter().map(text).find(|u| u.starts_with("https://")).unwrap_or_default();
    File {
        id: text(&a["gid"]),
        mime: mime_of(&name),
        name,
        size: a["size"].as_u64().unwrap_or(0),
        created: text(&a["created_at"]),
        url,
        local,
    }
}

fn photo(person: &Value) -> Option<String> {
    person["photo"]["image_60x60"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string)
}

pub fn ticket(task: &Value, subtasks: &Value, stories: &[Value], files: &Value, account: &str) -> Ticket {
    let attachments: Vec<File> = list(files).map(file).collect();
    let names: BTreeMap<String, String> = attachments.iter().map(|f| (f.id.clone(), f.name.clone())).collect();
    let mut avatars = BTreeMap::new();
    let mut mentions = Vec::new();
    let mut seen = |person: &Value| {
        if let (Some(n), Some(p)) = (name(person), photo(person)) {
            avatars.entry(n).or_insert(p);
        }
    };
    seen(&task["assignee"]);
    for f in list(&task["followers"]) {
        seen(f);
    }
    let comments = stories
        .iter()
        .filter(|s| s["resource_subtype"] == "comment_added")
        .map(|s| {
            seen(&s["created_by"]);
            let html = text(&s["html_text"]);
            let (body, named) = if html.is_empty() { (text(&s["text"]), Vec::new()) } else { markdown(&html, &names) };
            for n in named {
                if !mentions.contains(&n) {
                    mentions.push(n);
                }
            }
            Comment {
                id: text(&s["gid"]),
                author: name(&s["created_by"]).unwrap_or_default(),
                created: text(&s["created_at"]),
                body,
                likes: s["num_likes"].as_u64().unwrap_or(0),
            }
        })
        .collect();
    let (description, named) = markdown(&text(&task["html_notes"]), &names);
    for n in named {
        if !mentions.contains(&n) {
            mentions.push(n);
        }
    }
    let memberships: Vec<&Value> = list(&task["memberships"]).collect();
    let priority = priority(task);
    Ticket {
        account: account.into(),
        key: text(&task["gid"]),
        code: code(task),
        url: text(&task["permalink_url"]),
        title: text(&task["name"]),
        kind: text(&task["resource_subtype"]),
        completed: task["completed"] == true,
        completed_at: text(&task["completed_at"]),
        section: memberships.iter().find_map(|m| name(&m["section"])).unwrap_or_default(),
        urgency: urgency(&priority),
        priority,
        assignee: name(&task["assignee"]),
        reporter: name(&task["created_by"]),
        due: due(task),
        start: text(&task["start_on"]),
        updated: text(&task["modified_at"]),
        project_names: memberships.iter().filter_map(|m| name(&m["project"])).collect(),
        projects: memberships.iter().map(|m| text(&m["project"]["gid"])).filter(|g| !g.is_empty()).collect(),
        parent: task["parent"].is_object().then(|| link(&task["parent"])),
        tags: tags(task),
        followers: list(&task["followers"]).filter_map(name).collect(),
        custom: list(&task["custom_fields"])
            .filter(|f| f["representation_type"] != "custom_id" && !priority_field(f))
            .filter_map(|f| {
                let value = text(&f["display_value"]);
                (!value.is_empty()).then(|| Field { name: text(&f["name"]), value })
            })
            .collect(),
        description,
        subtasks: list(subtasks).map(link).collect(),
        blocked_by: list(&task["dependencies"]).map(link).collect(),
        blocking: list(&task["dependents"]).map(link).collect(),
        attachments,
        comments,
        avatars,
        mentions,
        workspace: text(&task["workspace"]["gid"]),
    }
}

fn entity(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest[..rest.len().min(10)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let code = &rest[1..end];
        let ch = match code {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => code
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| code.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn attr(tag: &str, key: &str) -> Option<String> {
    let at = tag.find(&format!(" {key}=\""))? + key.len() + 3;
    let end = tag[at..].find('"')?;
    Some(entity(&tag[at..at + end]))
}

pub fn markdown(html: &str, files: &BTreeMap<String, String>) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut mentions = Vec::new();
    let mut lists: Vec<Option<u32>> = Vec::new();
    let mut link: Option<(String, String, bool)> = None;
    let mut pre = false;
    let mut rest = html;
    let push = |out: &mut String, link: &mut Option<(String, String, bool)>, s: &str| match link {
        Some((_, label, _)) => label.push_str(s),
        None => out.push_str(s),
    };
    let block = |out: &mut String| {
        let trimmed = out.trim_end_matches([' ', '\n']).len();
        out.truncate(trimmed);
        if !out.is_empty() {
            out.push_str("\n\n");
        }
    };
    while !rest.is_empty() {
        let Some(open) = rest.find('<') else {
            push(&mut out, &mut link, &entity(rest));
            break;
        };
        if open > 0 {
            push(&mut out, &mut link, &entity(&rest[..open]));
        }
        let Some(close) = rest[open..].find('>') else {
            push(&mut out, &mut link, &entity(&rest[open..]));
            break;
        };
        let tag = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        let closing = tag.starts_with('/');
        let tag_name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
        match (tag_name.as_str(), closing) {
            ("strong" | "b", _) => push(&mut out, &mut link, "**"),
            ("em" | "i", _) => push(&mut out, &mut link, "_"),
            ("s" | "strike" | "del", _) => push(&mut out, &mut link, "~~"),
            ("code", _) if !pre => push(&mut out, &mut link, "`"),
            ("pre", false) => {
                block(&mut out);
                out.push_str("```\n");
                pre = true;
            }
            ("pre", true) => {
                out.push_str("\n```");
                block(&mut out);
                pre = false;
            }
            ("h1" | "h2" | "h3", false) => {
                block(&mut out);
                out.push_str("## ");
            }
            ("h1" | "h2" | "h3" | "p" | "blockquote" | "table", true) => block(&mut out),
            ("blockquote", false) => {
                block(&mut out);
                out.push_str("> ");
            }
            ("hr", _) => {
                block(&mut out);
                out.push_str("---");
                block(&mut out);
            }
            ("br", _) => out.push('\n'),
            ("tr", true) => out.push('\n'),
            ("td" | "th", true) => out.push_str(" | "),
            ("ul", false) => {
                if lists.is_empty() {
                    block(&mut out);
                }
                lists.push(None);
            }
            ("ol", false) => {
                if lists.is_empty() {
                    block(&mut out);
                }
                lists.push(Some(0));
            }
            ("ul" | "ol", true) => {
                lists.pop();
                if lists.is_empty() {
                    block(&mut out);
                }
            }
            ("li", false) => {
                if !out.ends_with("\n\n") {
                    let trimmed = out.trim_end_matches([' ', '\n']).len();
                    out.truncate(trimmed);
                    if !out.is_empty() {
                        out.push('\n');
                    }
                }
                out.push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                match lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        out.push_str(&format!("{n}. "));
                    }
                    _ => out.push_str("- "),
                }
            }
            ("a", false) => {
                let user = attr(tag, "data-asana-type").as_deref() == Some("user");
                link = Some((attr(tag, "href").unwrap_or_default(), String::new(), user));
            }
            ("a", true) => {
                if let Some((href, label, user)) = link.take() {
                    let label = label.trim().to_string();
                    if user {
                        let who = label.trim_start_matches('@').to_string();
                        if !who.is_empty() && !mentions.contains(&who) {
                            mentions.push(who.clone());
                        }
                        out.push_str(&format!("@{who}"));
                    } else if href.starts_with("https://app.asana.com/") || href.is_empty() || label == href {
                        out.push_str(if label.is_empty() { &href } else { &label });
                    } else if label.is_empty() {
                        out.push_str(&href);
                    } else {
                        out.push_str(&format!("[{label}]({href})"));
                    }
                }
            }
            ("img", _) => {
                if let Some(name) = attr(tag, "data-asana-gid").and_then(|g| files.get(&g).cloned()) {
                    block(&mut out);
                    out.push_str(&format!("[{name}]"));
                    block(&mut out);
                }
            }
            _ => {}
        }
    }
    (out.trim().to_string(), mentions)
}

pub const FIELDS: [(&str, &str, &str); 11] = [
    ("description", "Description", "Description"),
    ("comments", "Comments", "Commentaires"),
    ("subtasks", "Subtasks", "Sous-tâches"),
    ("dependencies", "Dependencies", "Dépendances"),
    ("attachments", "Attachments", "Pièces jointes"),
    ("parent", "Parent task", "Tâche parente"),
    ("kind", "Type · Priority", "Type · Priorité"),
    ("status", "Section · Due date", "Section · Échéance"),
    ("tags", "Projects · Tags", "Projets · Tags"),
    ("people", "Assignee · Creator", "Assigné · Créateur"),
    ("custom", "Custom fields", "Champs personnalisés"),
];

pub fn label(t: &Ticket) -> String {
    if t.code.is_empty() { t.key.clone() } else { t.code.clone() }
}

pub fn context(ticket: &Ticket) -> String {
    context_with(ticket, &FIELDS.map(|f| f.0.to_string()))
}

fn kind_name(kind: &str) -> &str {
    match kind {
        "milestone" => "Milestone",
        "approval" => "Approval",
        _ => "Task",
    }
}

fn line(l: &Link) -> String {
    let code = if l.code.is_empty() { String::new() } else { format!("{} ", l.code) };
    let mut facts = vec![format!("id {}", l.key)];
    if l.completed {
        facts.push("completed".into());
    }
    if let Some(a) = &l.assignee {
        facts.push(a.clone());
    }
    if !l.due.is_empty() {
        facts.push(format!("due {}", l.due));
    }
    format!("- {code}{} ({})\n", l.title, facts.join(", "))
}

pub fn context_with(ticket: &Ticket, chosen: &[String]) -> String {
    let on = |id: &str| chosen.iter().any(|c| c == id);
    let key = label(ticket);
    let mut out = format!(
        "<ticket source=\"asana\" key=\"{key}\" url=\"{}\">\n# {}{}\n",
        ticket.url,
        if ticket.code.is_empty() { String::new() } else { format!("{} ", ticket.code) },
        ticket.title
    );
    let mut facts = vec![format!("Asana id: {}", ticket.key)];
    if on("kind") {
        facts.push(format!("Type: {}", kind_name(&ticket.kind)));
        if !ticket.priority.is_empty() {
            facts.push(format!("Priority: {}", ticket.priority));
        }
    }
    if on("status") {
        if ticket.completed {
            facts.push(format!("Completed: {}", ticket.completed_at.get(..10).unwrap_or("yes")));
        }
        if !ticket.section.is_empty() {
            facts.push(format!("Section: {}", ticket.section));
        }
        if !ticket.start.is_empty() {
            facts.push(format!("Start: {}", ticket.start));
        }
        if !ticket.due.is_empty() {
            facts.push(format!("Due: {}", ticket.due));
        }
    }
    if on("tags") {
        if !ticket.project_names.is_empty() {
            facts.push(format!("Projects: {}", ticket.project_names.join(", ")));
        }
        if !ticket.tags.is_empty() {
            facts.push(format!("Tags: {}", ticket.tags.iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    if on("people") {
        facts.push(format!("Assignee: {}", ticket.assignee.as_deref().unwrap_or("unassigned")));
        if let Some(p) = &ticket.reporter {
            facts.push(format!("Created by: {p}"));
        }
    }
    if let Some(p) = ticket.parent.as_ref().filter(|_| on("parent")) {
        facts.push(format!("Parent task: {} (id {})", p.title, p.key));
    }
    if on("custom") {
        for f in &ticket.custom {
            facts.push(format!("{}: {}", f.name, f.value));
        }
    }
    for fact in facts {
        out.push_str(&format!("- {fact}\n"));
    }
    if on("description") && !ticket.description.is_empty() {
        out.push_str(&format!("\n## Description\n{}\n", ticket.description));
    }
    if on("subtasks") && !ticket.subtasks.is_empty() {
        out.push_str("\n## Subtasks\n");
        for s in &ticket.subtasks {
            out.push_str(&line(s));
        }
    }
    if on("dependencies") {
        for (title, list) in [("Blocked by", &ticket.blocked_by), ("Blocking", &ticket.blocking)] {
            if !list.is_empty() {
                out.push_str(&format!("\n## {title}\n"));
                for l in list {
                    out.push_str(&line(l));
                }
            }
        }
    }
    if on("attachments") && !ticket.attachments.is_empty() {
        out.push_str("\n## Attachments\n");
        for a in &ticket.attachments {
            if a.local {
                out.push_str(&format!("- {} (id {}, {}, {} KB)\n", a.name, a.id, a.mime, a.size.div_ceil(1024)));
            } else {
                out.push_str(&format!("- {} (link: {})\n", a.name, a.url));
            }
        }
    }
    if on("comments") && !ticket.comments.is_empty() {
        out.push_str("\n## Comments\n");
        for c in &ticket.comments {
            let date = c.created.get(..10).unwrap_or_default();
            let body = c.body.lines().collect::<Vec<_>>().join("\n  ");
            out.push_str(&format!("- {} ({date}): {body}\n", c.author));
        }
    }
    out.push_str("</ticket>");
    out
}

pub fn summary_line(t: &Summary) -> String {
    let code = if t.code.is_empty() { String::new() } else { format!("{} ", t.code) };
    let mut facts = vec![format!("id {}", t.key)];
    facts.push(t.assignee.clone().unwrap_or_else(|| "unassigned".into()));
    if !t.due.is_empty() {
        facts.push(format!("due {}", t.due));
    }
    if !t.priority.is_empty() {
        facts.push(t.priority.clone());
    }
    if t.kind == "milestone" || t.kind == "approval" {
        facts.push(t.kind.clone());
    }
    if t.completed {
        facts.push("completed".into());
    }
    format!("- {code}{} ({})", t.title, facts.join(", "))
}

#[derive(Debug, PartialEq)]
pub enum Reference {
    Id(String),
    Custom(String),
}

pub fn reference(input: &str) -> Option<Reference> {
    let input = input.trim();
    if gid(input) {
        return Some(Reference::Id(input.into()));
    }
    if let Some(path) = input.strip_prefix("https://app.asana.com/") {
        let path = path.split(['?', '#']).next().unwrap_or_default();
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        if let Some(i) = parts.iter().position(|p| *p == "task" || *p == "item") {
            return parts.get(i + 1).filter(|p| gid(p)).map(|p| Reference::Id(p.to_string()));
        }
        return parts.iter().rev().find(|p| gid(p)).filter(|_| parts.first() == Some(&"0")).map(|p| Reference::Id(p.to_string()));
    }
    let upper = input.to_uppercase();
    let (prefix, number) = upper.rsplit_once('-')?;
    (!prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_alphanumeric()) && gid(number)).then_some(Reference::Custom(upper))
}

pub fn projects_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (i, _) in text.match_indices("app.asana.com/") {
        let rest = &text[i + "app.asana.com/".len()..];
        let parts: Vec<&str> = rest.split(|c: char| c == '/' || c.is_whitespace() || c == ')' || c == '?').take(6).collect();
        let project = if parts.first() == Some(&"0") {
            parts.get(1).copied()
        } else {
            parts.iter().position(|p| *p == "project").and_then(|i| parts.get(i + 1).copied())
        };
        if let Some(p) = project.filter(|p| gid(p))
            && !found.iter().any(|f| f == p)
        {
            found.push(p.to_string());
        }
    }
    found
}

pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_start_matches('.').to_string();
    if clean.is_empty() { "attachment".into() } else { clean }
}

pub fn ascii_name(id: &str, name: &str) -> String {
    match name.rsplit_once('.') {
        Some((_, ext)) if !ext.is_empty() && ext.len() <= 10 && ext.chars().all(|c| c.is_ascii_alphanumeric()) => {
            format!("{id}.{}", ext.to_ascii_lowercase())
        }
        _ => id.to_string(),
    }
}

pub const BRIEF: &str = "You turn an Asana task into the instruction a coding agent receives in this repository. Write in the language the task is written in. Reply with JSON only, no code fence: {\"prompt\": \"...\", \"goal\": \"...\"}. prompt: what to do, in a short paragraph then a dash list of the concrete requirements, constraints and decisions taken in the comments (latest decision wins). Mention the task's custom ID or name once. No preamble, no restating the title. goal: one sentence saying how to check the work is finished.";

pub fn brief(reply: &str) -> Option<(String, String)> {
    let result: Value = serde_json::from_str(reply).ok()?;
    let result = text(&result["result"]);
    let start = result.find('{')?;
    let end = result.rfind('}')?;
    let brief: Value = serde_json::from_str(result.get(start..=end)?).ok()?;
    let prompt = text(&brief["prompt"]).trim().to_string();
    (!prompt.is_empty()).then(|| (prompt, text(&brief["goal"]).trim().to_string()))
}

pub fn asana_error(status: u16, body: &str) -> String {
    match status {
        401 => "Asana refused this token: create a new one in Asana › My settings › Apps › Developer console.".into(),
        402 => "This needs a paid Asana plan.".into(),
        403 => "Asana refused: this account cannot see it.".into(),
        404 => "Asana did not find it, or this account cannot see it.".into(),
        429 => "Asana asks to slow down: try again in a minute.".into(),
        _ => serde_json::from_str::<Value>(body)
            .ok()
            .and_then(|b| list(&b["errors"]).find_map(|e| e["message"].as_str().map(|m| format!("Asana: {m}"))))
            .unwrap_or_else(|| format!("Asana answered {status}.")),
    }
}

pub fn iso(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Launch {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub id: String,
    pub name: String,
    pub status: String,
    pub waiting: Option<String>,
    pub tool: Option<String>,
    pub error: Option<String>,
    pub archived: bool,
    pub since: u64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Launched {
    pub id: String,
    pub name: String,
    pub status: String,
    pub waiting: Option<String>,
    pub tool: Option<String>,
    pub error: Option<String>,
    pub archived: bool,
    pub since: u64,
    pub at: u64,
    pub branch: Option<String>,
}

pub fn resolve(
    saved: BTreeMap<String, Vec<Launch>>,
    live: &[Live],
    branches: &BTreeMap<String, String>,
    now: u64,
) -> (BTreeMap<String, Vec<Launch>>, BTreeMap<String, Vec<Launched>>) {
    let (mut kept, mut shown) = (BTreeMap::new(), BTreeMap::new());
    for (key, list) in saved {
        let mut found: Vec<(Launch, &Live)> = Vec::new();
        let mut fresh = Vec::new();
        for launch in list {
            match live.iter().find(|a| a.id == launch.id) {
                Some(a) if found.iter().all(|(_, b)| b.id != a.id) => {
                    let name = if a.name.is_empty() { launch.name.clone() } else { a.name.clone() };
                    found.push((Launch { id: a.id.clone(), name, at: launch.at }, a));
                }
                None if launch.at > 0 && now.saturating_sub(launch.at) < 120_000 => fresh.push(launch),
                _ => {}
            }
        }
        if found.is_empty() {
            if !fresh.is_empty() {
                kept.insert(key, fresh);
            }
            continue;
        }
        found.sort_by_key(|(l, a)| std::cmp::Reverse((l.at, a.since)));
        shown.insert(
            key.clone(),
            found
                .iter()
                .map(|(l, a)| Launched {
                    id: a.id.clone(),
                    name: l.name.clone(),
                    status: a.status.clone(),
                    waiting: a.waiting.clone(),
                    tool: a.tool.clone(),
                    error: a.error.clone(),
                    archived: a.archived,
                    since: a.since,
                    at: l.at,
                    branch: branches.get(&a.id).cloned(),
                })
                .collect(),
        );
        kept.insert(key, found.into_iter().map(|(l, _)| l).chain(fresh).collect());
    }
    (kept, shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn references_accept_ids_urls_and_custom_ids() {
        assert_eq!(reference("1209876543210"), Some(Reference::Id("1209876543210".into())));
        assert_eq!(reference("https://app.asana.com/0/1201/1209/f"), Some(Reference::Id("1209".into())));
        assert_eq!(reference("https://app.asana.com/0/1201/1209"), Some(Reference::Id("1209".into())));
        assert_eq!(reference("https://app.asana.com/1/1100/project/1201/task/1209?focus=true"), Some(Reference::Id("1209".into())));
        assert_eq!(reference("https://app.asana.com/1/1100/task/1209"), Some(Reference::Id("1209".into())));
        assert_eq!(reference(" web-41 "), Some(Reference::Custom("WEB-41".into())));
        assert_eq!(reference("https://example.com/1209"), None);
        assert_eq!(reference("fix the bug"), None);
    }

    #[test]
    fn html_becomes_markdown_with_mentions_and_images() {
        let files = BTreeMap::from([("77".to_string(), "error.png".to_string())]);
        let html = "<body><strong>Steps</strong> &amp; notes\n<ol><li>Add a product</li><li>Pay with <code>4242</code></li></ol><a href=\"https://app.asana.com/0/profile/9\" data-asana-gid=\"9\" data-asana-type=\"user\">@Ada Lovelace</a> look at <a href=\"https://sentry.io/x\">Sentry</a>\n<img data-asana-gid=\"77\" src=\"https://app.asana.com/app/asana/-/get_asset?asset_id=77\"></body>";
        let (md, mentions) = markdown(html, &files);
        assert_eq!(md, "**Steps** & notes\n\n1. Add a product\n2. Pay with `4242`\n\n@Ada Lovelace look at [Sentry](https://sentry.io/x)\n\n[error.png]");
        assert_eq!(mentions, ["Ada Lovelace"]);
        let (nested, _) = markdown("<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>", &BTreeMap::new());
        assert_eq!(nested, "- a\n  - b\n- c");
    }

    fn task() -> Value {
        json!({
            "gid": "1209", "name": "Checkout fails", "completed": false, "resource_subtype": "default_task",
            "assignee": { "gid": "9", "name": "Ada Lovelace", "photo": { "image_60x60": "https://s3.amazonaws.com/profile_photos/9.png" } },
            "created_by": { "gid": "8", "name": "Grace Hopper" },
            "due_on": "2026-12-05", "due_at": null, "permalink_url": "https://app.asana.com/1/1/project/1201/task/1209",
            "memberships": [{ "project": { "gid": "1201", "name": "Website" }, "section": { "gid": "5", "name": "In progress" } },
                            { "project": { "gid": "1202", "name": "Bugs" }, "section": { "gid": "6", "name": "Triage" } }],
            "tags": [{ "name": "bug", "color": "dark-red" }],
            "custom_fields": [
                { "name": "ID", "display_value": "WEB-41", "representation_type": "custom_id" },
                { "name": "Priority", "display_value": "High", "representation_type": "enum" },
                { "name": "Estimate", "display_value": "3", "representation_type": "number" },
                { "name": "Empty", "display_value": null, "representation_type": "text" }
            ],
            "html_notes": "<body>Fails on Safari</body>",
            "dependencies": [{ "gid": "1300", "name": "Legal review", "completed": false }],
            "dependents": [],
            "followers": [{ "gid": "8", "name": "Grace Hopper" }],
            "workspace": { "gid": "1" }
        })
    }

    #[test]
    fn a_task_becomes_a_summary_in_its_section() {
        let s = summary(&task(), "a1", "9", "1202");
        assert_eq!((s.code.as_str(), s.column.as_str(), s.urgency, s.mine), ("WEB-41", "Triage", 3, true));
        assert_eq!(s.projects, ["1201", "1202"]);
        assert_eq!(s.tags, [Tag { name: "bug".into(), color: 1 }]);
        assert_eq!(s.due, "2026-12-05");
        assert_eq!(summary_line(&s), "- WEB-41 Checkout fails (id 1209, Ada Lovelace, due 2026-12-05, High)");
    }

    #[test]
    fn a_task_becomes_a_ticket_and_its_context() {
        let stories = vec![
            json!({ "gid": "s1", "resource_subtype": "comment_added", "html_text": "<body>Reproduced <a data-asana-type=\"user\" data-asana-gid=\"9\">@Ada Lovelace</a></body>", "created_at": "2026-12-01T09:00:00.000Z", "created_by": { "name": "Grace Hopper" }, "num_likes": 2 }),
            json!({ "gid": "s2", "resource_subtype": "section_changed", "text": "moved", "created_at": "2026-12-01T10:00:00.000Z" }),
        ];
        let files = json!([{ "gid": "77", "name": "error.png", "size": 2048, "host": "asana", "permanent_url": "https://app.asana.com/app/asana/-/get_asset?asset_id=77" }]);
        let t = ticket(&task(), &json!([{ "gid": "1210", "name": "Write a test", "completed": true }]), &stories, &files, "a1");
        assert_eq!(t.comments.len(), 1);
        assert_eq!(t.comments[0].body, "Reproduced @Ada Lovelace");
        assert_eq!(t.mentions, ["Ada Lovelace"]);
        assert_eq!(t.custom.len(), 1);
        assert_eq!(t.section, "In progress");
        assert_eq!(t.avatars["Ada Lovelace"], "https://s3.amazonaws.com/profile_photos/9.png");
        let c = context(&t);
        assert!(c.starts_with("<ticket source=\"asana\" key=\"WEB-41\" url=\"https://app.asana.com/1/1/project/1201/task/1209\">\n# WEB-41 Checkout fails\n- Asana id: 1209\n"));
        assert!(c.contains("- Priority: High\n"));
        assert!(c.contains("\n## Blocked by\n- Legal review (id 1300)\n"));
        assert!(c.contains("- Write a test (id 1210, completed)\n"));
        assert!(c.contains("- error.png (id 77, image/png, 2 KB)\n"));
        assert!(c.contains("- Grace Hopper (2026-12-01): Reproduced @Ada Lovelace\n"));
        assert!(c.ends_with("</ticket>"));
    }

    #[test]
    fn commits_give_asana_projects() {
        assert_eq!(
            projects_in("Fix https://app.asana.com/0/1201/1209/f and https://app.asana.com/1/11/project/1202/task/3 (https://app.asana.com/0/1201/5)"),
            ["1201", "1202"]
        );
    }

    #[test]
    fn dates_and_misc() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(1_796_115_600_250), "2026-12-01T09:00:00.000Z");
        assert_eq!(urgency("Medium"), 2);
        assert_eq!(color("light-teal"), 3);
        assert_eq!(entity("a &lt;b&gt; &#39;c&#x27;"), "a <b> 'c'");
        assert_eq!(asana_error(400, r#"{"errors":[{"message":"bad opt_fields"}]}"#), "Asana: bad opt_fields");
    }
}
