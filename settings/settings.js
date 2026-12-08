const fr = (navigator.language || '').toLowerCase().startsWith('fr')
const T = fr
  ? {
      projects: 'Projets',
      sites: 'Comptes à surveiller',
      event: 'Option',
      override: 'Surcharger',
      value: 'Valeur',
      overrideHint: 'Remplacer l’option générale pour ce projet',
      same: 'Comme les options générales',
      changed: (n) => `${n} surcharge${n > 1 ? 's' : ''}`,
      general: (on) => `${on ? 'Activé' : 'Désactivé'} · général`,
      squadron: 'Selon Squadron',
      on: 'Activé',
      off: 'Désactivé',
      noProject: 'Aucun projet Squadron.',
      projectsHint: 'Liez chaque projet Squadron à ses projets Asana. Une tâche dont aucun projet Squadron ne lie le projet suit les options générales.',
      link: 'Lier',
      edit: 'Modifier',
      notLinked: 'Non lié',
      filter: 'Filtrer les projets Asana',
      save: 'Enregistrer',
      cancel: 'Annuler',
      noProjects: 'Aucun projet visible avec ce compte.',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      sitesHint: 'Squadron lit la boîte de réception Asana des comptes activés, dans tous leurs espaces de travail.',
      noSite: 'Ajoutez un compte Asana plus haut.',
      hiddenIn: 'Asana masqué dans',
      hiddenHint: 'Le bouton Asana n’apparaît plus dans la barre et le menu des agents ni dans la vue de ces projets.',
      show: 'Afficher',
      labels: { assigned: 'Assigné à moi', comments: 'Commentaires', mentions: 'Mentions', status: 'Terminées et déplacées', due: 'Échéances', other: 'Tout le reste', overview: 'Afficher dans la vue d’ensemble', notify: 'Notification système' },
    }
  : {
      projects: 'Projects',
      sites: 'Accounts to watch',
      event: 'Option',
      override: 'Override',
      value: 'Value',
      overrideHint: 'Replace the general option for this project',
      same: 'Same as general',
      changed: (n) => `${n} override${n > 1 ? 's' : ''}`,
      general: (on) => `${on ? 'On' : 'Off'} · general`,
      squadron: 'As set in Squadron',
      on: 'On',
      off: 'Off',
      noProject: 'No Squadron project.',
      projectsHint: 'Link each Squadron project to its Asana projects. A task whose project no Squadron project links follows the general options.',
      link: 'Link',
      edit: 'Edit',
      notLinked: 'Not linked',
      filter: 'Filter Asana projects',
      save: 'Save',
      cancel: 'Cancel',
      noProjects: 'No project visible with this account.',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      sitesHint: 'Squadron reads the Asana inbox of the accounts switched on, in all their workspaces.',
      noSite: 'Add an Asana account above.',
      hiddenIn: 'Asana hidden in',
      hiddenHint: 'The Asana button is gone from the agent bar, agent menu and project view of these projects.',
      show: 'Show',
      labels: { assigned: 'Assigned to me', comments: 'Comments', mentions: 'Mentions', status: 'Completed and moved', due: 'Due dates', other: 'Everything else', overview: 'Show in the Overview', notify: 'System notification' },
    }

const IDS = ['assigned', 'comments', 'mentions', 'status', 'due', 'other', 'overview', 'notify']
const DEFAULTS = { assigned: true, comments: true, mentions: true, status: true, due: false, other: false, overview: true, notify: true }
const state = { projects: [], sites: [], accounts: [], options: {}, open: new Set(), loaded: false, editing: null, chosen: [], filter: '', found: {}, mentions: {}, error: '', hidden: [], showError: '' }

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'checked' || k === 'value') el[k] = v
    else if (k === 'style') el.style.cssText = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const c of children.flat(Infinity)) if (c !== null && c !== undefined && c !== false) el.append(c instanceof Node ? c : String(c))
  return el
}

const SQUADRON = ['overview', 'notify']
const general = (id) => (!SQUADRON.includes(id) && typeof state.options[id] === 'boolean' ? state.options[id] : DEFAULTS[id])

