const me = Math.random().toString(36).slice(2)
const PAGE = document.body.dataset.page === 'inbox'
const fr = (navigator.language || '').toLowerCase().startsWith('fr')

const T = fr
  ? {
      loading: 'Chargement…',
      loadingSprint: 'Chargement des tâches…',
      notLinked: (n) => `${n} n’est pas lié à Asana`,
      notLinkedHint: 'Choisissez ses projets Asana pour voir leurs tâches ici et les envoyer à cet agent.',
      projectsTab: 'Projets',
      projectsHint: 'Liez chaque projet Squadron à ses projets Asana : ses agents voient alors leurs tâches et peuvent les recevoir.',
      notLinkedShort: 'Non lié',
      link: 'Lier',
      edit: 'Modifier',
      noTabs: 'Aucun projet Squadron.',
      noAccount: 'Ajoutez un compte Asana dans Réglages › Extensions › Asana : votre e-mail et un jeton d’accès personnel (Asana › Mes paramètres › Applications › Console développeur).',
      setup: 'Projets Asana de ce projet',
      setupHint: 'Le panneau montre les tâches ouvertes des projets choisis, par section, et celles terminées ces 7 derniers jours. Les projets cités dans les commits viennent en premier.',
      filter: 'Filtrer les projets',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      save: 'Enregistrer',
      cancel: 'Annuler',
      sprint: 'Tâches',
      search: 'Chercher une tâche',
      mine: 'À moi',
      mineOnly: 'Seulement les miennes',
      doneToo: 'Terminées, 7 derniers jours',
      noSprint: 'Aucune tâche ouverte dans ces projets.',
      noMatch: 'Aucune tâche ne correspond.',
      refresh: 'Recharger',
      settings: 'Choisir les projets Asana',
      hideAsana: 'Masquer Asana pour ce projet',
      back: 'Retour aux tâches',
      list: 'Liste',
      board: 'Tableau',
      view: 'Vue',
      brief: 'En faire une consigne',
      briefHint: 'Haiku écrit la consigne et comment vérifier qu’elle est faite, puis l’ajoute à votre message avec la tâche.',
      launch: 'Lancer un agent',
      launchHint: 'Ouvre la fenêtre Nouvel agent, remplie par Haiku à partir de la tâche.',
      launching: 'Haiku prépare la consigne…',
      launched: (name) => `Agent « ${name} » démarré.`,
      agent: 'Agent',
      agentHint: 'Lancer un nouvel agent ou reprendre un agent de cette tâche',
      launchNew: 'Lancer un nouvel agent',
      resumeHead: 'Reprendre un agent',
      states: { working: 'Au travail', waiting: 'Vous attend', done: 'Terminé', interrupted: 'Interrompu', error: 'Erreur' },
      archived: 'Archivé',
      waitingFor: { permission: 'demande une permission', question: 'pose une question' },
      running: (tool) => `lance ${tool}`,
      errors: { crash: 'son processus s’est arrêté', api: 'refusé par l’API de Claude', mcp: 'un serveur MCP a échoué' },
      forTime: (d) => `depuis ${d}`,
      branch: 'Branche',
      launchedAt: 'Lancé',
      showHint: 'Cliquez pour l’afficher',
      archiveHint: 'Cliquez pour l’ouvrir en lecture seule, dans l’archive',
      inserted: 'Ajouté à votre message.',
      forYou: 'Pour vous',
      unread: 'Non lues',
      recent: 'Boîte de réception',
      markAll: 'Tout marquer comme lu',
      markRead: 'Marquer comme lu dans Squadron, il reste ici jusqu’à ce que vous partiez',
      markUnread: 'Marquer comme non lu',
      nothingNew: 'Rien de nouveau pour vous dans Asana.',
      nothingYet: 'Votre boîte de réception Asana est vide.',
      caughtUp: 'Vous êtes à jour',
      quiet: 'Boîte vide',
      seeRecent: 'Voir toute la boîte →',
      lz: { assigned: 'Assignée', mention: 'Mentionné', comment: 'Commentaire', done: 'Terminée', status: 'Déplacée', due: 'Échéance', other: 'Mise à jour' },
      today: 'Aujourd’hui',
      yesterday: 'Hier',
      earlier: 'Plus tôt',
      sendHere: 'Envoyer à cet agent',
      sendHereHint: 'La tâche va dans le message que vous écrivez à cet agent',
      chooseAgent: 'Un autre agent du projet, ou un nouveau',
      newAgent: 'Nouvel agent',
      newAgentHint: 'Haiku écrit le premier message à partir de la tâche',
      searchAgent: 'Chercher un agent',
      noAgentMatch: 'Aucun agent ne correspond.',
      openOnly: 'Agents ouverts du projet, les archivés ne sont pas listés.',
      fromTicket: 'de cette tâche',
      pageNoSend: 'Liez son projet Asana à un projet Squadron dans l’onglet Projets pour lancer un agent d’ici.',
      briefing: 'Haiku écrit la consigne…',
      description: 'Description',
      subtasks: 'Sous-tâches',
      blockedBy: 'Bloquée par',
      blocking: 'Bloque',
      files: 'Pièces jointes',
      comments: 'Commentaires',
      searchComments: 'Chercher dans les commentaires',
      newest: 'Récents',
      oldest: 'Anciens',
      hiddenThreads: (n) => `${n} commentaire${n > 1 ? 's' : ''} sans correspondance masqué${n > 1 ? 's' : ''}.`,
      noCommentMatch: 'Aucun commentaire ne correspond.',
      prevMatch: 'Correspondance précédente (Maj+Entrée)',
      nextMatch: 'Correspondance suivante (Entrée)',
      showMore: 'Afficher plus',
      showLess: 'Afficher moins',
      likes: (n) => `${n} J’aime`,
      moreFields: (n) => `${n} champ${n > 1 ? 's' : ''} de plus`,
      fewerFields: 'Moins de champs',
      noComment: 'Aucun commentaire.',
      assignee: 'Assigné',
      reporter: 'Créée par',
      priority: 'Priorité',
      kind: 'Type',
      kinds: { default_task: 'Tâche', milestone: 'Jalon', approval: 'Validation' },
      status: 'Section',
      completed: 'Terminée',
      completedAt: (d) => `Terminée ${d}`,
      due: 'Échéance',
      dueBuckets: { overdue: 'En retard', today: 'Aujourd’hui', week: '7 prochains jours', later: 'Plus tard', none: 'Sans échéance' },
      noPriority: 'Sans priorité',
      project: 'Projet',
      projectsField: 'Projets',
      allProjects: 'Tous les projets',
      show: 'Afficher',
      parent: 'Tâche parente',
      tags: 'Tags',
      followers: 'Collaborateurs',
      updated: 'Mise à jour',
      unassigned: 'Non assignée',
      opening: 'Ouverture…',
      noProjects: 'Aucun projet visible avec ce compte.',
      shown: (shown, total) => `${shown} sur ${total}`,
      count: (n) => `${n} tâche${n > 1 ? 's' : ''}`,
      reset: 'Réinitialiser les filtres',
      noAccess: 'pas d’accès',
      cannotSee: (name) => ['Votre compte Asana ne voit pas ', name, '.'],
      details: 'Détails',
      deniedTitle: (name) => `Pas d’accès à ${name}`,
      deniedText: 'Le compte lié à ce projet ne le voit plus. Demandez à y être ajouté dans Asana, ou liez-le avec un autre compte.',
      filters: 'Filtres',
      columns: 'Sections',
      hideFilters: 'Masquer les filtres',
      showFilters: 'Afficher les filtres',
      asanaOrder: 'Ordre Asana',
      dragColumn: 'Glissez pour déplacer la section',
      openInAsana: 'Ouvrir dans Asana',
      external: 'Lien externe',
    }
  : {
      loading: 'Loading…',
      loadingSprint: 'Loading the tasks…',
      notLinked: (n) => `${n} is not linked to Asana`,
      notLinkedHint: 'Choose its Asana projects to see their tasks here and send them to this agent.',
      projectsTab: 'Projects',
      projectsHint: 'Link each Squadron project to its Asana projects: its agents then see their tasks and can receive them.',
      notLinkedShort: 'Not linked',
      link: 'Link',
      edit: 'Edit',
      noTabs: 'No Squadron project.',
      noAccount: 'Add an Asana account in Settings › Extensions › Asana: your email and a personal access token (Asana › My settings › Apps › Developer console).',
      setup: 'Asana projects of this project',
      setupHint: 'The panel shows the open tasks of the chosen projects, by section, and those completed in the last 7 days. Projects linked in the commits come first.',
      filter: 'Filter the projects',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      save: 'Save',
      cancel: 'Cancel',
      sprint: 'Tasks',
      search: 'Search a task',
      mine: 'Mine',
      mineOnly: 'Mine only',
      doneToo: 'Completed, last 7 days',
      noSprint: 'No open task in these projects.',
      noMatch: 'No task matches.',
      refresh: 'Reload',
      settings: 'Choose the Asana projects',
      hideAsana: 'Hide Asana for this project',
      back: 'Back to the tasks',
      list: 'List',
      board: 'Board',
      view: 'View',
      brief: 'Turn into an instruction',
      briefHint: 'Haiku writes the instruction and how to check it is done, then adds it to your message with the task.',
      launch: 'Launch agent',
      launchHint: 'Opens the New agent window, filled by Haiku from the task.',
      launching: 'Haiku is preparing the instructions…',
      launched: (name) => `Agent “${name}” started.`,
      agent: 'Agent',
      agentHint: 'Launch a new agent or resume an agent of this task',
      launchNew: 'Launch a new agent',
      resumeHead: 'Resume an agent',
      states: { working: 'Working', waiting: 'Waiting for you', done: 'Done', interrupted: 'Interrupted', error: 'Error' },
      archived: 'Archived',
      waitingFor: { permission: 'asks for a permission', question: 'asks a question' },
      running: (tool) => `running ${tool}`,
      errors: { crash: 'its process stopped', api: 'refused by Claude’s API', mcp: 'an MCP server failed' },
      forTime: (d) => `for ${d}`,
      branch: 'Branch',
      launchedAt: 'Launched',
      showHint: 'Click to show it',
      archiveHint: 'Click to open it read only, in the archive',
      inserted: 'Added to your message.',
      forYou: 'For you',
      unread: 'Unread',
      recent: 'Inbox',
      markAll: 'Mark all as read',
      markRead: 'Mark as read in Squadron, it stays here until you leave',
      markUnread: 'Mark as unread',
      nothingNew: 'Nothing new for you in Asana.',
      nothingYet: 'Your Asana inbox is empty.',
      caughtUp: 'All caught up',
      quiet: 'Empty inbox',
      seeRecent: 'See the whole inbox →',
      lz: { assigned: 'Assigned', mention: 'Mentioned', comment: 'Commented', done: 'Completed', status: 'Moved', due: 'Due date', other: 'Updated' },
      today: 'Today',
      yesterday: 'Yesterday',
      earlier: 'Earlier',
      sendHere: 'Send to this agent',
      sendHereHint: 'The task goes into the message you are writing to this agent',
      chooseAgent: 'Another agent of the project, or a new one',
      newAgent: 'New agent',
      newAgentHint: 'Haiku writes the first message from the task',
      searchAgent: 'Search an agent',
      noAgentMatch: 'No agent matches.',
      openOnly: 'Open agents of the project, archived ones are not listed.',
      fromTicket: 'from this task',
      pageNoSend: 'Link its Asana project to a Squadron project in the Projects tab to start an agent from here.',
      briefing: 'Haiku is writing the instruction…',
      description: 'Description',
      subtasks: 'Subtasks',
      blockedBy: 'Blocked by',
      blocking: 'Blocking',
      files: 'Attachments',
      comments: 'Comments',
      searchComments: 'Search the comments',
      newest: 'Newest',
      oldest: 'Oldest',
      hiddenThreads: (n) => `${n} comment${n > 1 ? 's' : ''} without a match hidden.`,
      noCommentMatch: 'No comment matches.',
      prevMatch: 'Previous match (Shift+Enter)',
      nextMatch: 'Next match (Enter)',
      showMore: 'Show more',
      showLess: 'Show less',
      likes: (n) => `${n} like${n > 1 ? 's' : ''}`,
      moreFields: (n) => `${n} more field${n > 1 ? 's' : ''}`,
      fewerFields: 'Fewer fields',
      noComment: 'No comment.',
      assignee: 'Assignee',
      reporter: 'Created by',
      priority: 'Priority',
      kind: 'Type',
      kinds: { default_task: 'Task', milestone: 'Milestone', approval: 'Approval' },
      status: 'Section',
      completed: 'Completed',
      completedAt: (d) => `Completed ${d}`,
      due: 'Due',
      dueBuckets: { overdue: 'Overdue', today: 'Today', week: 'Next 7 days', later: 'Later', none: 'No due date' },
      noPriority: 'No priority',
      project: 'Project',
      projectsField: 'Projects',
      allProjects: 'All projects',
      show: 'Show',
      parent: 'Parent task',
      tags: 'Tags',
      followers: 'Collaborators',
      updated: 'Updated',
      unassigned: 'Unassigned',
      opening: 'Opening…',
      noProjects: 'No project visible with this account.',
      shown: (shown, total) => `${shown} of ${total}`,
      count: (n) => `${n} task${n > 1 ? 's' : ''}`,
      reset: 'Reset filters',
      noAccess: 'no access',
      cannotSee: (name) => ['Your Asana account cannot see ', name, '.'],
      details: 'Details',
      deniedTitle: (name) => `No access to ${name}`,
      deniedText: 'The account linked to this project cannot see it anymore. Ask to be added to it in Asana, or link it with another account.',
      filters: 'Filters',
      columns: 'Sections',
      hideFilters: 'Hide the filters',
      showFilters: 'Show the filters',
      asanaOrder: 'Asana order',
      dragColumn: 'Drag to move the section',
      openInAsana: 'Open in Asana',
      external: 'External link',
    }

