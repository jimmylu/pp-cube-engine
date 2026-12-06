'use strict';
// The frame around every page: the sidebar, the top bar, and the small pieces pages are made of.

const ICONS = {
  home: '<path d="M2.5 7.5 8 3l5.5 4.5V13a.5.5 0 0 1-.5.5H9.5V10h-3v3.5H3a.5.5 0 0 1-.5-.5z"/>',
  clock: '<circle cx="8" cy="8" r="5.5"/><path d="M8 5v3l2 1.5"/>',
  catalog: '<ellipse cx="8" cy="4" rx="5" ry="1.8"/><path d="M3 4v8c0 1 2.2 1.8 5 1.8s5-.8 5-1.8V4M3 8c0 1 2.2 1.8 5 1.8S13 9 13 8"/>',
  chart: '<path d="M2.5 13.5h11M4.5 11V7.5M8 11V4M11.5 11V6"/>',
  history: '<path d="M3 8a5 5 0 1 0 1.6-3.7L3 6M3 3v3h3M8 5.5V8l1.8 1.2"/>',
  branch: '<circle cx="4.5" cy="3.5" r="1.5"/><circle cx="4.5" cy="12.5" r="1.5"/><circle cx="11.5" cy="5.5" r="1.5"/><path d="M4.5 5v6M11.5 7c0 2.5-7 1.5-7 4"/>',
  tag: '<path d="M2.5 8.2V3a.5.5 0 0 1 .5-.5h5.2l5.3 5.3-5.7 5.7z"/><circle cx="5.5" cy="5.5" r=".8"/>',
  check: '<circle cx="8" cy="8" r="5.5"/><path d="m5.5 8 1.8 1.8L10.5 6.4"/>',
  shield: '<path d="M8 2.5 3 4.3v3.4c0 3 2.1 5 5 5.8 2.9-.8 5-2.8 5-5.8V4.3z"/>',
  server: '<rect x="2.5" y="3" width="11" height="4" rx=".8"/><rect x="2.5" y="9" width="11" height="4" rx=".8"/><path d="M5 5h.01M5 11h.01"/>',
  play: '<path d="M5 3.5v9l7-4.5z"/>',
  list: '<path d="M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01"/>',
  alert: '<path d="M8 2.5 14 13H2zM8 6.5v3M8 11.2h.01"/>',
  plus: '<path d="M8 3v10M3 8h10"/>',
  search: '<circle cx="7" cy="7" r="4.2"/><path d="m10.2 10.2 3.3 3.3"/>',
  assist: '<path d="M3 3.5h10v7H8.5L5.5 13v-2.5H3z"/><path d="M6 6.2h4M6 8h2.5"/>',
  table: '<rect x="2.5" y="3" width="11" height="10" rx=".8"/><path d="M2.5 6.5h11M6.5 6.5V13"/>',
  cube: '<path d="M8 2.5 13 5v6l-5 2.5L3 11V5zM3 5l5 2.5L13 5M8 7.5v6"/>',
  view: '<rect x="2.5" y="3.5" width="5" height="4" rx=".6"/><rect x="8.5" y="8.5" width="5" height="4" rx=".6"/><path d="M7.5 5.5h3.5v3"/>',
  ruler: '<path d="M2.5 10.5 10.5 2.5l3 3-8 8zM5 8l1.2 1.2M7 6l1.2 1.2M9 4l1.2 1.2"/>',
  book: '<path d="M3 3.5h4a1.5 1.5 0 0 1 1 .5 1.5 1.5 0 0 1 1-.5h4v9H9a1.5 1.5 0 0 0-1 .5 1.5 1.5 0 0 0-1-.5H3zM8 4v9"/>',
  code: '<path d="m5.5 5-3 3 3 3M10.5 5l3 3-3 3"/>',
  x: '<path d="m4 4 8 8M12 4l-8 8"/>',
  graph: '<circle cx="3.5" cy="8" r="1.5"/><circle cx="12.5" cy="4" r="1.5"/><circle cx="12.5" cy="12" r="1.5"/><path d="M5 7.4 11 4.6M5 8.6l6 2.8"/>',
};
const icon = (name) => `<svg class="ic" viewBox="0 0 16 16" aria-hidden="true">${ICONS[name] || ''}</svg>`;
const KIND_ICON = { source: 'server', table: 'table', dimension: 'ruler', dataset: 'cube', view: 'view', metric: 'book', tech: 'chart', baseline: 'check' };