function setOverride(p, id, value) {
  if (value === null) delete p.overrides[id]
  else p.overrides[id] = value
  squadron.send({ type: 'override', folder: p.folder, option: id, value })
  render()
}

function row(p, id) {
  const set = id in p.overrides
  const on = set ? p.overrides[id] : general(id)
  return h(
    'div',
    { class: `ovr${set ? ' set' : ''}` },
    h('span', { class: 'lbl' }, T.labels[id]),
    h('span', { class: 'cell' }, h('input', { type: 'checkbox', class: 'chk', checked: set, title: T.overrideHint, 'aria-label': `${T.override} · ${T.labels[id]}`, onchange: (e) => setOverride(p, id, e.target.checked ? general(id) : null) })),
    h('span', { class: 'val' }, h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: on, 'aria-label': T.labels[id], onchange: (e) => setOverride(p, id, e.target.checked) }), h('small', {}, set ? (on ? T.on : T.off) : SQUADRON.includes(id) ? T.squadron : T.general(on))),
  )
}

function edit(p) {
  state.editing = p.folder
  state.chosen = p.sources.map((s) => ({ ...s }))
  state.filter = ''
  state.mentions = {}
  state.error = ''
  for (const a of state.accounts) squadron.send({ type: 'projects', account: a.id, folder: p.folder })
  render()
}

function picker(p) {
  const chosen = (account, key) => state.chosen.some((s) => s.account === account && s.key === key)
  const pick = (account, j) => {
    state.chosen = chosen(account, j.key) ? state.chosen.filter((s) => !(s.account === account && s.key === j.key)) : [...state.chosen, { account, key: j.key, name: j.name, workspace: j.workspace }]
    render()
  }
  const q = state.filter.trim().toLowerCase()
  const filter = h('input', {
    class: 'filter',
    placeholder: T.filter,
    value: state.filter,
    spellcheck: 'false',
    oninput: (e) => {
      state.filter = e.target.value
      render()
      const input = document.querySelector('.inner .filter')
      input.focus()
      input.setSelectionRange(input.value.length, input.value.length)
    },
  })
  return h(
    'div',
    { class: 'inner' },
    filter,
    state.accounts.map((a) => {
      const found = state.found[a.id]
      const score = (j) => (chosen(a.id, j.key) ? 1e9 : 0) + (state.mentions[j.key] ?? 0)
      const who = [a.user, a.email].filter(Boolean).join(' · ')
      if (!found) return [h('h5', {}, who), h('div', { class: 'loading' }, h('span', { class: 'spinner' }))]
      if (!found.length) return [h('h5', {}, who), h('p', { class: 'empty' }, T.noProjects)]
      return [...new Set(found.map((j) => j.workspace))].map((ws) => {
        const sorted = found.filter((j) => j.workspace === ws && (!q || `${j.name} ${j.team}`.toLowerCase().includes(q))).sort((x, y) => score(y) - score(x) || x.name.localeCompare(y.name))
        return [
          h('h5', {}, `${ws} · ${who}`),
          sorted.length > 0 &&
            h(
              'div',
              { class: 'opts' },
              sorted.slice(0, 200).map((j) =>
                h(
                  'label',
                  { class: 'site' },
                  h('span', { class: 'what' }, h('strong', {}, j.name), h('small', {}, [j.team, state.mentions[j.key] && T.mentions(state.mentions[j.key])].filter(Boolean).join(' · '))),
                  h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: chosen(a.id, j.key), onchange: () => pick(a.id, j) }),
                ),
              ),
            ),
        ]
      })
    }),
    state.error && h('p', { class: 'bad' }, state.error),
    h('div', { class: 'end' }, h('button', { onclick: () => ((state.editing = null), render()) }, T.cancel), h('button', { class: 'primary', onclick: () => squadron.send({ type: 'sources', folder: p.folder, sources: state.chosen }) }, T.save)),
  )
}