const emptyFilters = () => ({ mine: false, done: false, people: [], hidden: { status: [], kind: [], priority: [], bucket: [] } })

const state = {
  view: 'loading',
  layout: 'list',
  rail: true,
  order: [],
  project: '',
  accounts: [],
  sources: [],
  launched: {},
  menu: '',
  menuFor: null,
  peek: '',
  sprint: null,
  loading: false,
  query: '',
  source: '',
  f: emptyFilters(),
  ticket: null,
  commentQuery: '',
  commentCur: 0,
  openComments: new Set(),
  allFields: false,
  avatars: {},
  images: {},
  newest: true,
  error: '',
  note: '',
  busy: '',
  thumbs: {},
  projects: {},
  mentions: {},
  chosen: [],
  filter: '',
  tab: 'sprint',
  events: [],
  seen: new Set(),
  evFilter: 'unread',
  peers: null,
  agentQuery: '',
  pageTab: 'events',
  links: null,
  editing: null,
}

const send = (type, extra = {}) => squadron.send({ ...extra, type, to: me })

let kept = ''
const snapshot = () => JSON.stringify({ source: state.source, f: state.f })
let placed = ''

function remember() {
  if (!PAGE && !state.project) return
  if (![PAGE ? 'inbox' : 'sprint', 'ticket'].includes(state.view)) return
  const now = JSON.stringify({ tab: PAGE ? state.pageTab : state.tab, filter: state.evFilter, ticket: state.view === 'ticket' && state.ticket ? { account: state.ticket.account, key: state.ticket.key } : null })
  if (now === placed) return
  placed = now
  send('place', { place: JSON.parse(now) })
}

function reopen(p = {}) {
  if (p.filter === 'all') state.evFilter = 'all'
  if (p.ticket?.key && state.accounts.some((a) => a.id === p.ticket.account)) openTicket(p.ticket.account, p.ticket.key)
}

function keep() {
  const now = snapshot()
  if (!state.project || now === kept) return
  kept = now
  send('filters', { filters: JSON.parse(now) })
}

function restore(saved = {}) {
  const empty = emptyFilters()
  const f = saved.f || {}
  const list = (v) => (Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [])
  state.source = state.sources.some((s) => `${s.account}:${s.key}` === saved.source) ? saved.source : ''
  state.f = { mine: f.mine === true, done: f.done === true, people: list(f.people), hidden: Object.fromEntries(Object.keys(empty.hidden).map((k) => [k, list(f.hidden?.[k])])) }
  kept = snapshot()
}

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'style') el.style.cssText = v
    else if (k === 'checked' || k === 'value') el[k] = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const child of children.flat(Infinity)) if (child !== null && child !== undefined && child !== false) el.append(child instanceof Node ? child : String(child))
  return el
}

const initials = (name) =>
  (name || '?')
    .split(/\s+/)
    .map((w) => w[0])
    .slice(0, 2)
    .join('')
    .toUpperCase()

const RANK = { new: 0, indeterminate: 1, done: 2 }
const URGENCY = ['', '▼', '═', '▲']
const FACETS = [
  ['bucket', T.due],
  ['priority', T.priority],
  ['kind', T.kind],
]
const BUCKETS = ['overdue', 'today', 'week', 'later', 'none']
const toggle = (list, v) => (list.includes(v) ? list.filter((x) => x !== v) : [...list, v])
const inSource = (t, s) => t.account === s.account && t.projects.includes(s.key)

function avatar(name, mine) {
  return name ? h('span', { class: `who${mine ? ' mine' : ''}`, title: name }, initials(name)) : h('span', { class: 'who nobody', title: T.unassigned }, '?')
}

const columnOf = (t) => t.column || t.status
const KIND = { milestone: '◆', approval: '✓' }
const kindMark = (t) => KIND[t.kind] && h('span', { class: 'akind', title: T.kinds[t.kind] }, KIND[t.kind])
const check = (t) => t.completed && h('span', { class: 'check on', title: T.completed })

function dueInfo(due) {
  if (!due) return { bucket: 'none', text: '' }
  const timed = due.length > 10
  const at = new Date(timed ? due : `${due}T00:00:00`)
  if (isNaN(at)) return { bucket: 'none', text: '' }
  const days = Math.round((new Date(at).setHours(0, 0, 0, 0) - new Date().setHours(0, 0, 0, 0)) / 864e5)
  const bucket = days < 0 ? 'overdue' : days === 0 ? 'today' : days <= 7 ? 'week' : 'later'
  const time = timed ? ` ${at.toLocaleTimeString(lang, { hour: 'numeric', minute: '2-digit' })}` : ''
  const date = days === 0 ? T.dueBuckets.today : at.toLocaleDateString(lang, { day: 'numeric', month: 'short', year: at.getFullYear() === new Date().getFullYear() ? undefined : 'numeric' })
  return { bucket, text: `${date}${time}` }
}

function dueChip(t) {
  const d = dueInfo(t.due)
  return d.text && h('span', { class: `due ${t.completed ? '' : d.bucket}` }, d.text)
}
const tagChips = (t) => (t.tags || []).map((g) => h('span', { class: `tag c${g.color}` }, g.name))

function rank(g) {
  const custom = state.order.indexOf(g.status)
  if (custom >= 0) return custom
  const asana = (state.sprint?.columns ?? []).indexOf(g.status)
  if (asana >= 0) return 1000 + asana
  return 2000 + (RANK[g.category] ?? 1)
}

function columnsOf(list, board = false) {
  const groups = board ? (state.sprint?.columns ?? []).map((status) => ({ status, category: '', tickets: [] })) : []
  for (const t of list) {
    const g = groups.find((g) => g.status === columnOf(t))
    if (g) g.tickets.push(t), (g.category ||= t.category)
    else groups.push({ status: columnOf(t), category: t.category, tickets: [t] })
  }
  return groups.sort((a, b) => rank(a) - rank(b))
}

