# Asana

A [Squadron](https://github.com/akki-team/squadron) extension that shows the tasks of your Asana projects next to your agents, brings your Asana inbox into Squadron, and gives your agents Asana tools. It only reads Asana: it never changes a task.

## Use

1. In Asana, open My settings › Apps › Developer console and create a personal access token.
2. In Settings › Extensions › Asana, add an account: the email of your Asana account and the token. **Test the connection** checks that the token belongs to that email, lists your workspaces and tells whether your inbox can be read. Add one account per token: a token sees every workspace of its user, and several accounts work together.
3. Next to an agent, click **Asana** in its tools. The first time, choose the Asana projects of this Squadron project: projects linked in its commits come first.

The panel lists the open tasks of those projects, by section, with a search and a **Mine** filter; tasks completed in the last 7 days show with their filter. **Board** shows one column per section, sections of the same name merged across projects, with filters by project, assignee, section, due date, priority and type that fold away: open the panel in full screen for it. Drag a column header to move it; **Asana order** puts them back. A task shows its section, assignee, due date, priority, creator, projects, parent, tags, collaborators and custom fields, its subtasks, what blocks it and what it blocks, its attachments and its comments, which you can search. From there, or from its card on the board:

- **Send to this agent** adds the whole task to the message you are writing to the agent. Its **▾** lists **New agent**, then the other open agents of the project, with a search: the agent you pick comes on screen with the task in its message;
- **New agent** opens Squadron's New agent window, named after the task: Haiku writes the first message and Done when from the fields you keep checked, and the task goes with the first message. Regenerate asks Haiku again. On the board, a card's **Launch agent** does the same; once a task has agents, it becomes **Agent ▾**, which launches a new agent or brings back one launched from the task;
- **Turn into an instruction** asks Haiku for the instruction and how to check it is done, and adds them to your message with the task;
- an attachment opens in your app for it.

### Your inbox

Squadron reads your Asana inbox every 2 minutes, in every workspace of every account: assignments, mentions, comments, completed or moved tasks, due dates, and what else Asana sends you. Asana's own notification settings decide what reaches the inbox.

- **Asana** in the header's Extensions menu opens a page with the unread notifications, newest first. **Inbox** shows them all;
- the **For you** tab of the panel shows those of the agent's project;
- read and unread live in Squadron only: Squadron starts from what is unread in Asana, and marking a notification read here leaves it unread in Asana;
- opening a notification shows its task and marks the notifications of that task read: they stay in the list until you leave the page or close the panel;
- on the page, **New agent** starts an agent on the task in its Squadron project, and ▾ sends it to one of that project's open agents; a task whose Asana project no Squadron project follows cannot be sent from there;
- the unread count gets a row at the top of the Overview and counts on its tab, and on the project's tab when they all belong to one project;
- the Asana button of a project counts the unread notifications of its tasks;
- a system notification tells you about mentions and assignments, one by one or grouped from three.

Settings › Extensions › Asana › **Where it shows** switches each of these places for the whole extension.

The Asana button shows only in the projects linked to an Asana project. In Settings › Extensions › Asana, **Projects with Asana** lists them, each with its Asana projects to remove and a field to add more, projects named in its commits first; **Without Asana** folds the others, each with **Add Asana**. The search finds Asana projects too, to show one in several Squadron projects or a whole folder at once. Removing a project's last Asana project takes its button away.

In Settings › Extensions › Asana, the options choose what to follow and how often to check. Under them, each linked Squadron project can override any option, and leave itself out of the Overview or of system notifications, each account can be left out, and a linked project where you hid the button says so, with **Show**.

Agents get four tools:

- `asana_task`: a task as markdown, from its URL, its id or its custom ID (`WEB-41`), with the id of each attachment;
- `asana_attachment`: downloads an attachment and gives its path; screenshots and PDFs come attached, so the agent sees them without asking you to read a file;
- `asana_tasks`: the open tasks of the Asana projects linked to the project, by section;
- `asana_search`: the tasks matching some words, in every workspace. Asana's advanced search needs a paid workspace; on a free one the tool uses Asana's quick search and says so.

## What it asks Squadron for

- `claude`, with any arguments: **Turn into an instruction** and **New agent** run Claude Code on Haiku, with no tools;
- `git`, with any arguments: reads the last commits to suggest the Asana projects they link to;
- HTTPS requests to `app.asana.com`, Asana's API;
- HTTPS requests to `asana-user-private-us-east-1.s3.amazonaws.com`, where Asana keeps the files of attachments, and `asanausercontent.com`, where it keeps people's photos, shown next to comments, the assignee and the collaborators;
- `agents: read` and `agents: activity`: the open agents of the project for **Send to this agent ▾**, the state, the branch and the archive of the agents launched from a task for the **Agent ▾** menu, and names the projects that show the Asana button;
- `agents: show`: brings the agent you pick in those menus on screen.

The token stays in the system keyring. Squadron adds it to the requests to `app.asana.com` only, and the extension never reads it.

Needs Squadron 0.81.0 or later.

## Build

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cargo test
```

Then add this folder in Settings › Extensions › Add an extension › A folder on this computer.
