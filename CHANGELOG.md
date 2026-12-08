# Changelog

## 0.4.0 · 2026-12-08

- The projects part of the settings page works like Jira's: Projects with Asana, Without Asana folded, Asana projects added and removed in place, and a search that also finds Asana projects to show one in several Squadron projects or a whole folder
- The settings page tells in how many projects the Asana button shows

## 0.3.0 · 2026-12-08

- The Asana button shows only in the projects linked to an Asana project, new projects included, with nothing to hide by hand
- The Hide Asana buttons left the panel: remove a project's last Asana project to take its button away

## 0.2.0 · 2026-12-08

- The Overview and system notifications are now switched for the whole extension in Settings › Extensions › Asana › Where it shows
- The extension's own "Show in the Overview" and "System notification" options are gone: if you had turned one off, turn it off again in Where it shows
- "Show in the Overview" and "System notification" stay as overrides of each linked project, to leave one project out; the overrides you already set are kept
- The Asana button of a project counts the unread notifications of that project's tasks
- Needs Squadron 0.84.0 or later

## 0.1.0 · 2026-12-07

- First version: the tasks of your Asana projects next to your agents, by section, as a list or a board, read only
- Your Asana inbox in Squadron, for every account and workspace, with read and unread kept in Squadron
- Send a task to an agent, start a new agent from it, or turn it into an instruction with Haiku
- Agent tools: `asana_task`, `asana_attachment`, `asana_tasks` and `asana_search`