function move(name, before) {
  const names = columnsOf(state.sprint?.tickets ?? [], true).map((g) => g.status)
  const next = names.filter((n) => n !== name)
  const at = before === null ? next.length : next.indexOf(before)
  next.splice(at < 0 ? next.length : at, 0, name)
  if (next.join('\n') === names.join('\n')) return
  state.order = next
  send('order', { order: next })
  render()
}

function drag(event, name) {
  if (event.button !== 0) return
  const box = event.currentTarget.closest('.columns')
  const sections = [...box.querySelectorAll(':scope > section')]
  const from = event.currentTarget.closest('section')
  const start = event.clientX
  let target = undefined
  const mark = (x) => {
    sections.forEach((s) => s.classList.remove('drop-before', 'drop-after'))
    const after = sections.find((s) => {
      const r = s.getBoundingClientRect()
      return x < r.left + r.width / 2
    })
    target = after ? after.getAttribute('aria-label') : null
    if (after) after.classList.add('drop-before')
    else sections.at(-1)?.classList.add('drop-after')
  }
  const moveHandler = (e) => {
    if (Math.abs(e.clientX - start) < 6 && target === undefined) return
    from.classList.add('dragging')
    mark(e.clientX)
  }
  const up = () => {
    removeEventListener('pointermove', moveHandler)
    removeEventListener('pointerup', up)
    from.classList.remove('dragging')
    sections.forEach((s) => s.classList.remove('drop-before', 'drop-after'))
    if (target !== undefined && target !== name) move(name, target)
  }
  addEventListener('pointermove', moveHandler)
  addEventListener('pointerup', up)
}

function loadSprint() {
  state.loading = true
  state.error = ''
  send('sprint')
  render()
}

function openTicket(account, key) {
  state.view = 'ticket'
  state.ticket = { account, key, loading: true }
  state.commentQuery = ''
  state.commentCur = 0
  state.openComments = new Set()
  state.allFields = false
  state.error = ''
  state.note = ''
  state.busy = ''
  send('ticket', { account, key })
  render()
  scrollTo(0, 0)
}

function spinner(label, small) {
  return h('div', { class: small ? 'loading small' : 'loading' }, h('span', { class: 'spinner' }), label && h('span', {}, label))
}

function openSetup() {
  state.view = 'setup'
  state.chosen = state.sources.map((s) => ({ ...s }))
  state.filter = ''
  for (const a of state.accounts) if (!state.projects[a.id]) send('projects', { account: a.id })
  render()
}

function launch(t) {
  state.menu = ''
  state.peek = ''
  state.busy = `launch:${t.key}`
  state.error = ''
  state.note = state.view === 'ticket' ? T.launching : ''
  send('launch', { account: t.account, key: t.key, title: t.title })
  render()
}

squadron.on((msg) => {
  if (!msg || (msg.to !== me && msg.to !== '*')) return
  switch (msg.type) {
    case 'changed':
      return send('ready')
    case 'init':
      state.events = msg.events || []
      loadAvatars(state.events)
      if (msg.page) {
        const first = state.view === 'loading'
        state.accounts = msg.accounts
        state.view = state.view === 'ticket' ? 'ticket' : 'inbox'
        send('links')
        if (first) {
          if (msg.place?.tab === 'projects') state.pageTab = 'projects'
          reopen(msg.place)
        }
        break
      }
      state.project = msg.project
      state.agent = msg.agent || ''
      state.accounts = msg.accounts
      state.sources = msg.sources
      state.launched = msg.launched || {}
      state.layout = msg.view === 'board' ? 'board' : 'list'
      state.rail = msg.rail !== false
      state.order = msg.order || []
      state.projects = {}
      restore(msg.filters)
      if (!msg.accounts.length) state.view = 'noAccount'
      else if (!msg.sources.length) state.view = 'welcome'
      else {
        const p = msg.place || {}
        state.view = 'sprint'
        state.tab = p.tab === 'foryou' ? 'foryou' : 'sprint'
        loadSprint()
        reopen(p)
        return
      }
      break
    case 'sprint':
      for (const t of msg.tickets) t.bucket = dueInfo(t.due).bucket
      state.sprint = msg
      state.loading = false
      break
    case 'open':
      return openTicket(msg.account, msg.key)
    case 'ticket':
      state.ticket = msg.ticket
      for (const f of msg.ticket.attachments) if (f.local && f.mime.startsWith('image/') && !state.thumbs[f.id]) send('thumb', { account: msg.ticket.account, id: f.id })
      for (const text of [msg.ticket.description, ...msg.ticket.comments.map((c) => c.body)])
        for (const line of (text || '').split('\n')) {
          const f = pictureOf(line)
          if (f && !(f.id in state.images)) {
            state.images[f.id] = ''
            send('image', { account: msg.ticket.account, id: f.id })
          }
        }
      for (const src of Object.values(msg.ticket.avatars || {}))
        if (!(src in state.avatars)) {
          state.avatars[src] = ''
          send('avatar', { src })
        }
      break
    case 'thumb':
      state.thumbs[msg.id] = msg.url
      break
    case 'avatar':
      state.avatars[msg.src] = msg.url
      break
    case 'image':
      state.images[msg.id] = msg.url
      break
    case 'opened':
    case 'launch':
      state.busy = ''
      if (msg.type === 'launch') state.note = ''
      break
    case 'launched':
      if (msg.project !== state.project) return
      state.launched = msg.launched || state.launched
      if (state.view === 'ticket' && state.ticket?.key === msg.key) state.note = T.launched(msg.agent)
      break
    case 'agents':
      state.launched = msg.launched || {}
      break
    case 'resumed':
    case 'read':
    case 'sent':
      return
    case 'events':
      state.events = msg.events || []
      loadAvatars(state.events)
      break
    case 'peers':
      state.peers = msg.agents || []
      return floating()
    case 'inserted':
    case 'briefed':
      state.busy = ''
      state.note = T.inserted
      break
    case 'projects':
      state.projects[msg.account] = msg.projects
      state.mentions = { ...state.mentions, ...msg.mentions }
      break
    case 'sources':
    case 'hidden':
      return
    case 'links':
      state.links = msg.projects || []
      state.editing = null
      state.error = ''
      break
    case 'error':
      if (msg.for === 'thumb' || msg.for === 'avatar' || msg.for === 'image') return
      if (msg.for === 'sprint') {
        state.loading = false
        state.sprint = { tickets: [], sprints: [], errors: [msg.message] }
      } else if (msg.for === 'ticket') state.ticket = { ...state.ticket, loading: false, failed: true }
      if (msg.for === 'projects') state.projects[msg.account || ''] = []
      state.busy = ''
      state.note = ''
      state.error = msg.for === 'sprint' ? '' : msg.message
      break
  }
  render()
})

const KINDS = ['assigned', 'mention', 'comment', 'done', 'status', 'due', 'other']

function loadAvatars(list) {
  for (const e of list) {
    if (!e.avatar || e.avatar in state.avatars) continue
    state.avatars[e.avatar] = ''
    send('avatar', { src: e.avatar })
  }
}

const ownEvents = () => (PAGE ? state.events : state.events.filter((e) => e.folder === state.project))
const unreadCount = () => ownEvents().filter((e) => e.unread).length
const shownEvents = () => ownEvents().filter((e) => state.evFilter !== 'unread' || e.unread || state.seen.has(e.id))

function markRead(list, unread = false) {
  const ids = list.filter((e) => e.unread !== unread).map((e) => e.id)
  if (!ids.length) return
  for (const e of list) {
    e.unread = unread
    state.seen.add(e.id)
  }
  send('read', { ids, unread })
}

function openEvent(e) {
  markRead(state.events.filter((x) => x.unread && x.account === e.account && x.key === e.key))
  openTicket(e.account, e.key)
}

function grouped(list) {
  const out = []
  for (const e of list) {
    const prev = out.at(-1)
    if (prev && prev.who === e.who && prev.key === e.key && prev.account === e.account && prev.last - e.at < 600000) {
      prev.list.push(e)
      prev.unread ||= e.unread
      prev.last = e.at
    } else out.push({ ...e, list: [e], last: e.at })
  }
  return out
}

function dayOf(at) {
  const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / 864e5)
  return days <= 0 ? T.today : days === 1 ? T.yesterday : T.earlier
}

const site = (u) => {
  try {
    return `${new URL(u).hostname}/…`
  } catch {
    return u
  }
}

function chips(said, names) {
  const text = said.replace(/\[([^\]]+)\]\((https?:[^)\s]+)\)?/g, (_, label, url) => (label === url || label.startsWith('http') ? site(url) : label))
  if (!names?.length) return text
  const re = new RegExp(`(@(?:${[...names].sort((a, b) => b.length - a.length).map(escapeRe).join('|')}))`)
  return text.split(re).map((part, i) => (i % 2 ? h('span', { class: 'at' }, part) : part))
}

function eventRow(g) {
  const stop = (fn) => (ev) => (ev.stopPropagation(), fn())
  const kinds = KINDS.filter((k) => g.list.some((e) => e.kind === k))
  const said = g.list.find((e) => ['comment', 'mention'].includes(e.kind) && e.text)
  const status = g.list.find((e) => ['status', 'due', 'done', 'other'].includes(e.kind) && e.text)?.text
  const src = state.avatars[g.avatar]
  return h(
    'div',
    { class: `ev${g.unread ? ' unread' : ''}`, role: 'button', tabindex: '0', onclick: () => openEvent(g), onkeydown: (k) => k.key === 'Enter' && openEvent(g) },
    h('span', { class: 'evdot' }),
    h('span', { class: 'who md', title: g.who }, src ? h('img', { src, alt: '' }) : initials(g.who)),
    h(
      'div',
      { class: 'what' },
      h('div', { class: 'l1' }, h('b', {}, g.who), kinds.map((k) => h('span', { class: `lz ${k}` }, T.lz[k])), status && h('span', { class: 'st' }, status)),
      h('div', { class: 'l2' }, g.code && h('span', { class: 'jk' }, g.code), h('span', { class: 'title' }, g.title), PAGE && g.project && h('span', { class: 'pj' }, g.project)),
      said && h('div', { class: 'bubble' }, h('div', { class: 'cl' }, chips(said.text, said.mentions))),
    ),
    h('span', { class: 'when' }, ago(g.at)),
    h(
      'span',
      { class: 'acts' },
      g.unread
        ? h('button', { class: 'icon', title: T.markRead, 'aria-label': T.markRead, onclick: stop(() => (markRead(g.list), render())) }, '✓')
        : h('button', { class: 'icon', title: T.markUnread, 'aria-label': T.markUnread, onclick: stop(() => (markRead(g.list, true), render())) }, '●'),
    ),
  )
}

