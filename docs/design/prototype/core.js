'use strict';
// State, the rules the pages share, and the frame around every page.

// ---------------------------------------------------------------- state

const S = {
  user: new URLSearchParams(location.search).get('user') || 'lin',
  viewAs: null,
  effective: '2026-12',
  versions: [
    { v: '2026-11', at: '2026-11-03', by: '顾衡', note: '首次发布：赔付明细等四个数据集、视图 paid_claims、已付赔款、案均赔款', checks: '14 项通过', cu: 'CU-3 CU-5' },
    { v: '2026-12', at: '2026-12-01', by: '顾衡', note: '新增年累计已付赔款', checks: '17 项通过', cu: 'CU-9' },
  ],
  grants: [
    { id: 'G-1', to: '理赔分析-华东', metrics: ['paid_losses', 'indemnity_severity'], scope: { region: ['East'] }, until: '2027-03-31', by: '白露', why: '华东区理赔分析' },
    { id: 'G-2', to: '理赔业务', metrics: '*', scope: {}, until: '2027-12-31', by: '白露', why: '业务线负责团队' },
    { id: 'G-3', to: '数据平台', metrics: ['paid_losses'], scope: { loss_line: ['MOTOR'] }, until: '2027-06-30', by: '白露', why: '维护车险数据集，试算用' },
    { id: 'G-4', to: '数据治理', metrics: '*', scope: {}, until: '2027-12-31', by: '白露', why: '发布前核对' },
  ],
  requests: [{ id: 'R-1', who: 'lin', metric: 'paid_year_to_date', why: '季度经营分析需要年累计口径', state: 'open' }],
  accounts: [{ id: 'bi-dashboard', name: '理赔看板服务', actsFor: ['理赔分析-华东', '理赔业务'], by: '白露', last: '今天 09:15' }],
  audit: [
    { at: '2026-12-01 09:12', who: '白露', what: '授予「数据平台」已付赔款，范围：险种为车险', why: '维护车险数据集，试算用' },
    { at: '2026-12-01 10:40', who: '顾衡', what: '使版本 2026-12 生效', why: '例行发布' },
  ],
  changes: [
    {
      id: 'CU-12', title: '为「已付赔款」新增实时实现', by: 'shentuo', state: 'review', origin: 'together',
      why: '理赔看板需要当天的已付赔款，主实现是每日批量，晚一天。',
      assets: [{ kind: 'dataset', id: 'payment_stream', op: 'new' }, { kind: 'view', id: 'paid_stream', op: 'new' }, { kind: 'tech', id: 'm_paid_fast', op: 'new' }],
      checks: { at: '2026-12-05 16:20', passed: 19, failed: 0, notRun: 0 },
      questions: [
        { text: '流里的冲正事件要不要计入？', answer: '不计入。与数仓明细口径一致，周岚已确认。', by: '沈拓' },
        { text: '这个视图没有「区域」，按区域授权的人用不了它上面的指标。可以接受吗？', answer: '可以接受，写进了偏差说明。给流补保单号另开变更。', by: '沈拓' },
      ],
      talk: [{ by: '沈拓', text: '数据集和视图由智能体根据表结构起草，我逐项确认过；技术指标是我配置的。与主实现按月对账一致。' }],
    },
    {
      id: 'CU-13', title: '修订「案均赔款」的定义文字', by: 'zhoulan', state: 'draft', origin: 'person',
      why: '原定义没有说明“赔案”是指有赔款支付的赔案。',
      assets: [{ kind: 'metric', id: 'indemnity_severity', op: 'edit' }], checks: null, questions: [], talk: [],
    },
    {
      id: 'CU-14', title: '新增业务指标「结案周期」', by: 'zhoulan', state: 'draft', origin: 'agent',
      why: '周岚让智能体根据《理赔经营分析口径手册》起草。',
      assets: [{ kind: 'metric', id: 'claim_cycle_days', op: 'new' }], checks: null,
      questions: [{ text: '手册没有说重开的赔案怎么算：按第一次结案，还是最后一次？', answer: '', by: '' }], talk: [],
    },
  ],
  drafts: {},
  runs: [],
  execs: [
    { no: 'E-1041', at: '09:02:11', who: '林珂', metric: 'paid_losses', impl: 'm_paid', outcome: 'ok' },
    { no: 'E-1042', at: '09:02:40', who: '林珂', metric: 'paid_year_to_date', impl: '—', outcome: 'refused: 未被授予' },
    { no: 'E-1043', at: '09:15:03', who: '理赔看板服务（代 林珂）', metric: 'indemnity_severity', impl: 'm_indemnity_severity', outcome: 'ok' },
  ],
  ex: null, nextCu: 15, nextExec: 1044,
};