const AUTHORS = ['owner', 'engineer', 'approver', 'agent'];
const ASKERS = ['analyst', 'owner', 'engineer', 'approver', 'domain'];
const EVERYONE = [...new Set([...AUTHORS, ...ASKERS, 'operator'])];
const NAV = [
  { id: 'home', name: '首页', icon: 'home', href: '#/home', roles: EVERYONE },
  { id: 'recents', name: '最近', icon: 'clock', href: '#/recents', roles: EVERYONE },
  { id: 'catalog', name: '目录', icon: 'catalog', href: '#/catalog', roles: AUTHORS },
  { group: '分析' },
  { id: 'metrics', name: '指标', icon: 'chart', href: '#/metrics', roles: ASKERS },
  { id: 'history', name: '查询历史', icon: 'history', href: '#/history', roles: ASKERS },
  { group: '治理' },
  { id: 'changes', name: '变更', icon: 'branch', href: '#/changes', roles: AUTHORS },
  { id: 'releases', name: '发布', icon: 'tag', href: '#/releases', roles: ['owner', 'engineer', 'approver'] },
  { id: 'quality', name: '数据检查', icon: 'check', href: '#/quality', roles: ['owner', 'engineer', 'approver'] },
  { id: 'access', name: '访问', icon: 'shield', href: '#/access/grants', roles: ['domain'] },
  { group: '运维' },
  { id: 'ops/services', name: '服务', icon: 'server', href: '#/ops/services', roles: ['operator'] },
  { id: 'ops/executions', name: '执行', icon: 'list', href: '#/ops/executions', roles: ['operator'] },
  { id: 'ops/runs', name: '助手运行', icon: 'play', href: '#/ops/runs', roles: ['operator'] },
  { id: 'ops/findings', name: '发现', icon: 'alert', href: '#/ops/findings', roles: ['operator', 'owner', 'engineer'] },
];
/** Which entry of the sidebar a route belongs to; a route nobody's role reaches is not routed. */
const ROUTE_NAV = { home: 'home', recents: 'recents', catalog: 'catalog', edit: 'catalog', metrics: 'metrics', metric: 'metrics', explore: 'metrics', history: 'history', changes: 'changes', change: 'changes', releases: 'releases', release: 'releases', quality: 'quality', access: 'access', settings: 'catalog' };
const navOf = (parts) => (parts[0] === 'ops' ? 'ops/' + (parts[1] || 'services') : ROUTE_NAV[parts[0]]);
const allowed = (navId) => { const item = NAV.find((n) => n.id === navId); return !!item && (S.viewAs ? ['metrics', 'history'].includes(navId) : item.roles.some((r) => has(r))); };
const canAssist = () => has('owner', 'engineer', 'approver') && !S.viewAs;

const ROUTES = {};
const A = {};

// ---------------------------------------------------------------- pieces