function timeline() {
  const list = grouped(shownEvents())
  if (!list.length) return eventsEmpty()
  const days = new Map()
  for (const g of list) {
    const d = dayOf(g.at)
    if (!days.has(d)) days.set(d, [])
    days.get(d).push(g)
  }
  return [...days].map(([d, l]) => [h('h3', { class: 'day' }, d), l.map(eventRow)])
}

function eventTools() {
  const n = unreadCount()
  const events = state.pageTab === 'events'
  const seg = (value, ...label) => h('button', { 'aria-pressed': String(events && state.evFilter === value), onclick: () => ((state.evFilter = value), (state.pageTab = 'events'), render()) }, ...label)
  const loose = (state.links || []).filter((p) => !p.sources.length).length
  return h(
    'div',
    { class: 'tools' },
    h('span', { class: 'segments' }, seg('unread', T.unread, n > 0 && h('span', { class: 'ucount' }, n)), seg('all', T.recent)),
    h('span', { class: 'spacer' }),
    events && n > 0 && h('button', { class: 'reset', onclick: () => (markRead(ownEvents()), render()) }, T.markAll),
    PAGE && h('span', { class: 'segments' }, h('button', { 'aria-pressed': String(!events), onclick: () => ((state.pageTab = 'projects'), render()) }, T.projectsTab, loose > 0 && h('span', { class: 'ncount' }, loose))),
  )
}

function eventsEmpty() {
  const unread = state.evFilter === 'unread'
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('width', '20')
  svg.setAttribute('height', '20')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  svg.innerHTML = unread ? '<path d="M5 12.5l4.5 4.5L19 7.5"/>' : '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2 2 0 0 0 4 0"/>'
  return h(
    'div',
    { class: 'calm' },
    h('span', { class: unread ? 'mark done' : 'mark' }, svg),
    h('p', { class: 'big' }, unread ? T.caughtUp : T.quiet),
    h('p', { class: 'sub' }, unread ? T.nothingNew : T.nothingYet),
    unread && h('button', { class: 'see', onclick: () => ((state.evFilter = 'all'), render()) }, T.seeRecent),
  )
}

function tabs() {
  const title = state.sprint?.sprints?.length ? state.sprint.sprints.join(' · ') : T.sprint
  const n = unreadCount()
  const tab = (value, ...label) => h('button', { 'aria-pressed': String(state.tab === value), onclick: () => ((state.tab = value), render()) }, ...label)
  return h('span', { class: 'segments tabs' }, tab('sprint', title), tab('foryou', T.forYou, n > 0 && h('span', { class: 'ucount' }, n)))
}

function forYouView() {
  return [h('div', { class: 'bar' }, tabs()), eventTools(), h('div', { class: 'body events' }, timeline())]
}

function inboxView() {
  if (!state.accounts.length) return noAccount()
  if (state.pageTab === 'projects') return [eventTools(), linksView()]
  return [eventTools(), h('div', { class: 'body events' }, timeline())]
}

function bar(title, ...buttons) {
  return h('div', { class: 'bar' }, h('h2', {}, title), ...buttons)
}

function logo() {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('width', '22')
  svg.setAttribute('height', '22')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  svg.setAttribute('class', 'logo')
  svg.innerHTML = '<circle cx="12" cy="6.8" r="4.6"/><circle cx="5.6" cy="16.6" r="4.6"/><circle cx="18.4" cy="16.6" r="4.6"/>'
  return svg
}

function welcome() {
  const name = state.project.replace(/\/+$/, '').split('/').pop()
  return [
    bar('Asana'),
    h(
      'div',
      { class: 'body' },
      h('div', { class: 'calm' }, h('span', { class: 'mark done' }, logo()), h('p', { class: 'big' }, T.notLinked(name)), h('p', { class: 'sub' }, T.notLinkedHint), h('button', { class: 'primary go', onclick: openSetup }, T.settings), h('button', { class: 'see quiet', onclick: hide }, T.hideAsana), state.error && h('p', { class: 'bad' }, state.error)),
    ),
  ]
}

function editLinks(p) {
  state.editing = p.folder
  state.chosen = p.sources.map((s) => ({ ...s }))
  state.filter = ''
  state.mentions = {}
  state.error = ''
  for (const a of state.accounts) send('projects', { account: a.id, folder: p.folder })
  render()
}

function linkRow(p) {
  const editing = state.editing === p.folder
  const color = /^#[0-9a-f]{6}$/i.test(p.color || '') ? p.color : ''
  const head = h(
    'div',
    { class: 'phead' },
    h('span', { class: 'pdot', style: color && `background:${color}` }),
    h('span', { class: 'pname' }, p.name),
    p.sources.length ? h('span', { class: 'links' }, p.sources.map((s) => h('span', { class: 'jchip' }, s.name))) : h('span', { class: 'unlinked' }, T.notLinkedShort),
    !editing && h('button', { class: p.sources.length ? 'ghost' : '', onclick: () => editLinks(p) }, p.sources.length ? T.edit : T.link),
  )
  if (!editing) return h('div', { class: 'prow' }, head)
  return h(
    'div',
    { class: 'prow' },
    head,
    h(
      'div',
      { class: 'inner' },
      h('div', { class: 'tools' }, filterInput('.inner .tools input')),
      pickers(),
      h('div', { class: 'end' }, h('button', { class: 'ghost', onclick: () => ((state.editing = null), render()) }, T.cancel), h('button', { class: 'primary', onclick: () => send('sources', { folder: p.folder, sources: state.chosen }) }, T.save)),
    ),
  )
}

function linksView() {
  if (!state.links) return h('div', { class: 'body' }, spinner())
  const sorted = [...state.links].sort((a, b) => (a.sources.length > 0) - (b.sources.length > 0))
  return h('div', { class: 'body' }, h('p', { class: 'note' }, T.projectsHint), state.error && h('p', { class: 'bad' }, state.error), sorted.length ? h('div', { class: 'plist' }, sorted.map(linkRow)) : h('p', { class: 'empty' }, T.noTabs))
}

function noAccount() {
  return [bar('Asana'), h('div', { class: 'body' }, h('p', { class: 'note' }, T.noAccount))]
}

function scope() {
  const source = state.sources.find((s) => `${s.account}:${s.key}` === state.source)
  const all = state.sprint?.tickets ?? []
  return source ? all.filter((t) => inSource(t, source)) : all
}

const sourceId = (s) => `${s.account}:${s.key}`
const sourceName = (s) => s.name
const isDenied = (s) => (state.sprint?.denied ?? []).includes(sourceId(s))
const blocked = () => state.sources.filter((s) => isDenied(s) && (!state.source || state.source === sourceId(s)))

function notices(pad) {
  if (!scope().length) return []
  return blocked().map((s) =>
    h('div', { class: `notice${pad ? ' pad' : ''}` }, h('span', { class: 'mark', 'aria-hidden': 'true' }), h('span', {}, T.cannotSee(h('b', {}, sourceName(s)))), h('button', { class: 'reset', onclick: () => ((state.source = sourceId(s)), (state.f = emptyFilters()), render()) }, T.details)),
  )
}

function deniedCards() {
  if (scope().length) return []
  return blocked().map((s) => h('div', { class: 'denied' }, h('h4', {}, T.deniedTitle(sourceName(s))), h('p', {}, T.deniedText), h('button', { class: 'primary', onclick: openSetup }, T.settings)))
}

function everyone(list) {
  const names = [...new Set(list.map((t) => t.assignee).filter(Boolean))].sort()
  return [...names, ...(list.some((t) => !t.assignee) ? [''] : [])]
}

function visible() {
  const q = state.query.trim().toLowerCase()
  const f = state.f
  return scope().filter(
    (t) =>
      (!f.mine || t.mine) &&
      (f.done || !t.completed) &&
      (!f.people.length || f.people.includes(t.assignee || '')) &&
      !f.hidden.status.includes(columnOf(t)) &&
      FACETS.every(([k]) => !f.hidden[k].includes(t[k])) &&
      (!q || `${t.code} ${t.title}`.toLowerCase().includes(q)),
  )
}

const filtered = () => {
  const f = state.f
  return f.mine || f.done || f.people.length || state.query.trim() || Object.values(f.hidden).some((l) => l.length)
}

function reset() {
  state.f = emptyFilters()
  state.query = ''
  render()
}

function ticketRow(t) {
  return h(
    'button',
    { class: `row${t.completed ? ' done' : ''}`, onclick: () => openTicket(t.account, t.key), title: [t.kind, t.priority].filter(Boolean).join(' · ') },
    check(t),
    t.code && h('span', { class: 'key' }, t.code),
    h('span', { class: 'title' }, kindMark(t), t.title),
    dueChip(t),
    avatar(t.assignee, t.mine),
  )
}