// ---------------------------------------------------------------- helpers

const esc = (text) => String(text == null ? '' : text).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const clone = (value) => JSON.parse(JSON.stringify(value));
const me = () => PEOPLE[S.user];
const viewer = () => PEOPLE[S.viewAs || S.user];
const has = (role) => me().roles.includes(role);
const fmt = (value, metric) => (value == null ? '—' : Number(value).toLocaleString('zh-CN', { maximumFractionDigits: metric ? metric.precision : 0 }));
const label = (dim, value) => (DIMS[dim] && DIMS[dim].values[value]) || value;
const dimName = (id) => (id === TIME.id ? TIME.name : DIMS[id] ? DIMS[id].name : id);
const now = () => new Date().toTimeString().slice(0, 8);
const today = () => '今天 ' + now().slice(0, 5);
const hash12 = (text) => { let h = 2166136261; for (const c of text) { h ^= c.charCodeAt(0); h = Math.imul(h, 16777619); } return (h >>> 0).toString(16).padStart(8, '0') + (Math.imul(h, 31) >>> 0).toString(16).padStart(8, '0').slice(0, 4); };
function toast(text) {
  const el = document.getElementById('toast');
  el.innerHTML = `<div class="toast">${esc(text)}</div>`;
  clearTimeout(toast.t); toast.t = setTimeout(() => { el.innerHTML = ''; }, 2600);
}
const log = (what, why) => S.audit.push({ at: today(), who: me().name, what, why });
const released = (asset, version) => asset.since && asset.since <= (version || S.effective);
/** The implementations of a metric in a release, in the order they are tried. */
function implsOf(metric, version) {
  return Object.values(IMPLS).filter((impl) => impl.metric === metric && released(impl, version))
    .sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));
}
const metricsIn = (version) => Object.values(METRICS).filter((metric) => implsOf(metric.id, version).length);

/** The members a view offers: its measures, and its fields with the dimension each stands for. */
function viewMembers(view) {
  const measures = []; const fields = [];
  for (const p of view.paths) {
    const dataset = DATASETS[p.path[p.path.length - 1]] || (S.drafts['dataset/' + p.path[p.path.length - 1]] || {}).data;
    if (!dataset) continue;
    p.measures.forEach((name) => measures.push({ name, dataset: dataset.id }));
    p.fields.forEach((name) => { const f = dataset.fields.find((x) => x.name === name); fields.push({ name, dataset: dataset.id, dim: f ? f.dim : '', path: p.path.join(' → ') }); });
  }
  return { measures, fields };
}

// ---------------------------------------------------------------- access

/** What a person may see of a metric: undefined, not granted; null, every row; else the scopes, any of which admits a row. */
function scopesOf(person, metric) {
  const grants = S.grants.filter((g) => (g.to === person.group || g.to === person.name) && (g.metrics === '*' || g.metrics.includes(metric)));
  if (!grants.length) return undefined;
  if (grants.some((g) => !Object.keys(g.scope).length)) return null;
  return grants.map((g) => g.scope);
}
const scopeWords = (scope) => Object.entries(scope).map(([dim, values]) => `${DIMS[dim].name}为${values.map((v) => label(dim, v)).join('或')}`).join('，且');
function scopeText(scopes) {
  if (scopes === undefined) return '未被授予';
  if (scopes === null) return '全部行';
  return scopes.map(scopeWords).join('；或 ');
}
function myScope() {
  const person = viewer();
  if (person.agent) return '只读已发布资产，不读数据';
  const granted = metricsIn().filter((m) => scopesOf(person, m.id) !== undefined);
  if (!granted.length) return '未被授予任何指标';
  const texts = [...new Set(granted.map((m) => scopeText(scopesOf(person, m.id))))];
  return `${granted.length} 个指标 · ` + (texts.length === 1 ? texts[0] : '范围因指标而异');
}

// ---------------------------------------------------------------- plan and compute