const tag = (text, color = '') => `<span class="tag ${color}">${text}</span>`;
const stateTag = (state) => tag(STATE[state][0], STATE[state][1]);
const liveTag = (asset) => (asset && asset.since ? tag('已发布 ' + asset.since, 'green') : tag('未发布', 'amber'));
const tabs = (base, current, items) => `<div class="tabs">${items.map(([id, name]) => `<a class="${id === current ? 'on' : ''}" href="${base}/${id}">${name}</a>`).join('')}</div>`;
const crumb = (...parts) => `<div class="crumb">${parts.map((p) => (Array.isArray(p) ? `<a href="${p[1]}">${p[0]}</a>` : `<span>${p}</span>`)).join('<i>›</i>')}</div>`;
const code = (lines) => `<pre class="code">${lines.map(esc).join('\n')}</pre>`;
const kv = (pairs) => `<dl class="kv">${pairs.filter(Boolean).map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl>`;
const panel = (title, body, extra = '') => `<section class="panel"><div class="panel-h"><b>${title}</b>${extra}</div><div class="panel-b">${body}</div></section>`;
const empty = (text) => `<div class="empty">${text}</div>`;
const note = (text, kind = '') => `<div class="note ${kind}">${text}</div>`;
/** The header of a page: where it is, what it is, and what can be done with it. */
const head = ({ path, title, mono, tags = '', sub = '', actions = '' }) => `${path || ''}<div class="hd"><div><h1 class="${mono ? 'mono' : ''}">${title} ${tags}</h1>${sub ? `<div class="sub">${sub}</div>` : ''}</div><div class="actions">${actions}</div></div>`;

function toast(text) {
  const el = document.getElementById('toast');
  el.innerHTML = `<div class="toast">${esc(text)}</div>`;
  clearTimeout(toast.t); toast.t = setTimeout(() => { el.innerHTML = ''; }, 2600);
}

// ---------------------------------------------------------------- the frame

function drawShell(active) {
  const person = me();
  let group = null; const items = [];
  NAV.forEach((n) => {
    if (n.group) { group = n.group; return; }
    if (!allowed(n.id)) return;
    if (group) { items.push(`<div class="nav-group">${group}</div>`); group = null; }
    items.push(`<a href="${n.href}" class="${n.id === active ? 'on' : ''}">${icon(n.icon)}<span>${n.name}</span></a>`);
  });
  const creates = !S.viewAs && has('owner', 'engineer', 'agent');
  document.getElementById('side').innerHTML = `${creates ? `<button class="new" onclick="A.menu(event,'new')">${icon('plus')}<span>新建</span></button>` : ''}${items.join('')}`;
  document.getElementById('top').innerHTML = `
    <a class="brand" href="#/home"><svg viewBox="0 0 16 16" class="logo"><rect x="1.5" y="1.5" width="5.5" height="5.5" rx="1"/><rect x="9" y="1.5" width="5.5" height="5.5" rx="1"/><rect x="1.5" y="9" width="5.5" height="5.5" rx="1"/><path d="M11.75 9v5.5M9 11.75h5.5"/></svg>指标语义层</a>
    <select class="line" title="业务线"><option>property / claims</option><option disabled>property / underwriting（无角色）</option></select>
    <label class="search">${icon('search')}<input type="text" placeholder="搜索指标、数据集、视图、维度" onkeydown="if(event.key==='Enter')A.search(this.value)"></label>
    <span class="eff" title="生效版本">生效 <b>${S.effective}</b></span>
    ${canAssist() ? `<button class="btn ghost ${S.asst.open ? 'on' : ''}" onclick="A.asstToggle()" title="助手">${icon('assist')}助手</button>` : ''}
    <div class="who"><select onchange="A.signIn(this.value)" title="切换登录的身份">${Object.entries(PEOPLE).map(([id, p]) => `<option value="${id}" ${id === S.user ? 'selected' : ''}>${p.name} · ${p.title}</option>`).join('')}</select>
      <small>${esc(person.group)} · ${esc(myScope())}</small></div>`;
  document.getElementById('banner').innerHTML = S.viewAs
    ? `<div class="banner warn"><span>正在以 <b>${viewer().name}</b>（${viewer().group}）的身份查看，按其授权计算，已记入审计。</span><button class="btn ghost small" onclick="A.stopViewAs()">结束</button></div>`
    : person.agent ? '<div class="banner"><span>当前身份是外部智能体：经编写接口接入，可以读资产和结构、起草、校验、提出变更。批准、发布、授权不在它的工具里。</span></div>' : '';
  document.body.classList.toggle('asst-open', S.asst.open && canAssist());
}
/** Draws a page. A page that only redraws itself stays where it is; a new one starts at its top. */
function page(nav, html, title) {
  drawShell(nav);
  document.getElementById('main').innerHTML = html;
  if (page.at !== location.hash) { document.querySelector('.content').scrollTop = 0; window.scrollTo(0, 0); }
  page.at = location.hash;
  if (title) { S.recents = [{ hash: location.hash, title, at: now() }, ...S.recents.filter((r) => r.title !== title)].slice(0, 12); }
  if (typeof drawAsst === 'function') drawAsst();
}