function list() {
  const box = h('div', { class: 'body', id: 'list' })
  if (state.loading && !state.sprint) return skeleton(box, false), box
  for (const e of state.sprint?.errors ?? []) box.append(h('p', { class: 'bad' }, e))
  if (state.error) box.append(h('p', { class: 'bad' }, state.error))
  const cards = deniedCards()
  if (cards.length) return box.append(...cards), box
  box.append(...notices())
  const shown = visible()
  if (!shown.length) box.append(h('p', { class: 'empty' }, state.sprint?.tickets.length ? T.noMatch : T.noSprint))
  for (const g of columnsOf(shown)) box.append(h('h3', {}, g.status, h('small', {}, g.tickets.length)), ...g.tickets.map(ticketRow))
  return box
}

function spark() {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('width', '13')
  svg.setAttribute('height', '13')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  svg.innerHTML = '<path d="M12 3l2.4 5.6L20 11l-5.6 2.4L12 19l-2.4-5.6L4 11l5.6-2.4z"/>'
  return svg
}

const lang = fr ? 'fr' : 'en'
const UNITS = [
  ['day', 86400000],
  ['hour', 3600000],
  ['minute', 60000],
]

function span(ms) {
  const [unit, size] = UNITS.find(([, size]) => ms >= size) || UNITS.at(-1)
  return new Intl.NumberFormat(lang, { style: 'unit', unit, unitDisplay: 'short' }).format(Math.max(1, Math.floor(ms / size)))
}

function ago(at) {
  const ms = Date.now() - at
  const [unit, size] = UNITS.find(([, size]) => ms >= size) || ['second', 1000]
  return new Intl.RelativeTimeFormat(lang, { numeric: 'auto' }).format(-Math.floor(ms / size), unit)
}

const agentsOf = (key) => state.launched[key] || []
const stateOf = (a) => (a.archived ? 'archived' : a.status)
const labelOf = (a) => (a.archived ? T.archived : T.states[a.status] || a.status)
const detailOf = (a) => (a.archived ? '' : a.status === 'waiting' ? T.waitingFor[a.waiting] : a.status === 'working' && a.tool ? T.running(a.tool) : a.status === 'error' ? T.errors[a.error] : '') || ''
const dot = (a) => h('span', { class: `adot ${stateOf(a)}` })

function chevron() {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('width', '12')
  svg.setAttribute('height', '12')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  svg.setAttribute('class', 'chevron')
  svg.innerHTML = '<path d="M6 9l6 6 6-6"/>'
  return svg
}

function agentButton(t, where) {
  const busy = state.busy === `launch:${t.key}`
  const agents = agentsOf(t.key)
  const primary = where === 'ticket'
  const spin = busy && h('span', { class: 'spin' }, '↻')
  if (!agents.length) return primary ? h('button', { class: 'primary', disabled: !!state.busy, title: T.launchHint, onclick: () => launch(t) }, spin, busy ? ' ' : null, T.launch) : h('button', { class: 'action', disabled: !!state.busy, title: T.launchHint, onclick: () => launch(t) }, spin || spark(), T.launch)
  const id = `${where}:${t.account}:${t.key}`
  const open = (e) => {
    e.stopPropagation()
    state.peek = ''
    state.menu = state.menu === id ? '' : id
    state.menuFor = t
    if (state.menu) send('agents')
    floating()
  }
  return h('button', { class: `agentbtn ${primary ? 'primary' : 'action'}`, 'data-menu': id, 'aria-haspopup': 'menu', 'aria-expanded': String(state.menu === id), disabled: !!state.busy, title: T.agentHint, onclick: open }, spin || dot(agents[0]), T.agent, h('span', { class: 'n' }, agents.length), chevron())
}

function resume(a) {
  state.menu = ''
  state.peek = ''
  state.error = ''
  send('resume', { agent: a.id })
  floating()
}

const layer = document.body.appendChild(h('div', { id: 'layer' }))
const clamp = (v, lo, hi) => Math.max(lo, Math.min(v, hi))

function floating() {
  document.querySelectorAll('[data-menu]').forEach((b) => b.setAttribute('aria-expanded', String(b.dataset.menu === state.menu)))
  const anchor = state.menu && [...document.querySelectorAll('[data-menu]')].find((b) => b.dataset.menu === state.menu)
  const t = state.menuFor
  if (anchor && t && state.menu.startsWith('send:')) return sendMenu(anchor, t)
  if (!anchor || !t || !agentsOf(t.key).length) {
    state.menu = ''
    state.peek = ''
    return layer.replaceChildren()
  }
  const agents = agentsOf(t.key)
  const menu = h(
    'div',
    { class: 'amenu', role: 'menu' },
    h('button', { class: 'aitem', role: 'menuitem', onclick: () => launch(t) }, spark(), T.launchNew),
    h('div', { class: 'asep' }),
    h('div', { class: 'ahead' }, T.resumeHead),
    agents.map((a) =>
      h(
        'button',
        { class: `aitem${a.archived ? ' old' : ''}`, role: 'menuitem', 'data-id': a.id, onmouseenter: (e) => peek(e.currentTarget, a), onmouseleave: unpeek, onfocus: (e) => peek(e.currentTarget, a), onblur: unpeek, onclick: () => resume(a) },
        dot(a),
        h('span', { class: 'what' }, h('span', { class: 'aname' }, a.name), h('small', {}, [labelOf(a), a.at ? ago(a.at) : ''].filter(Boolean).join(' · '))),
      ),
    ),
  )
  layer.replaceChildren(menu)
  const r = anchor.getBoundingClientRect()
  const m = menu.getBoundingClientRect()
  menu.style.left = `${clamp(r.left, 8, innerWidth - m.width - 8)}px`
  menu.style.top = `${r.bottom + 4 + m.height > innerHeight - 8 && r.top - 4 - m.height >= 8 ? r.top - 4 - m.height : r.bottom + 4}px`
  const hovered = state.peek && menu.querySelector(`[data-id="${CSS.escape(state.peek)}"]`)
  if (hovered) peek(hovered, agents.find((a) => a.id === state.peek))
}

function openSend(e, t) {
  e.stopPropagation()
  const id = `send:${t.account}:${t.key}`
  state.peek = ''
  state.menu = state.menu === id ? '' : id
  state.menuFor = t
  state.peers = null
  state.agentQuery = ''
  if (state.menu) send('peers', { account: t.account, key: t.key })
  floating()
}

function hide() {
  state.error = ''
  send('hide')
}

function place(menu, anchor) {
  const r = anchor.getBoundingClientRect()
  const m = menu.getBoundingClientRect()
  menu.style.left = `${clamp(r.left, 8, innerWidth - m.width - 8)}px`
  menu.style.top = `${r.bottom + 4 + m.height > innerHeight - 8 && r.top - 4 - m.height >= 8 ? r.top - 4 - m.height : r.bottom + 4}px`
}

function sendMenu(anchor, t) {
  const had = document.activeElement?.closest?.('#layer') || !layer.querySelector('.amenu.send')
  const launched = new Set(agentsOf(t.key).map((a) => a.id))
  const peers = (state.peers || []).slice().sort((a, b) => launched.has(b.id) - launched.has(a.id) || b.since - a.since)
  const none = h('p', { class: 'empty', hidden: true }, T.noAgentMatch)
  const filter = () => {
    const q = state.agentQuery.trim().toLowerCase()
    let n = 0
    layer.querySelectorAll('.aitem[data-name]').forEach((b) => {
      const ok = !q || b.dataset.name.includes(q)
      b.hidden = !ok
      n += ok
    })
    none.hidden = n > 0
  }
  const go = (a) => {
    state.menu = ''
    state.busy = ''
    send('send', { agent: a.id, account: t.account, key: t.key })
    floating()
  }
  const input = h('input', { type: 'search', placeholder: T.searchAgent, value: state.agentQuery, spellcheck: 'false', oninput: (e) => ((state.agentQuery = e.target.value), filter()) })
  const menu = h(
    'div',
    { class: 'amenu send', role: 'menu' },
    input,
    state.agent && h('button', { class: 'aitem', role: 'menuitem', 'data-name': T.newAgent.toLowerCase(), onclick: () => launch(t) }, spark(), h('span', { class: 'what' }, h('span', { class: 'aname' }, T.newAgent), h('small', {}, T.newAgentHint))),
    state.peers === null
      ? spinner(null, true)
      : peers.map((a) =>
          h(
            'button',
            { class: 'aitem', role: 'menuitem', 'data-name': (a.name || '').toLowerCase(), onclick: () => go(a) },
            dot(a),
            h('span', { class: 'what' }, h('span', { class: 'aname' }, a.name || '…'), h('small', {}, [labelOf(a), launched.has(a.id) && T.fromTicket].filter(Boolean).join(' · '))),
          ),
        ),
    none,
    h('p', { class: 'afoot' }, T.openOnly),
  )
  layer.replaceChildren(menu)
  filter()
  place(menu, anchor)
  if (had) {
    input.focus()
    input.setSelectionRange(input.value.length, input.value.length)
  }
}

function peek(item, a) {
  if (!a) return
  state.peek = a.id
  layer.querySelectorAll('.aitem.hot').forEach((x) => x.classList.remove('hot'))
  item.classList.add('hot')
  const facts = [a.branch && [T.branch, h('span', { class: 'mono' }, a.branch)], a.at && [T.launchedAt, ago(a.at)]].filter(Boolean)
  const box = h(
    'div',
    { class: 'apeek' },
    h('p', { class: 'ptitle' }, a.name),
    h('div', { class: 'pstate' }, dot(a), labelOf(a), h('small', {}, [detailOf(a), a.since && T.forTime(span(Date.now() - a.since))].filter(Boolean).join(' · '))),
    facts.length > 0 && h('dl', { class: 'facts' }, facts.map(([k, v]) => [h('dt', {}, k), h('dd', {}, v)])),
    h('p', { class: 'phint' }, a.archived ? T.archiveHint : T.showHint),
  )
  layer.querySelector('.apeek')?.remove()
  layer.append(box)
  const m = layer.querySelector('.amenu').getBoundingClientRect()
  const r = item.getBoundingClientRect()
  const b = box.getBoundingClientRect()
  let left = m.right + 6
  let top = clamp(r.top - 4, 8, innerHeight - b.height - 8)
  if (left + b.width > innerWidth - 8) left = m.left - 6 - b.width
  if (left < 8) {
    left = clamp(m.left, 8, innerWidth - b.width - 8)
    top = m.bottom + 6 + b.height <= innerHeight - 8 ? m.bottom + 6 : Math.max(8, m.top - 6 - b.height)
  }
  box.style.left = `${left}px`
  box.style.top = `${top}px`
}