/** Which implementation answers a query for a person, and why each one does or does not. */
function plan(metricId, q, person) {
  const scopes = scopesOf(person, metricId);
  if (scopes === undefined) return { refusal: { code: 'NOT_GRANTED', text: '你没有被授予这个指标。可以向业务线的域负责人申请。' }, considered: [] };
  const used = [...new Set([...q.dims, ...Object.keys(q.filters).filter((d) => q.filters[d].length)])];
  const scopeDims = [...new Set((scopes || []).flatMap((s) => Object.keys(s)))];
  let chosen = null;
  const considered = implsOf(metricId).map((impl) => {
    const reasons = [];
    used.filter((d) => !impl.dims.includes(d)).forEach((d) => reasons.push(`不能按「${DIMS[d].name}」询问`));
    scopeDims.filter((d) => !impl.dims.includes(d)).forEach((d) => reasons.push(`无法限定在你的范围内：它的视图没有「${DIMS[d].name}」`));
    if (!q.from && impl.needsPeriod) reasons.push('按时间累计，需要先给出时期');
    else if (!q.from && impl.from) reasons.push(`只覆盖 ${impl.from} 起，需要先给出时期`);
    else if (q.from && impl.from && q.from < impl.from) reasons.push(`只覆盖 ${impl.from} 起，而所问时期从 ${q.from} 开始`);
    Object.entries(impl.scope).forEach(([dim, covered]) => {
      const asked = q.filters[dim] || [];
      if (!asked.length || !asked.every((v) => covered.includes(v))) reasons.push(`只覆盖${DIMS[dim].name}：${covered.map((v) => label(dim, v)).join('、')}；需要用过滤限定在其中`);
    });
    if (q.exact && impl.exactness !== 'exact') reasons.push('它是近似的，而查询要求精确');
    if (q.fresh && STALE[impl.freshness] > STALE[q.fresh]) reasons.push(`它的数据是${FRESH[impl.freshness]}的，不够新`);
    const fits = !reasons.length;
    const outcome = fits ? (chosen ? 'fits' : 'chosen') : 'no';
    if (fits && !chosen) chosen = impl;
    return { impl, outcome, reasons };
  });
  if (chosen) return { chosen, considered, scopes };
  return { refusal: { code: 'NO_IMPLEMENTATION', text: '没有实现能回答这个查询。下面是每个实现不合适的原因，改掉其中一项即可。' }, considered, scopes };
}

/** The rows of an answer, computed from the made-up rows. */
function compute(impl, q, scopes) {
  const admitted = ROWS.filter((row) => {
    if (q.from && (row.m < q.from || row.m > q.to)) return false;
    if (impl.kind === 'ytd' && q.to && row.m.slice(0, 4) !== q.to.slice(0, 4)) return false;
    for (const [dim, values] of Object.entries(q.filters)) if (values.length && !values.includes(row[dim])) return false;
    for (const [dim, values] of Object.entries(impl.scope)) if (!values.includes(row[dim])) return false;
    if (scopes && !scopes.some((scope) => Object.entries(scope).every(([dim, values]) => values.includes(row[dim])))) return false;
    return true;
  });
  const bucket = (row) => (q.gran === 'month' ? row.m : q.gran === 'year' ? row.m.slice(0, 4) : '');
  const groups = new Map();
  for (const row of admitted) {
    const key = JSON.stringify([bucket(row), ...q.dims.map((d) => row[d])]);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(row);
  }
  let rows = [...groups.entries()].map(([key, members]) => {
    const [time, ...dims] = JSON.parse(key);
    let value;
    if (impl.kind === 'ratio') {
      const indemnity = members.filter((r) => r.payment_kind === 'INDEMNITY');
      const claims = new Set(indemnity.map((r) => r.claim)).size;
      value = claims ? indemnity.reduce((sum, r) => sum + r.paid, 0) / claims : null;
    } else {
      value = members.reduce((sum, r) => sum + r.paid, 0);
      if (impl.exactness === 'approximate') value = Math.round(value * 1.012);
    }
    return { time, dims, value };
  });
  rows.sort((a, b) => a.time.localeCompare(b.time) || a.dims.join().localeCompare(b.dims.join()));
  if (impl.kind === 'ytd' && q.gran === 'month') {
    const running = {};
    rows = rows.map((row) => { const k = row.dims.join(); running[k] = (running[k] || 0) + row.value; return Object.assign({}, row, { value: running[k] }); });
  }
  return rows;
}

// ---------------------------------------------------------------- drafts, and who wrote what