function project(p) {
  const n = Object.keys(p.overrides).length
  const linked = p.sources.length > 0
  const open = linked && state.open.has(p.folder)
  const editing = state.editing === p.folder
  const toggle = () => (open ? state.open.delete(p.folder) : state.open.add(p.folder), render())
  const color = /^#[0-9a-f]{6}$/i.test(p.color || '') ? p.color : ''
  const what = h('span', { class: 'what' }, h('strong', {}, h('span', { class: 'dot', style: color ? `background:${color}` : null }), p.name), h('small', {}, linked ? p.sources.map((s) => s.name).join(' · ') : T.notLinked))
  return h(
    'div',
    { class: `proj${open ? ' open' : ''}${linked ? '' : ' loose'}` },
    h(
      'div',
      { class: 'row' },
      linked
        ? h('button', { class: 'ph', 'aria-expanded': String(open), onclick: toggle }, what, h('span', { class: `state${n ? ' changed' : ''}` }, n ? T.changed(n) : T.same), h('span', { class: 'chev' }, '›'))
        : h('div', { class: 'ph' }, what),
      !editing && h('button', { class: linked ? 'ghost' : '', onclick: () => edit(p) }, linked ? T.edit : T.link),
    ),
    editing && picker(p),
    linked && h('div', { class: 'ov' }, h('div', { class: 'ovh' }, h('span', {}, T.event), h('span', {}, T.override), h('span', {}, T.value)), IDS.map((id) => row(p, id))),
  )
}

function hiddenRow(folder) {
  const p = state.projects.find((x) => x.folder === folder)
  const color = /^#[0-9a-f]{6}$/i.test(p?.color || '') ? p.color : ''
  return h('div', { class: 'site hid' }, h('strong', {}, h('span', { class: 'dot', style: color ? `background:${color}` : null }), p?.name || folder.replace(/\/+$/, '').split('/').pop()), h('button', { onclick: () => squadron.send({ type: 'show', folder }) }, T.show))
}

function render() {
  if (!state.loaded) return
  const hidden = state.hidden.filter((f) => state.projects.some((p) => p.folder === f && p.sources.length))
  document.getElementById('app').replaceChildren(
    ...[
      h('div', { class: 'box' }, state.projects.length ? [...state.projects].sort((a, b) => (a.sources.length > 0) - (b.sources.length > 0)).map(project) : h('p', { class: 'empty' }, T.noProject)),
      h('p', { class: 'hint' }, T.projectsHint),
      hidden.length > 0 && [h('h4', {}, T.hiddenIn), h('div', { class: 'box' }, hidden.map(hiddenRow)), state.showError && h('p', { class: 'bad' }, state.showError), h('p', { class: 'hint' }, T.hiddenHint)],
      h('h4', {}, T.sites),
      h(
        'div',
        { class: 'box' },
        state.sites.length
          ? state.sites.map((s) => h('label', { class: 'site' }, h('strong', {}, s.site), h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: s.on, onchange: (e) => ((s.on = e.target.checked), squadron.send({ type: 'site', id: s.id, on: s.on })) })))
          : h('p', { class: 'empty' }, T.noSite),
      ),
      h('p', { class: 'hint' }, T.sitesHint),
    ]
      .flat()
      .filter(Boolean),
  )
}

squadron.on((msg) => {
  if (msg?.type === 'projects') {
    state.found[msg.account] = msg.projects
    state.mentions = { ...state.mentions, ...msg.mentions }
    return render()
  }
  if (msg?.type === 'error' && msg.for === 'show') {
    state.showError = msg.message
    return render()
  }
  if (msg?.type === 'error') {
    if (msg.for === 'projects') state.found[msg.account] = []
    state.error = msg.message
    return render()
  }
  if (msg?.type !== 'settings') return
  state.editing = null
  state.projects = msg.projects.map((p) => ({ ...p, overrides: { ...p.overrides } }))
  state.sites = msg.sites
  state.accounts = msg.accounts || []
  state.hidden = msg.hidden || []
  state.showError = ''
  state.loaded = true
  render()
})

squadron.options((values) => {
  state.options = values || {}
  render()
})

squadron.send({ type: 'ready' })