function unpeek() {
  state.peek = ''
  layer.querySelectorAll('.aitem.hot').forEach((x) => x.classList.remove('hot'))
  layer.querySelector('.apeek')?.remove()
}

function closeMenu() {
  if (!state.menu) return
  state.menu = ''
  floating()
}

addEventListener('click', (e) => {
  if (!e.target.closest('#layer')) closeMenu()
})
addEventListener('scroll', (e) => e.target.closest?.('#layer') || closeMenu(), true)
addEventListener('resize', closeMenu)

const bone = (width) => h('span', { class: 'bone', style: width ? `width:${width}%` : null })

function skeleton(box, board) {
  box.setAttribute('aria-busy', 'true')
  box.setAttribute('aria-label', T.loadingSprint)
  if (!board) {
    for (const n of [4, 3]) box.append(h('h3', {}, bone(18)), ...Array.from({ length: n }, (_, i) => h('div', { class: 'row' }, bone(10), bone(50 + ((i * 17) % 30)))))
    return
  }
  for (const n of [3, 5, 2, 4])
    box.append(
      h(
        'section',
        { class: 'skeleton' },
        h('h4', {}, bone(35)),
        h('ul', {}, Array.from({ length: n }, (_, i) => h('li', { class: 'card' }, bone(30), bone(90), bone(55 + ((i * 23) % 35))))),
      ),
    )
}

function card(t) {
  return h(
    'li',
    { class: `card${t.completed ? ' done' : ''}` },
    h(
      'button',
      { class: 'open', title: t.title, onclick: () => openTicket(t.account, t.key) },
      h(
        'span',
        { class: 'meta' },
        check(t),
        t.code && h('span', { class: 'key' }, t.code),
        t.urgency > 0 && h('span', { class: `urgency u${t.urgency}`, title: t.priority }, URGENCY[t.urgency]),
        tagChips(t),
      ),
      h('span', { class: 'name' }, kindMark(t), t.title),
    ),
    h(
      'span',
      { class: 'cfoot' },
      agentButton(t, 'card'),
      h('span', { class: 'assignee' }, dueChip(t), avatar(t.assignee, t.mine)),
    ),
  )
}

function rail() {
  const all = state.sprint?.tickets ?? []
  const list = scope()
  const tally = (match) => list.filter(match).length
  const f = state.f
  const people = everyone(list)
  const listed = (n) => !f.people.length || f.people.includes(n)
  const tick = (checked, onchange, ...label) => h('label', { class: 'opt' }, h('input', { type: 'checkbox', checked, onchange }), ...label)
  const section = (title, ...items) => h('section', {}, h('h3', {}, title), ...items)
  if (state.loading && !state.sprint)
    return h(
      'aside',
      { class: 'rail', 'aria-label': T.filters, 'aria-busy': 'true' },
      [2, 5, 4].map((n) => h('section', {}, h('h3', {}, bone(40)), Array.from({ length: n }, (_, i) => h('div', { class: 'opt' }, bone(0), bone(45 + ((i * 19) % 35)))))),
    )
  return h(
    'aside',
    { class: 'rail', 'aria-label': T.filters },
    state.sources.length > 1 &&
      section(
        T.project,
        h('button', { class: 'opt', 'aria-pressed': String(!state.source), onclick: () => ((state.source = ''), (state.f = emptyFilters()), render()) }, T.allProjects, h('small', {}, all.length)),
        state.sources.map((s) =>
          h(
            'button',
            { class: 'opt', 'aria-pressed': String(state.source === `${s.account}:${s.key}`), onclick: () => ((state.source = `${s.account}:${s.key}`), (state.f = emptyFilters()), render()) },
            h('span', { class: isDenied(s) ? 'label muted' : 'label' }, s.name),
            isDenied(s) ? h('span', { class: 'badge bad-tone' }, T.noAccess) : h('small', {}, all.filter((t) => inSource(t, s)).length),
          ),
        ),
      ),
    section(T.show, tick(f.mine, (e) => ((f.mine = e.target.checked), render()), T.mineOnly, h('small', {}, tally((t) => t.mine))), tick(f.done, (e) => ((f.done = e.target.checked), render()), T.doneToo, h('small', {}, tally((t) => t.completed)))),
    section(
      T.columns,
      columnsOf(list.filter((t) => f.done || !t.completed), true).map((c) => tick(!f.hidden.status.includes(c.status), () => ((f.hidden.status = toggle(f.hidden.status, c.status)), render()), h('span', { class: `status ${c.category}` }, c.status), h('small', {}, c.tickets.length))),
    ),
    people.length > 0 &&
      section(
        T.assignee,
        people.map((n) =>
          tick(
            listed(n),
            () => {
              const next = toggle(f.people.length ? f.people : people, n)
              f.people = next.length === people.length ? [] : next
              render()
            },
            avatar(n),
            h('span', { class: 'label' }, n || T.unassigned),
            h('small', {}, tally((t) => (t.assignee || '') === n)),
          ),
        ),
      ),
    FACETS.map(([k, title]) => {
      const values = [...new Set(list.map((t) => t[k]))].sort((a, b) => (k === 'bucket' ? BUCKETS.indexOf(a) - BUCKETS.indexOf(b) : k === 'priority' ? (list.find((t) => t.priority === b)?.urgency ?? 0) - (list.find((t) => t.priority === a)?.urgency ?? 0) : 0))
      if (values.length < 2) return null
      return section(
        title,
        values.map((v) => {
          const u = list.find((t) => t.priority === v)?.urgency ?? 0
          return tick(
            !f.hidden[k].includes(v),
            () => ((f.hidden[k] = toggle(f.hidden[k], v)), render()),
            k === 'priority' && u > 0 && h('span', { class: `urgency u${u}` }, URGENCY[u]),
            k === 'bucket' ? h('span', { class: `due ${v}` }, T.dueBuckets[v]) : h('span', { class: 'label' }, k === 'kind' ? T.kinds[v] || v : v || T.noPriority),
            h('small', {}, tally((t) => t[k] === v)),
          )
        }),
      )
    }),
  )
}

function columns() {
  const box = h('div', { class: 'columns', id: 'list' })
  if (state.loading && !state.sprint) return skeleton(box, true), box
  const cards = deniedCards()
  if (cards.length) return (box.className = 'nothing'), box.append(...cards), box
  const shown = visible()
  if (!shown.length) {
    box.className = 'nothing'
    box.append(h('p', { class: 'empty' }, state.sprint?.tickets.length ? T.noMatch : T.noSprint), filtered() ? h('button', { onclick: reset }, T.reset) : '')
    return box
  }
  for (const c of columnsOf(shown, true).filter((c) => !state.f.hidden.status.includes(c.status)))
    box.append(
      h(
        'section',
        { 'aria-label': c.status },
        h('h4', { title: T.dragColumn, onpointerdown: (e) => drag(e, c.status) }, h('span', { class: `status ${c.category}` }, c.status), h('span', { class: 'count' }, c.tickets.length)),
        h('ul', {}, c.tickets.map(card)),
      ),
    )
  return box
}

function sprintView() {
  if (state.tab === 'foryou') return forYouView()
  const board = state.layout === 'board'
  const redraw = () => {
    document.getElementById('list').replaceWith(board ? columns() : list())
    const tally = document.getElementById('tally')
    if (tally) tally.replaceWith(count())
  }
  const search = h('input', {
    placeholder: T.search,
    value: state.query,
    spellcheck: 'false',
    oninput: (e) => {
      state.query = e.target.value
      redraw()
    },
  })
  const chip = (label, pressed, onclick) => h('button', { class: 'chip', 'aria-pressed': String(pressed), onclick }, label)
  const sources = state.sources.length > 1 ? state.sources.map((s) => chip(s.name, state.source === `${s.account}:${s.key}`, () => ((state.source = state.source === `${s.account}:${s.key}` ? '' : `${s.account}:${s.key}`), render()))) : []
  const count = () => {
    const total = scope().length
    if (state.loading && !state.sprint) return h('span', { class: 'tally', id: 'tally' })
    return h('span', { class: 'tally', id: 'tally' }, filtered() ? [`${T.shown(visible().length, total)} `, h('button', { class: 'reset', onclick: reset }, T.reset)] : T.count(total))
  }
  const layout = (value, label) => h('button', { 'aria-pressed': String(state.layout === value), onclick: () => ((state.layout = value), send('view', { view: value }), render()) }, label)
  return [
    h(
      'div',
      { class: 'bar' },
      tabs(),
      h('span', { class: 'segments', role: 'group', 'aria-label': T.view }, layout('list', T.list), layout('board', T.board)),
      h('button', { class: 'icon', title: T.refresh, 'aria-label': T.refresh, onclick: loadSprint }, h('span', { class: state.loading ? 'spin' : '' }, '↻')),
      h('button', { class: 'icon', title: T.settings, 'aria-label': T.settings, onclick: openSetup }, '⚙'),
    ),
    board
      ? h(
          'div',
          { class: 'split' },
          state.rail && rail(),
          h(
            'div',
            { class: 'main' },
            h(
              'div',
              { class: 'tools' },
              h(
                'button',
                { class: 'icon rail-toggle', title: state.rail ? T.hideFilters : T.showFilters, 'aria-label': state.rail ? T.hideFilters : T.showFilters, 'aria-pressed': String(state.rail), onclick: () => ((state.rail = !state.rail), send('rail', { on: state.rail }), render()) },
                h('span', { class: 'panes', 'aria-hidden': 'true' }),
                !state.rail && filtered() && h('span', { class: 'dot', 'aria-hidden': 'true' }),
              ),
              search,
              chip(T.mine, state.f.mine, () => ((state.f.mine = !state.f.mine), render())),
              h('span', { class: 'spacer' }),
              state.order.length > 0 && h('button', { class: 'reset', onclick: () => ((state.order = []), send('order', { order: [] }), render()) }, T.asanaOrder),
              count(),
            ),
            (state.sprint?.errors ?? []).map((e) => h('p', { class: 'bad pad' }, e)),
            state.error && h('p', { class: 'bad pad' }, state.error),
            notices(true),
            columns(),
          ),
        )
      : [h('div', { class: 'tools' }, search, chip(T.mine, state.f.mine, () => ((state.f.mine = !state.f.mine), render())), ...sources), list()],
  ]
}