/** The draft of an asset: a copy of the released one, or a new one. A draft changes nothing that is released. */
function draftOf(kind, id, fresh) {
  const key = kind + '/' + id;
  if (!S.drafts[key]) {
    const from = KINDS[kind].all()[id];
    S.drafts[key] = { kind, id, isNew: !from, data: from ? clone(from) : fresh, prov: {}, agent: { asked: false, decided: {} } };
  }
  return S.drafts[key];
}
/** Who last wrote a field of a draft: nothing for what was released, a person, or the agent and whether a person confirmed it. */
function provBadge(draft, field) {
  const p = draft.prov[field];
  if (!p) return '';
  if (p.by === 'agent') {
    if (p.confirmed) return `<span class="prov ok">智能体起草 · ${p.confirmed} 已确认</span>`;
    // Confirming is a person's act: the agent cannot confirm what it wrote.
    const confirm = me().agent ? '' : ` <button class="btn ghost small" onclick="A.confirm('${draft.kind}/${draft.id}','${field}')">确认</button>`;
    return `<span class="prov agent">智能体起草 · 待确认</span>${confirm}`;
  }
  return `<span class="prov">${p.by} 填写</span>`;
}
const wrote = (draft, field) => { draft.prov[field] = { by: me().agent ? 'agent' : me().name }; };
/** How much of a draft an agent wrote, and how much of that a person has looked at. */
function provSummary(draft) {
  const all = Object.values(draft.prov);
  const agent = all.filter((p) => p.by === 'agent');
  return { people: all.length - agent.length, agent: agent.length, unconfirmed: agent.filter((p) => !p.confirmed).length };
}

/**
 * The panel beside every editor where a person and an agent work on one draft.
 * The agent proposes a value for a field, says where it got it and how sure it
 * is; the person takes it or leaves it. What it could not decide it asks.
 */
function agentPanel(draft) {
  const script = AGENT[draft.kind];
  const key = draft.kind + '/' + draft.id;
  if (me().agent) return '<div class="agent"><div class="agent-head"><b>你就是智能体</b></div><p class="muted">它的工具：搜索已发布资产、描述数据源、读取契约、起草、校验、试运行、对账、提出变更。批准、发布和授权不在它的工具清单里。</p></div>';
  if (!draft.agent.asked) {
    return `<div class="agent"><div class="agent-head"><b>与智能体一起做</b><span class="proto">原型里没有模型，回答是写好的</span></div>
      <p class="muted">它可以${script.brief}。它给出的是建议：每一项都带来源，由你决定取不取。</p>
      <button class="btn ghost" onclick="A.agentAsk('${key}')">${script.brief}</button></div>`;
  }
  const items = script.suggestions.map((s) => {
    const decided = draft.agent.decided[s.id];
    return `<div class="sugg ${decided || ''}"><div class="spread"><b>${esc(s.field)}</b><span class="tag ${s.conf === '高' ? 'green' : 'amber'}">把握：${s.conf}</span></div>
      <div class="defn">${esc(s.value)}</div><p class="why">依据：${esc(s.why)}</p>
      ${decided ? `<span class="muted">${decided === 'yes' ? '已采纳' : '未采纳'}</span>` : `<div class="row"><button class="btn" onclick="A.agentTake('${key}','${s.id}',true)">采纳</button><button class="btn ghost" onclick="A.agentTake('${key}','${s.id}',false)">不采纳</button></div>`}</div>`;
  }).join('');
  return `<div class="agent"><div class="agent-head"><b>智能体的建议</b><span class="muted">${script.suggestions.length} 项</span></div>
    ${items}
    ${script.questions.length ? `<h3>它拿不准、留给人的问题</h3>${script.questions.map((q) => `<div class="note">${esc(q)}</div>`).join('')}` : ''}
    <details><summary class="muted" style="cursor:pointer">它调用了哪些工具</summary><ol class="tools">${script.tools.map((t) => `<li>${esc(t)}</li>`).join('')}</ol></details></div>`;
}

// ---------------------------------------------------------------- the frame

const ROUTES = {};
const SPACE_OF = { home: 'home', metrics: 'metrics', metric: 'metrics', explore: 'metrics', mine: 'metrics', model: 'model', edit: 'model', changes: 'changes', change: 'changes', run: 'changes', releases: 'releases', release: 'releases', access: 'access', ops: 'ops' };
const spaces = () => (S.viewAs ? WORKSPACES.filter((w) => w.id === 'metrics') : WORKSPACES.filter((w) => w.roles.some(has)));