Object.assign(A, {
  signIn(id) { S.user = id; S.viewAs = null; S.ex = null; S.asst.open = false; S.asst.thread = []; S.recents = []; location.hash = '#/home'; route(); },
  viewAs(id) { S.viewAs = id; S.ex = null; log(`以「${PEOPLE[id].name}」的身份查看指标`, '核对授权'); location.hash = '#/metrics'; route(); },
  stopViewAs() { S.viewAs = null; S.ex = null; location.hash = '#/access/viewas'; route(); },
  closeDrawer() { document.getElementById('drawer').innerHTML = ''; },
  /** A small menu under the button that opened it. */
  menu(event, name, arg) {
    event.stopPropagation();
    const r = event.currentTarget.getBoundingClientRect();
    const items = name === 'new'
      ? [has('engineer', 'agent') && ['数据集', "A.newAsset('dataset')", 'cube'], has('engineer', 'agent') && ['分析视图', "A.newAsset('view')", 'view'], ['业务指标', "A.newAsset('metric')", 'book'], has('engineer', 'agent') && ['技术指标', "A.newAsset('tech')", 'chart'], ['维度', "A.newAsset('dimension')", 'ruler'], ['对账基准', "A.newAsset('baseline')", 'check']]
      : [['数据集', `A.newDataset('${arg}',false)`, 'cube'], canAssist() && ['数据集，由助手起草', `A.newDataset('${arg}',true)`, 'assist']];
    document.getElementById('menu').innerHTML = `<div class="menu" style="left:${r.left}px;top:${r.bottom + 4}px">${items.filter(Boolean).map(([text, act, ic]) => `<button onclick="A.closeMenu();${act}">${icon(ic)}${text}</button>`).join('')}</div>`;
  },
  closeMenu() { document.getElementById('menu').innerHTML = ''; },
  search(text) {
    const q = text.trim();
    if (!q) return;
    const hit = (o) => [o.id, o.name, ...(o.synonyms || [])].some((x) => x && x.includes(q));
    const metric = metricsIn().find((m) => hit(m) && scopesOf(viewer(), m.id) !== undefined);
    if (metric && allowed('metrics')) { location.hash = `#/metric/${metric.id}/overview`; return; }
    if (allowed('catalog')) for (const kind of ['dataset', 'view', 'dimension', 'tech', 'metric', 'baseline']) {
      const found = Object.values(KINDS[kind].all()).find(hit);
      if (found) { location.hash = `#/catalog/${kind}/${found.id}/overview`; return; }
    }
    toast(`在你可见的范围内没有找到「${q}」`);
  },
});

function route() {
  A.closeDrawer(); A.closeMenu();
  const parts = (location.hash || '').replace(/^#\//, '').split('/');
  const nav = navOf(parts);
  if (!nav || !allowed(nav) || !ROUTES[parts[0]]) { const to = S.viewAs ? '#/metrics' : '#/home'; if (location.hash !== to) location.hash = to; return; }
  ROUTES[parts[0]](...parts.slice(1));
}
document.addEventListener('click', () => A.closeMenu());