function linkCard(account, l, relation = '') {
  return h(
    'button',
    { class: 'lcard', title: l.title, onclick: () => openTicket(account, l.key) },
    h('span', { class: 'lcard-top' }, check(l), l.code && h('span', { class: 'key' }, l.code), dueChip(l)),
    h('span', { class: 'lcard-title' }, l.title),
  )
}

const foldEach = (s) =>
  s
    .split('')
    .map((ch) => ch.normalize('NFD')[0].toLowerCase()[0])
    .join('')
const parseAt = (s) => Date.parse((s || '').replace(/([+-]\d\d)(\d\d)$/, '$1:$2'))
const stamp = (s) => new Date(parseAt(s)).toLocaleString(lang, { dateStyle: 'medium', timeStyle: 'short' })
const when = (s) => (Date.now() - parseAt(s) < 30 * 86400000 ? ago(parseAt(s)) : new Date(parseAt(s)).toLocaleDateString(lang, { day: 'numeric', month: 'short', year: 'numeric' }))
const dateish = (v) => (/^\d{4}-\d\d-\d\dT\d\d:\d\d/.test(v) && !isNaN(parseAt(v)) ? stamp(v) : v)

function face(t, name, small) {
  const src = state.avatars[t.avatars?.[name]]
  return h('span', { class: `who${small ? ' sm' : ''}`, title: name }, src ? h('img', { src, alt: '' }) : initials(name))
}

const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
let inlineFor = null
let inlineRe = null

function inlineSyntax() {
  const names = state.ticket?.mentions || []
  if (inlineFor === names) return inlineRe
  const at = [...names].sort((a, b) => b.length - a.length).map(escapeRe)
  inlineFor = names
  inlineRe = new RegExp(`(\\*\\*[^*]+\\*\\*|\`[^\`]+\`|~~[^~]+~~|(?<![\\w*])\\*(?=\\S)[^*\\n]+?\\*(?![\\w*])|(?<!\\w)_(?=\\S)[^_\\n]+?_(?!\\w)${at.length ? `|@(?:${at.join('|')})` : ''})`)
  return inlineRe
}

function inline(line) {
  return line.split(inlineSyntax()).map((part, i) => {
    if (i % 2 === 0) return part
    if (part.startsWith('**')) return h('strong', {}, part.slice(2, -2))
    if (part.startsWith('`')) return h('code', {}, part.slice(1, -1))
    if (part.startsWith('~~')) return h('s', {}, part.slice(2, -2))
    if (part.startsWith('*')) return h('strong', {}, part.slice(1, -1).trim())
    if (part.startsWith('_')) return h('em', {}, part.slice(1, -1))
    return h('span', { class: 'at' }, part)
  })
}

const pictureOf = (line) => {
  const name = line.trim().match(/^\[(.+)\]$/)?.[1]
  return name && state.ticket?.attachments?.find((f) => f.name === name && f.mime.startsWith('image/'))
}

function picture(f) {
  const src = state.images[f.id]
  const open = () => {
    state.busy = `open:${f.id}`
    send('open', { account: state.ticket.account, id: f.id, name: f.name })
  }
  return src ? h('img', { class: 'picture', src, alt: f.name, title: f.name, onclick: open }) : h('button', { class: 'picture-wait', onclick: open }, f.name)
}