function shell(active) {
  document.getElementById('nav').innerHTML = spaces()
    .map((w) => `<a href="${w.home}" class="${w.id === active ? 'on' : ''}">${w.name}<small>${w.sub}</small></a>`).join('');
  const person = me();
  document.getElementById('strip').innerHTML = `
    <div><label>业务线</label><select><option>property / claims</option><option disabled>property / underwriting（未授权）</option></select></div>
    <div><label>生效版本</label><b>${S.effective}</b></div>
    <div class="grow"><input class="search" type="text" placeholder="搜索指标、数据集、视图、维度…" onkeydown="if(event.key==='Enter')A.search(this.value)"></div>
    <div class="who"><label>登录为</label>
      <select onchange="A.signIn(this.value)">${Object.entries(PEOPLE).map(([id, p]) => `<option value="${id}" ${id === S.user ? 'selected' : ''}>${p.name} · ${p.title}</option>`).join('')}</select>
      <span class="scope">${esc(person.group)} · ${esc(myScope())}</span></div>`;
  document.getElementById('banner').innerHTML = S.viewAs
    ? `<div class="as-banner"><span>正在以 <b>${viewer().name}</b>（${viewer().group}）的身份查看。一切都按他的授权计算，这次查看已记入审计。</span><button onclick="A.stopViewAs()">结束</button></div>`
    : person.agent ? '<div class="as-banner agent-banner"><span>你现在是<b>编写智能体</b>：一个有工具清单的参与者。它能读、起草、校验、提出变更；批准、发布、授权不在清单里，所以那些按钮对它不存在。</span></div>' : '';
}
function page(active, html) {
  shell(active);
  const main = document.getElementById('main');
  main.innerHTML = html;
  // A new page rises into place and starts at its top; a page that only
  // redraws itself, as when a box is ticked, stays where it is.
  const moved = page.at !== location.hash;
  page.at = location.hash;
  main.style.animation = 'none';
  if (moved) { void main.offsetWidth; main.style.animation = ''; window.scrollTo(0, 0); }
}
const tabs = (base, current, items) => `<div class="tabs">${items.map(([id, name]) => `<a class="${id === current ? 'on' : ''}" href="${base}/${id}">${name}</a>`).join('')}</div>`;
const stateSeal = { draft: ['草稿', 'grey'], validated: ['已校验', 'amber'], review: ['评审中', 'amber'], approved: ['已批准', 'green'], released: ['已发布', ''], rejected: ['已驳回', 'grey'] };
const seal = (state) => `<span class="seal ${stateSeal[state][1]}">${stateSeal[state][0]}</span>`;
const textBlock = (lines) => `<div class="diff">${lines.map((line) => `<div>${esc(line)}</div>`).join('')}</div>`;
const crumb = (...parts) => `<div class="crumb">${parts.map((p) => (Array.isArray(p) ? `<a href="${p[1]}">${p[0]}</a>` : p)).join(' / ')}</div>`;

const A = {
  signIn(id) { S.user = id; S.viewAs = null; S.ex = null; location.hash = spaces()[0].home; route(); },
  viewAs(id) { S.viewAs = id; S.ex = null; log(`以「${PEOPLE[id].name}」的身份查看指标`, '核对授权'); location.hash = '#/metrics'; route(); },
  stopViewAs() { S.viewAs = null; S.ex = null; location.hash = '#/access/viewas'; route(); },
  closeDrawer() { document.getElementById('drawer').innerHTML = ''; },
  agentAsk(key) { S.drafts[key].agent.asked = true; toast('智能体读了契约和数据源，给出了建议'); route(); },
  agentTake(key, sid, yes) {
    const draft = S.drafts[key];
    const s = AGENT[draft.kind].suggestions.find((x) => x.id === sid);
    draft.agent.decided[sid] = yes ? 'yes' : 'no';
    if (yes) { s.apply(draft.data); draft.prov[s.field] = { by: 'agent', confirmed: me().name }; }
    route();
  },
  search(text) {
    const q = text.trim();
    if (!q) return;
    const hit = (o) => [o.id, o.name, ...(o.synonyms || [])].some((x) => x && x.includes(q));
    const metric = metricsIn().find((m) => hit(m) && scopesOf(viewer(), m.id) !== undefined);
    if (metric) { location.hash = `#/metric/${metric.id}/definition`; return; }
    for (const kind of ['dataset', 'view', 'dimension', 'tech']) {
      const found = Object.values(KINDS[kind].all()).find(hit);
      if (found && spaces().some((w) => w.id === 'model')) { location.hash = `#/edit/${kind}/${found.id}`; return; }
    }
    toast(`在你可见的范围内没有找到「${q}」`);
  },
};

function route() {
  A.closeDrawer();
  const parts = (location.hash || '').replace(/^#\//, '').split('/');
  const space = SPACE_OF[parts[0]];
  if (!space || !spaces().some((w) => w.id === space) || !ROUTES[parts[0]]) { location.hash = spaces()[0].home; return; }
  ROUTES[parts[0]](...parts.slice(1));
}