function rich(text) {
  return h(
    'div',
    { class: 'rich' },
    text.split(/\n{2,}/).map((block) => {
      const heading = block.match(/^#{1,6} (.*)$/)
      if (heading && !block.includes('\n')) return h('p', { class: 'heading' }, inline(heading[1]))
      return h(
        'p',
        {},
        block.split('\n').map((line, i) => {
          const f = pictureOf(line)
          return [i && !f ? h('br') : null, f ? picture(f) : inline(line)]
        }),
      )
    }),
  )
}

function mark(root, q) {
  const fq = foldEach(q)
  if (!fq) return
  for (const zone of root.querySelectorAll('.rich, .by')) {
    const walker = document.createTreeWalker(zone, NodeFilter.SHOW_TEXT)
    const nodes = []
    while (walker.nextNode()) nodes.push(walker.currentNode)
    for (const node of nodes) {
      const text = node.data
      const f = foldEach(text)
      let i = f.indexOf(fq)
      if (i < 0) continue
      const parts = []
      let last = 0
      for (; i >= 0; i = f.indexOf(fq, last)) {
        parts.push(text.slice(last, i), h('mark', {}, text.slice(i, i + fq.length)))
        last = i + fq.length
      }
      node.replaceWith(...parts, text.slice(last))
    }
  }
}

function thread(t) {
  const q = foldEach(state.commentQuery.trim())
  const has = (c) => !!q && foldEach(`${c.author}\n${c.body}`).includes(q)
  const shown = (q ? t.comments.filter(has) : [...t.comments]).sort((a, b) => a.created.localeCompare(b.created))
  if (state.newest) shown.reverse()
  const flip = (id) => () => {
    state.openComments.has(id) ? state.openComments.delete(id) : state.openComments.add(id)
    refreshThread(t)
  }
  const card = (c) => {
    const long = c.body.length > 520 || c.body.split('\n').length > 8
    const open = state.openComments.has(c.id) || has(c)
    return h(
      'article',
      { class: 'cmt' },
      h('header', { class: 'cmt-head' }, face(t, c.author || '?'), h('strong', { class: 'by' }, c.author || '?'), h('span', { class: 'when', title: stamp(c.created) }, when(c.created)), c.likes > 0 && h('span', { class: 'likes', title: T.likes(c.likes) }, `♥ ${c.likes}`)),
      h('div', { class: `cmt-text${long && !open ? ' clamp' : ''}` }, rich(c.body)),
      long && !has(c) && h('button', { class: 'cmt-more', onclick: flip(c.id) }, open ? T.showLess : T.showMore),
    )
  }
  const el = h('div', { class: 'thread', id: 'thread' }, q && !shown.length && h('p', { class: 'faint' }, T.noCommentMatch), shown.map(card), q && shown.length > 0 && shown.length < t.comments.length && h('p', { class: 'faint' }, T.hiddenThreads(t.comments.length - shown.length)))
  mark(el, state.commentQuery.trim())
  return el
}

function focusMatch(scroll) {
  const marks = [...document.querySelectorAll('#thread mark')]
  state.commentCur = Math.min(state.commentCur, Math.max(0, marks.length - 1))
  marks.forEach((m, i) => m.classList.toggle('cur', i === state.commentCur))
  const hits = document.getElementById('hits')
  if (hits) hits.textContent = state.commentQuery.trim() ? `${marks.length ? state.commentCur + 1 : 0} / ${marks.length}` : ''
  for (const b of document.querySelectorAll('.find .icon')) b.disabled = !marks.length
  if (scroll) marks[state.commentCur]?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

function refreshThread(t) {
  document.getElementById('thread')?.replaceWith(thread(t))
  focusMatch(false)
}

function stepMatch(d) {
  const n = document.querySelectorAll('#thread mark').length
  if (!n) return
  state.commentCur = (state.commentCur + d + n) % n
  focusMatch(true)
}

function ticketView() {
  const t = state.ticket
  const back = h('button', { class: 'icon', title: T.back, 'aria-label': T.back, onclick: () => ((state.view = PAGE ? 'inbox' : 'sprint'), (state.error = ''), (state.note = ''), render()) }, '←')
  if (t.loading || t.failed) return [h('div', { class: 'bar' }, back, h('h2', {}, t.code || '')), h('div', { class: 'body' }, state.error ? h('p', { class: 'bad' }, state.error) : spinner(T.loading))]
  const fact = (k, v, wide) => v && (!Array.isArray(v) || v.length) && h('div', { class: `fact${wide ? ' wide' : ''}` }, h('span', {}, k), h('div', {}, v))
  const who = (name) => [face(t, name, true), h('span', { class: 'ell', title: name }, name)]
  const extra = t.custom.map((f) => fact(f.name, dateish(f.value), true))
  const facts = [
    fact(T.status, t.completed ? h('span', { class: 'status done' }, T.completedAt(when(t.completedAt))) : h('span', { class: 'status' }, t.section), true),
    fact(T.assignee, t.assignee ? who(t.assignee) : T.unassigned),
    fact(T.due, dueChip(t)),
    fact(T.priority, t.priority && [t.urgency > 0 && h('span', { class: `urgency u${t.urgency}` }, URGENCY[t.urgency]), h('span', { class: 'ell' }, t.priority)]),
    fact(T.reporter, t.reporter && who(t.reporter)),
    fact(T.updated, t.updated && h('span', { title: stamp(t.updated) }, when(t.updated))),
    fact(T.projectsField, t.projectNames.join(', '), true),
    fact(T.parent, t.parent && h('button', { class: 'plink', title: t.parent.title, onclick: () => openTicket(t.account, t.parent.key) }, t.parent.title), true),
    fact(T.tags, t.tags.length > 0 && tagChips(t), true),
    fact(T.followers, t.followers.length > 0 && h('span', { class: 'stack' }, t.followers.map((n) => face(t, n, true))), true),
    state.allFields && extra,
  ]
  const act = (kind) => {
    state.busy = kind
    state.note = kind === 'brief' ? T.briefing : ''
    state.error = ''
    send(kind, { account: t.account, key: t.key })
    render()
  }
  const search = h(
    'span',
    { class: 'find' },
    h('input', {
      type: 'search',
      placeholder: T.searchComments,
      value: state.commentQuery,
      oninput: (e) => {
        state.commentQuery = e.target.value
        state.commentCur = 0
        refreshThread(t)
      },
      onkeydown: (e) => {
        if (e.key !== 'Enter') return
        e.preventDefault()
        stepMatch(e.shiftKey ? -1 : 1)
      },
    }),
    h('span', { class: 'find-nav' }, h('span', { id: 'hits' }), h('button', { class: 'icon', title: T.prevMatch, 'aria-label': T.prevMatch, onclick: () => stepMatch(-1) }, '↑'), h('button', { class: 'icon', title: T.nextMatch, 'aria-label': T.nextMatch, onclick: () => stepMatch(1) }, '↓')),
  )
  const sort = (newest, label) => h('button', { 'aria-pressed': String(state.newest === newest), onclick: () => ((state.newest = newest), render()) }, label)
  const main = h(
    'div',
    { class: 'main' },
    t.description && h('section', {}, h('h3', {}, T.description), rich(t.description)),
    t.attachments.length > 0 &&
      h(
        'section',
        {},
        h('h3', {}, T.files, h('small', {}, t.attachments.length)),
        h(
          'div',
          { class: 'files' },
          t.attachments.map((f) =>
            f.local ? h(
              'button',
              {
                class: 'file',
                title: `${f.name} · ${Math.max(1, Math.round(f.size / 1024))} KB`,
                disabled: !!state.busy,
                onclick: () => {
                  state.busy = `open:${f.id}`
                  state.error = ''
                  send('open', { account: t.account, id: f.id, name: f.name })
                  render()
                },
              },
              h('div', { class: 'thumb', style: state.thumbs[f.id] ? `background-image:url("${state.thumbs[f.id]}")` : '' }, state.thumbs[f.id] ? '' : (f.name.split('.').pop() || '').slice(0, 4)),
              h('span', {}, state.busy === `open:${f.id}` ? T.opening : f.name),
            ) : h('a', { class: 'file', href: f.url, title: `${f.name} · ${T.external}` }, h('div', { class: 'thumb' }, '↗'), h('span', {}, f.name)),
          ),
        ),
      ),
    h(
      'section',
      {},
      h('h3', {}, T.comments, h('small', {}, t.comments.length)),
      t.comments.length ? [h('div', { class: 'tools flat' }, search, h('span', { class: 'segments' }, sort(true, T.newest), sort(false, T.oldest))), thread(t)] : h('p', { class: 'faint' }, T.noComment),
    ),
  )
  const side = h(
    'aside',
    { class: 'side' },
    h('div', { class: 'fact-grid' }, facts),
    extra.length > 0 && h('button', { class: 'more-fields', onclick: () => ((state.allFields = !state.allFields), render()) }, state.allFields ? T.fewerFields : T.moreFields(extra.length)),
    t.subtasks.length > 0 && h('section', {}, h('h3', {}, T.subtasks, h('small', {}, t.subtasks.length)), h('div', { class: 'lcards' }, t.subtasks.map((s) => linkCard(t.account, s)))),
    t.blockedBy.length > 0 && h('section', {}, h('h3', {}, T.blockedBy, h('small', {}, t.blockedBy.length)), h('div', { class: 'lcards' }, t.blockedBy.map((l) => linkCard(t.account, l)))),
    t.blocking.length > 0 && h('section', {}, h('h3', {}, T.blocking, h('small', {}, t.blocking.length)), h('div', { class: 'lcards' }, t.blocking.map((l) => linkCard(t.account, l)))),
  )
  return [
    h('div', { class: 'bar' }, back, h('h2', { class: 'mono' }, t.code || ''), h('a', { class: 'out', href: t.url }, T.openInAsana, ' ↗')),
    h(
      'div',
      { class: 'body ticket' },
      h('div', { class: 'meta' }, check(t), kindMark(t), t.projectNames.map((n) => h('span', { class: 'epic' }, n))),
      h('h2', {}, t.title),
      PAGE && !t.folder
        ? h('p', { class: 'faint' }, T.pageNoSend)
        : h(
            'div',
            { class: 'actions' },
            h(
              'span',
              { class: 'sbtn' },
              state.agent
                ? h('button', { class: 'primary', disabled: !!state.busy, title: T.sendHereHint, onclick: () => act('insert') }, T.sendHere)
                : h('button', { class: 'primary', disabled: !!state.busy, title: T.newAgentHint, onclick: () => launch(t) }, state.busy === `launch:${t.key}` ? h('span', { class: 'spin' }, '↻') : null, T.newAgent),
              h(
                'button',
                { class: 'primary caret', 'data-menu': `send:${t.account}:${t.key}`, 'aria-haspopup': 'menu', 'aria-expanded': 'false', 'aria-label': T.chooseAgent, title: T.chooseAgent, disabled: !!state.busy, onclick: (e) => openSend(e, t) },
                chevron(),
              ),
            ),
            !PAGE && h('button', { disabled: !!state.busy, title: T.briefHint, onclick: () => act('brief') }, state.busy === 'brief' ? h('span', { class: 'spin' }, '↻') : null, state.busy === 'brief' ? ' ' : null, T.brief),
          ),
      state.note && h('p', { class: 'note' }, state.note),
      state.error && h('p', { class: 'bad' }, state.error),
      h('div', { class: 'whole' }, main, side),
    ),
  ]
}

function pickers() {
  const chosen = (account, key) => state.chosen.some((s) => s.account === account && s.key === key)
  const pick = (account, p) => {
    state.chosen = chosen(account, p.key) ? state.chosen.filter((s) => !(s.account === account && s.key === p.key)) : [...state.chosen, { account, key: p.key, name: p.name, workspace: p.workspace }]
    render()
  }
  const q = state.filter.trim().toLowerCase()
  const out = []
  for (const a of state.accounts) {
    const found = state.projects[a.id]
    if (!found) {
      out.push(h('h3', { class: 'site' }, a.user || a.email, a.user && h('span', { class: 'mail' }, a.email)), spinner(null, true))
      continue
    }
    if (!found.length) out.push(h('h3', { class: 'site' }, a.user || a.email, a.user && h('span', { class: 'mail' }, a.email)), h('p', { class: 'empty' }, T.noProjects))
    for (const ws of [...new Set(found.map((p) => p.workspace))]) {
      out.push(h('h3', { class: 'site' }, ws, h('span', { class: 'mail' }, [a.user, a.email].filter(Boolean).join(' · '))))
      const sorted = found.filter((p) => p.workspace === ws && (!q || `${p.name} ${p.team}`.toLowerCase().includes(q))).sort((x, y) => chosen(a.id, y.key) - chosen(a.id, x.key) || (state.mentions[y.key] ?? 0) - (state.mentions[x.key] ?? 0) || x.name.localeCompare(y.name))
      if (sorted.length)
        out.push(
          h(
            'div',
            { class: 'pickbox' },
            sorted.slice(0, 200).map((p) =>
              h(
                'label',
                { class: 'pickrow' },
                h('span', { class: 'txt' }, h('span', { class: 'lbl' }, h('span', { class: `pcolor c${p.color}` }), p.name), h('span', { class: 'help' }, [p.team, state.mentions[p.key] && T.mentions(state.mentions[p.key])].filter(Boolean).join(' · '))),
                h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: chosen(a.id, p.key), onchange: () => pick(a.id, p) }),
              ),
            ),
          ),
        )
    }
  }
  return out
}

function filterInput(selector) {
  return h('input', {
    placeholder: T.filter,
    value: state.filter,
    spellcheck: 'false',
    oninput: (e) => {
      state.filter = e.target.value
      const focus = document.activeElement === e.target
      render()
      if (focus) {
        const input = document.querySelector(selector)
        input.focus()
        input.setSelectionRange(input.value.length, input.value.length)
      }
    },
  })
}

function setupView() {
  const box = h('div', { class: 'body', id: 'picks' }, h('p', { class: 'note' }, T.setupHint), state.error && h('p', { class: 'bad' }, state.error), pickers())
  const filter = filterInput('.tools input')
  return [
    bar(T.setup),
    h('div', { class: 'tools' }, filter),
    box,
    h(
      'div',
      { class: 'foot' },
      h('button', { class: 'hide', onclick: hide }, T.hideAsana),
      h('button', { onclick: () => ((state.view = state.sources.length ? 'sprint' : 'welcome'), render()) }, T.cancel),
      h('button', { class: 'primary', disabled: !state.chosen.length, onclick: () => send('sources', { sources: state.chosen }) }, T.save),
    ),
  ]
}

function render() {
  keep()
  remember()
  const app = document.getElementById('app')
  const focused = document.activeElement
  const fields = () => app.querySelectorAll('input:not([type=checkbox]), textarea')
  const at = [...fields()].indexOf(focused)
  const views = { loading: () => [h('div', { class: 'body' }, spinner())], welcome, noAccount, sprint: sprintView, ticket: ticketView, setup: setupView, inbox: inboxView }
  app.className = state.view === 'sprint' && state.tab === 'sprint' && state.layout === 'board' ? 'is-board' : ''
  app.replaceChildren(...views[state.view]().flat(Infinity).filter(Boolean))
  if (state.view === 'ticket') focusMatch(false)
  floating()
  if (at >= 0) {
    const input = fields()[at]
    if (input && state.view !== 'setup') {
      input.focus()
      input.setSelectionRange(input.value.length, input.value.length)
    }
  }
}

addEventListener('keydown', (e) => {
  if (e.key === 'Escape') closeMenu()
  if (e.key !== '/' || e.target.closest('input, textarea') || state.view !== 'sprint') return
  e.preventDefault()
  document.querySelector('.tools input')?.focus()
})

render()
send('ready')
