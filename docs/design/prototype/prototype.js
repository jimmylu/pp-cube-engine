'use strict';
// The prototype of docs/design/product.md. Everything here is made up: the
// people, the grants, the rows the numbers are computed from. Nothing is sent
// anywhere and nothing is kept.

// ---------------------------------------------------------------- data

const DIMS = {
  loss_line: { name: '险种', values: { MOTOR: '车险', PROPERTY: '财产险', LIABILITY: '责任险' } },
  region: { name: '区域', values: { East: '华东', North: '华北' } },
  payment_kind: { name: '赔付类型', values: { INDEMNITY: '赔款', EXPENSE: '费用' } },
};
const TIME = { id: 'payment_date', name: '支付日期' };
const MONTHS = ['2025-11', '2025-12', '2026-01', '2026-02', '2026-03', '2026-04', '2026-05', '2026-06', '2026-07', '2026-08'];
const ROWS = [
  { m: '2025-11', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 700, claim: 'C1' },
  { m: '2026-01', loss_line: 'LIABILITY', region: 'North', payment_kind: 'INDEMNITY', paid: 3000, claim: 'C2' },
  { m: '2026-02', loss_line: 'LIABILITY', region: 'North', payment_kind: 'EXPENSE', paid: 400, claim: 'C2' },
  { m: '2026-03', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 500, claim: 'C3' },
  { m: '2026-04', loss_line: 'PROPERTY', region: 'East', payment_kind: 'INDEMNITY', paid: 300, claim: 'C4' },
  { m: '2026-05', loss_line: 'MOTOR', region: 'North', payment_kind: 'INDEMNITY', paid: 4000, claim: 'C5' },
  { m: '2026-06', loss_line: 'MOTOR', region: 'East', payment_kind: 'EXPENSE', paid: 250, claim: 'C3' },
  { m: '2026-07', loss_line: 'PROPERTY', region: 'North', payment_kind: 'INDEMNITY', paid: 1200, claim: 'C6' },
  { m: '2026-08', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 900, claim: 'C7' },
];

const METRICS = {
  paid_losses: {
    id: 'paid_losses', name: '已付赔款', version: 1, unit: '元', precision: 0, owner: '周岚',
    definition: '在一段时期内实际支付出去的赔款与理赔费用之和，按支付日期计。',
    formula: '已付赔款 = 赔款支付 + 理赔费用支付', synonyms: ['已决赔付', '赔付支出'],
  },
  indemnity_severity: {
    id: 'indemnity_severity', name: '案均赔款', version: 1, unit: '元/件', precision: 0, owner: '周岚',
    definition: '平均每件赔案支付的赔款，不含理赔费用。',
    formula: '案均赔款 = 赔款支付 ÷ 有赔款支付的赔案件数', synonyms: ['案均'],
  },
  paid_year_to_date: {
    id: 'paid_year_to_date', name: '年累计已付赔款', version: 1, unit: '元', precision: 0, owner: '周岚',
    definition: '从当年 1 月 1 日起累计到所问时点的已付赔款。',
    formula: '年累计 = 当年年初至今各月已付赔款之和', synonyms: ['YTD 已付'],
  },
};
// `since` is the release an implementation first appears in; null is not released.
const IMPLS = {
  m_paid: {
    id: 'm_paid', metric: 'paid_losses', view: 'paid_claims', role: 'primary', priority: 0, freshness: 'daily',
    exactness: 'exact', from: null, scope: {}, dims: ['loss_line', 'region', 'payment_kind'], kind: 'sum', since: '2026-11',
    definition: 'sum(payment_rows.paid_amount) by payment_date',
  },
  m_paid_fast: {
    id: 'm_paid_fast', metric: 'paid_losses', view: 'paid_stream', role: 'alternative', priority: -5, freshness: 'realtime',
    exactness: 'approximate', tolerance: 0.02, from: '2026-01', scope: { loss_line: ['MOTOR', 'PROPERTY'] },
    dims: ['loss_line', 'payment_kind'], kind: 'sum', since: null,
    definition: 'sum(payment_stream.paid_amount) by payment_date',
    differences: ['数据集不同：payment_stream，而不是 payment_rows。这是位置上的差异，由“与主实现对账”的数据检查来验证。'],
    deviation: '取自实时流，延迟约一分钟；日终对账之前，金额与主实现可能有 2% 以内的出入。',
  },
  m_indemnity_severity: {
    id: 'm_indemnity_severity', metric: 'indemnity_severity', view: 'paid_claims', role: 'primary', priority: 0,
    freshness: 'daily', exactness: 'exact', from: '2025-01', scope: {}, dims: ['loss_line', 'region'], kind: 'ratio', since: '2026-11',
    definition: 'sum(payment_rows.paid_amount)[payment_kind equals INDEMNITY] / count(claim_rows) by payment_date',
    baseline: 'severity_2026',
  },
  m_paid_ytd: {
    id: 'm_paid_ytd', metric: 'paid_year_to_date', view: 'paid_claims', role: 'primary', priority: 0, freshness: 'daily',
    exactness: 'exact', from: null, scope: {}, dims: ['loss_line', 'region'], kind: 'ytd', needsPeriod: true, since: '2026-12',
    definition: 'sum(payment_rows.paid_amount) by payment_date, accumulated from the start of the year',
  },
};
const FRESH = { realtime: '实时', intraday: '日内', daily: '每日' };
const STALE = { realtime: 0, intraday: 1, daily: 2 };
const ROLE = { primary: '主实现', alternative: '备选实现', deprecated: '已弃用' };

const PEOPLE = {
  lin: { name: '林珂', title: '分析师', group: '理赔分析-华东', roles: ['analyst'] },
  zhoulan: { name: '周岚', title: '业务负责人', group: '理赔业务', roles: ['owner'] },
  shentuo: { name: '沈拓', title: '数据工程师', group: '数据平台', roles: ['engineer'] },
  guheng: { name: '顾衡', title: '发布审批人', group: '数据治理', roles: ['approver'] },
  bailu: { name: '白露', title: '域负责人', group: '理赔业务', roles: ['domain'] },
  weichuan: { name: '魏川', title: '运维人员', group: '平台运维', roles: ['operator'] },
};
const WORKSPACES = [
  { id: 'metrics', name: '指标', sub: '查找 · 询问', roles: ['analyst', 'owner', 'engineer', 'approver', 'domain'], home: '#/metrics' },
  { id: 'studio', name: '工作台', sub: '定义 · 校验', roles: ['owner', 'engineer', 'approver'], home: '#/studio' },
  { id: 'releases', name: '发布', sub: '评审 · 生效', roles: ['owner', 'engineer', 'approver'], home: '#/releases' },
  { id: 'access', name: '访问', sub: '授权 · 范围', roles: ['domain'], home: '#/access/grants' },
  { id: 'ops', name: '运维', sub: '服务 · 执行', roles: ['operator'], home: '#/ops' },
];

// ---------------------------------------------------------------- state

const S = {
  user: new URLSearchParams(location.search).get('user') || 'lin',
  viewAs: null,
  effective: '2026-12',
  versions: [
    { v: '2026-11', at: '2026-11-03', by: '顾衡', note: '首次发布：已付赔款、案均赔款', checks: '14 项通过' },
    { v: '2026-12', at: '2026-12-01', by: '顾衡', note: '新增年累计已付赔款', checks: '17 项通过' },
  ],
  grants: [
    { id: 'G-1', to: '理赔分析-华东', metrics: ['paid_losses', 'indemnity_severity'], scope: { region: ['East'] }, until: '2027-03-31', by: '白露', why: '华东区理赔分析' },
    { id: 'G-2', to: '理赔业务', metrics: '*', scope: {}, until: '2027-12-31', by: '白露', why: '业务线负责团队' },
    { id: 'G-3', to: '数据平台', metrics: ['paid_losses'], scope: { loss_line: ['MOTOR'] }, until: '2027-06-30', by: '白露', why: '维护车险数据集，试算用' },
    { id: 'G-4', to: '数据治理', metrics: '*', scope: {}, until: '2027-12-31', by: '白露', why: '发布前核对' },
  ],
  audit: [
    { at: '2026-12-01 09:12', who: '白露', what: '授予「数据平台」已付赔款，范围：险种为车险', why: '维护车险数据集，试算用' },
    { at: '2026-12-01 10:40', who: '顾衡', what: '使版本 2026-12 生效', why: '例行发布' },
  ],
  changes: [
    {
      id: 'CU-12', title: '为「已付赔款」新增实时实现', by: 'shentuo', state: 'review', kind: 'impl', target: 'm_paid_fast',
      why: '理赔看板需要当天的已付赔款，主实现是每日批量，晚一天。',
      checks: { at: '2026-12-05 16:20', passed: 19, failed: 0, notRun: 0 },
      talk: [{ by: '沈拓', text: '备选实现只覆盖车险和财产险，2026 年起。与主实现按月对账，一致。' }],
    },
    {
      id: 'CU-13', title: '修订「案均赔款」的定义文字', by: 'zhoulan', state: 'draft', kind: 'text', target: 'indemnity_severity',
      why: '原定义没有说明“赔案”是指有赔款支付的赔案。',
      checks: null, talk: [],
    },
  ],
  drafts: {
    indemnity_severity: Object.assign({}, METRICS.indemnity_severity, {
      definition: '平均每件有赔款支付的赔案所支付的赔款，不含理赔费用；只有费用支付的赔案不计入件数。',
    }),
  },
  techDraft: null,
  execs: [
    { at: '09:02:11', who: '林珂', metric: 'paid_losses', impl: 'm_paid', outcome: 'ok' },
    { at: '09:02:40', who: '林珂', metric: 'paid_year_to_date', impl: '—', outcome: 'refused: 未被授予' },
    { at: '09:15:03', who: '看板服务（代 林珂）', metric: 'indemnity_severity', impl: 'm_indemnity_severity', outcome: 'ok' },
  ],
  ex: null,
  nextCu: 14,
};

// ---------------------------------------------------------------- helpers

const esc = (text) => String(text == null ? '' : text).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const me = () => PEOPLE[S.user];
const viewer = () => PEOPLE[S.viewAs || S.user];
const has = (role) => me().roles.includes(role);
const fmt = (value, metric) => (value == null ? '—' : Number(value).toLocaleString('zh-CN', { maximumFractionDigits: metric ? metric.precision : 0 }));
const label = (dim, value) => (DIMS[dim] && DIMS[dim].values[value]) || value;
const now = () => new Date().toTimeString().slice(0, 8);
const hash12 = (text) => { let h = 2166136261; for (const c of text) { h ^= c.charCodeAt(0); h = Math.imul(h, 16777619); } return (h >>> 0).toString(16).padStart(8, '0') + (Math.imul(h, 31) >>> 0).toString(16).padStart(8, '0').slice(0, 4); };
function toast(text) {
  const el = document.getElementById('toast');
  el.innerHTML = `<div class="toast">${esc(text)}</div>`;
  clearTimeout(toast.t); toast.t = setTimeout(() => { el.innerHTML = ''; }, 2400);
}
/** The implementations of a metric in the release in effect, in the order they are tried. */
function implsOf(metric, version) {
  const v = version || S.effective;
  return Object.values(IMPLS)
    .filter((impl) => impl.metric === metric && impl.since && impl.since <= v)
    .sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));
}
const metricsIn = (version) => Object.values(METRICS).filter((metric) => implsOf(metric.id, version).length);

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
/** The viewer's scope across the metrics they are granted, for the strip at the top. */
function myScope() {
  const person = viewer();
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
      if (!asked.length || !asked.every((v) => covered.includes(v))) {
        reasons.push(`只覆盖${DIMS[dim].name}：${covered.map((v) => label(dim, v)).join('、')}；需要用过滤限定在其中`);
      }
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

// ---------------------------------------------------------------- shell

function shell(active) {
  const spaces = S.viewAs ? WORKSPACES.filter((w) => w.id === 'metrics') : WORKSPACES.filter((w) => w.roles.some(has));
  document.getElementById('nav').innerHTML = spaces
    .map((w) => `<a href="${w.home}" class="${w.id === active ? 'on' : ''}">${w.name}<small>${w.sub}</small></a>`).join('');
  const person = me();
  document.getElementById('strip').innerHTML = `
    <div><label>业务线</label><select><option>property / claims</option><option disabled>property / underwriting（未授权）</option></select></div>
    <div><label>生效版本</label><b>${S.effective}</b></div>
    <div class="grow"></div>
    <div class="who"><label>登录为</label>
      <select onchange="A.signIn(this.value)">${Object.entries(PEOPLE).map(([id, p]) => `<option value="${id}" ${id === S.user ? 'selected' : ''}>${p.name} · ${p.title}</option>`).join('')}</select>
      <span class="scope">${esc(person.group)} · ${esc(myScope())}</span></div>`;
  document.getElementById('banner').innerHTML = S.viewAs
    ? `<div class="as-banner"><span>正在以 <b>${viewer().name}</b>（${viewer().group}）的身份查看。一切都按他的授权计算，这次查看已记入审计。</span><button onclick="A.stopViewAs()">结束</button></div>` : '';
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

// ---------------------------------------------------------------- Metrics

function pageCatalogue() {
  const person = viewer();
  const all = metricsIn();
  const mine = all.filter((m) => scopesOf(person, m.id) !== undefined);
  const cards = mine.map((m, at) => {
    const impls = implsOf(m.id);
    const dims = [...new Set(impls.flatMap((i) => i.dims))];
    return `<a class="card" style="animation-delay:${at * 60}ms" href="#/metric/${m.id}/definition">
      <div class="name">${m.name}</div><div class="id">${m.id} · v${m.version}</div>
      <p>${esc(m.definition)}</p>
      <div class="meta"><span>单位 ${m.unit}</span><span>负责人 ${m.owner}</span><span>${impls.length} 个实现</span></div>
      <div style="margin-top:10px">${dims.map((d) => `<span class="tag">${DIMS[d].name}</span>`).join('')}<span class="tag">${TIME.name}</span></div>
    </a>`;
  }).join('');
  page('metrics', `
    <h1>指标目录</h1>
    <p class="lede">版本 ${S.effective} 中你可以询问的业务指标。每个指标是一条字典条目：它是什么意思由业务负责人说了算，怎么算出来由它的实现负责。</p>
    ${mine.length ? `<div class="cards">${cards}</div>` : '<div class="note">你在这条业务线上没有被授予任何指标。</div>'}
    ${all.length > mine.length ? `<p class="muted" style="margin-top:14px">这条业务线还有 ${all.length - mine.length} 个指标没有授予你；它们不在这里列出。<span class="proto">是否改为“可申请”，见设计待定问题 4</span></p>` : ''}`);
}

function pageMetric(id, tab) {
  const metric = METRICS[id];
  const person = viewer();
  const scopes = metric && scopesOf(person, id);
  if (!metric || scopes === undefined || !implsOf(id).length) return page('metrics', `<h1>没有这个指标</h1><p class="lede">它不存在，或者没有授予你。</p><a class="btn ghost" href="#/metrics">回到目录</a>`);
  const impls = implsOf(id);
  let body = '';
  if (tab === 'definition') {
    body = `<div class="cols"><div class="sheet"><dl>
      <dt>定义</dt><dd>${esc(metric.definition)}</dd>
      <dt>文字公式</dt><dd>${esc(metric.formula)}</dd>
      <dt>单位</dt><dd>${metric.unit}，保留 ${metric.precision} 位小数</dd>
      <dt>负责人</dt><dd>${metric.owner}</dd>
      <dt>同义词</dt><dd>${metric.synonyms.map((s) => `<span class="tag">${s}</span>`).join('')}</dd>
      <dt>版本</dt><dd>v${metric.version}，发布于 ${S.effective}</dd></dl></div>
      <div><div class="note">业务指标是字典里的一条：只有文字，没有表和 SQL。<br>它怎么算，看“实现”页签。</div>
      <p class="muted">你的范围：<b style="color:var(--ink)">${esc(scopeText(scopes))}</b></p></div></div>`;
  } else if (tab === 'impl') {
    body = `<p class="lede">${impls.length > 1 ? '这个指标有多个实现。它们算的是同一个口径，差别都列在这里；询问时由服务按规则选择其一，并告诉你选了哪个。' : '这个指标只有一个实现。'}</p>
      <div class="cols">${impls.map((impl) => `<div class="sheet ${impl.role === 'primary' ? 'primary' : 'alt'}">
        <div class="spread"><b style="font:700 17px var(--serif)">${impl.id}</b><span class="tag ${impl.role === 'primary' ? 'ink' : 'amber'}">${ROLE[impl.role]}</span></div>
        <h3>它计算什么</h3><div class="defn">${esc(impl.definition)}</div>
        <dl><dt>新鲜度</dt><dd>${FRESH[impl.freshness]}</dd>
        <dt>精确性</dt><dd>${impl.exactness === 'exact' ? '精确' : `近似，容差 ${impl.tolerance * 100}%`}</dd>
        <dt>覆盖时间</dt><dd>${impl.from ? impl.from + ' 起' : '全部'}</dd>
        <dt>覆盖范围</dt><dd>${Object.keys(impl.scope).length ? esc(scopeWords(impl.scope)) : '全部'}</dd>
        <dt>可按维度</dt><dd>${impl.dims.map((d) => `<span class="tag">${DIMS[d].name}</span>`).join('')}</dd>
        <dt>优先级</dt><dd>${impl.priority}</dd></dl>
        ${impl.differences ? `<h3>与主实现的差异（计算得出）</h3>${impl.differences.map((d) => `<div class="note">${esc(d)}</div>`).join('')}
          <h3>作者的说明</h3><p>${esc(impl.deviation)}</p>` : ''}
      </div>`).join('')}</div>`;
  } else if (tab === 'dims') {
    const dims = [...new Set(impls.flatMap((i) => i.dims))];
    const mineOn = (dim) => (scopes === null ? '全部' : [...new Set(scopes.flatMap((s) => (s[dim] || Object.keys(DIMS[dim].values)).map((v) => label(dim, v))))].join('、'));
    body = `<table><tr><th>维度</th>${impls.map((i) => `<th>${i.id}</th>`).join('')}<th>你可见的取值</th></tr>
      ${dims.map((d) => `<tr><td><b>${DIMS[d].name}</b> <span class="mono muted">${d}</span></td>${impls.map((i) => `<td>${i.dims.includes(d) ? '支持' : '<span class="muted">—</span>'}</td>`).join('')}<td>${mineOn(d)}</td></tr>`).join('')}
      <tr><td><b>${TIME.name}</b> <span class="mono muted">${TIME.id}</span></td>${impls.map(() => '<td>时期与粒度</td>').join('')}<td>全部</td></tr></table>`;
  } else if (tab === 'baseline') {
    body = id === 'indemnity_severity' ? `<p class="lede">对账基准是从可信来源抄录的期望值。技术指标必须在容差内算出同样的数，才算通过数据检查。</p>
      <table><tr><th>时期</th><th>切片</th><th class="num">期望值</th><th class="num">实现算出</th><th>结果</th></tr>
      <tr><td>2026-01 至 2026-08</td><td>险种为车险</td><td class="num">2,700</td><td class="num">2,700</td><td><span class="tag green">一致</span></td></tr>
      <tr><td>2026-01 至 2026-08</td><td>险种为责任险</td><td class="num">3,000</td><td class="num">3,000</td><td><span class="tag green">一致</span></td></tr>
      <tr><td>2026-01 至 2026-08</td><td>（全部）</td><td class="num">1,980</td><td class="num">1,980</td><td><span class="tag green">一致</span></td></tr></table>
      <p class="muted">来源：财务月报（手工抄录）。最近一次检查：2026-12-05，容差 0.1%。</p>` : '<div class="note">这个指标的实现没有指定对账基准。</div>';
  } else {
    body = `<table><tr><th>版本</th><th>发布</th><th>变化</th><th>变更单元</th></tr>
      ${S.versions.slice().reverse().filter((v) => implsOf(id, v.v).length).map((v) => `<tr><td><b>${v.v}</b>${v.v === S.effective ? ' <span class="tag red">生效中</span>' : ''}</td><td>${v.at} · ${v.by}</td><td>${esc(v.note)}</td><td class="mono">${v.cu || '—'}</td></tr>`).join('')}</table>`;
  }
  page('metrics', `
    <div class="crumb"><a href="#/metrics">指标目录</a> / ${metric.name}</div>
    <div class="spread"><div><h1>${metric.name}</h1><div class="mono muted">${metric.id} · v${metric.version} · ${metric.unit}</div></div>
      <a class="btn" href="#/explore/${id}">询问这个指标</a></div>
    ${tabs('#/metric/' + id, tab, [['definition', '定义'], ['impl', `实现（${impls.length}）`], ['dims', '维度'], ['baseline', '对账基准'], ['history', '历史']])}
    ${body}`);
}

function pageExplore(id) {
  const metric = METRICS[id];
  const person = viewer();
  if (!metric || scopesOf(person, id) === undefined) return pageMetric(id, 'definition');
  if (!S.ex || S.ex.metric !== id) S.ex = { metric: id, q: { dims: [], from: '', to: '', gran: '', filters: {}, fresh: '', exact: false }, result: null };
  const { q } = S.ex;
  const scopes = scopesOf(person, id);
  const impls = implsOf(id);
  const dims = [...new Set(impls.flatMap((i) => i.dims))];
  // A person chooses among the values of their own scope; what is outside it is not shown.
  const allowed = (dim) => (scopes === null ? Object.keys(DIMS[dim].values) : [...new Set(scopes.flatMap((s) => s[dim] || Object.keys(DIMS[dim].values)))]);
  const planned = plan(id, q, person);
  const monthOptions = (selected, blank) => `<option value="">${blank}</option>` + MONTHS.map((m) => `<option ${m === selected ? 'selected' : ''}>${m}</option>`).join('');
  let outcome;
  if (planned.chosen) {
    outcome = `<div class="plan"><div class="lead">将由 <span class="mono">${planned.chosen.id}</span> 回答</div><ul>
      ${planned.considered.map((c) => `<li class="${c.outcome === 'chosen' ? 'chosen' : c.outcome === 'no' ? 'no' : ''}"><i>${c.outcome === 'chosen' ? '选中' : c.outcome === 'fits' ? '也合适' : '不合适'}</i><span><span class="mono">${c.impl.id}</span>（${ROLE[c.impl.role]}，优先级 ${c.impl.priority}）${c.reasons.length ? '：' + c.reasons.map(esc).join('；') : c.outcome === 'fits' ? '：排在后面' : ''}</span></li>`).join('')}</ul></div>`;
  } else {
    outcome = `<div class="note bad"><b>${esc(planned.refusal.text)}</b>
      ${planned.considered.map((c) => `<div style="margin-top:6px"><span class="mono">${c.impl.id}</span>：${c.reasons.map(esc).join('；')}</div>`).join('')}</div>`;
  }
  let result = '';
  if (S.ex.result) {
    const { rows, impl } = S.ex.result;
    const head = [...(q.gran ? [TIME.name] : []), ...q.dims.map((d) => DIMS[d].name), metric.name];
    const max = Math.max(1, ...rows.map((r) => r.value || 0));
    result = `<h2>结果 <span class="proto">数字由页面里的几行虚构数据算出</span></h2>
      <div class="spread"><p class="muted" style="margin:0">范围：<b style="color:var(--ink)">${esc(scopeText(scopes))}</b> · 由 <span class="mono">${impl.id}</span> 回答${impl.exactness === 'approximate' ? ' · <span class="tag amber">近似值</span>' : ''}</p>
        <button class="btn ghost" onclick="A.basis()">这个数字的依据</button></div>
      ${rows.length ? `<table style="margin-top:10px"><tr>${head.map((h, at) => `<th class="${at === head.length - 1 ? 'num' : ''}">${h}</th>`).join('')}</tr>
        ${rows.map((r) => `<tr>${q.gran ? `<td class="mono">${r.time}</td>` : ''}${r.dims.map((v, at) => `<td>${label(q.dims[at], v)}</td>`).join('')}<td class="num">${fmt(r.value, metric)} ${metric.unit}</td></tr>`).join('')}</table>
        <div class="bars">${rows.map((r) => `<div style="height:${Math.round(((r.value || 0) / max) * 100)}%"><span>${fmt(r.value, metric)}</span></div>`).join('')}</div>
        <div class="bar-labels">${rows.map((r) => `<span>${[r.time, ...r.dims.map((v, at) => label(q.dims[at], v))].filter(Boolean).join(' ') || '合计'}</span>`).join('')}</div>` : '<div class="note">在你的范围和所选条件内没有数据。</div>'}`;
  }
  page('metrics', `
    <div class="crumb"><a href="#/metrics">指标目录</a> / <a href="#/metric/${id}/definition">${metric.name}</a> / 询问</div>
    <h1>询问：${metric.name}</h1>
    <p class="lede">选维度、时期和过滤。你不需要知道表、视图或 SQL；由哪个实现回答、为什么，下面随时告诉你。</p>
    <div class="cols wide"><div class="sheet">
      <div class="field"><label>按维度分组</label><div class="checks">${dims.map((d) => `<label><input type="checkbox" ${q.dims.includes(d) ? 'checked' : ''} onchange="A.exDim('${d}', this.checked)"> ${DIMS[d].name}</label>`).join('')}</div></div>
      <div class="field"><label>时期（${TIME.name}）</label><div class="row">
        <select onchange="A.exSet('from', this.value)">${monthOptions(q.from, '不限')}</select><span>至</span>
        <select onchange="A.exSet('to', this.value)">${monthOptions(q.to, '不限')}</select></div></div>
      <div class="field"><label>时间粒度</label><select onchange="A.exSet('gran', this.value)">
        ${[['', '整个时期一个值'], ['month', '按月'], ['year', '按年']].map(([v, n]) => `<option value="${v}" ${q.gran === v ? 'selected' : ''}>${n}</option>`).join('')}</select></div>
      ${dims.map((d) => `<div class="field"><label>过滤：${DIMS[d].name}</label><div class="checks">${allowed(d).map((v) => `<label><input type="checkbox" ${(q.filters[d] || []).includes(v) ? 'checked' : ''} onchange="A.exFilter('${d}','${v}', this.checked)"> ${label(d, v)}</label>`).join('')}</div></div>`).join('')}
      <div class="field"><label>对实现的要求</label><div class="row">
        <select onchange="A.exSet('fresh', this.value)">${[['', '新鲜度不限'], ['intraday', '至少日内'], ['realtime', '实时']].map(([v, n]) => `<option value="${v}" ${q.fresh === v ? 'selected' : ''}>${n}</option>`).join('')}</select>
        <label><input type="checkbox" ${q.exact ? 'checked' : ''} onchange="A.exSet('exact', this.checked)"> 必须精确</label></div></div>
      <button class="btn" ${planned.chosen ? '' : 'disabled'} onclick="A.run()">运行</button>
    </div><div>
      ${outcome}
      <details><summary class="muted" style="cursor:pointer">这条查询的 JSON（可复制到客户端）</summary><div class="defn">${esc(JSON.stringify(queryJson(id, q)))}</div></details>
      ${result}
    </div></div>`);
}
function queryJson(id, q) {
  const out = { metric: id };
  if (q.dims.length) out.dimensions = q.dims;
  if (q.from) { out.time = { from: q.from + '-01', to: (q.to || q.from) + '-28' }; if (q.gran) out.time.granularity = q.gran; }
  const filters = Object.entries(q.filters).filter(([, v]) => v.length).map(([dimension, values]) => ({ dimension, operator: 'equals', values }));
  if (filters.length) out.filters = filters;
  if (q.fresh || q.exact) out.needs = Object.assign({}, q.fresh && { freshness: q.fresh }, q.exact && { exactness: 'exact' });
  return out;
}
function drawerBasis() {
  const { metric: id, q, result } = S.ex;
  const metric = METRICS[id];
  const json = JSON.stringify(queryJson(id, q));
  document.getElementById('drawer').innerHTML = `<div class="drawer-veil" onclick="A.closeDrawer()"></div><div class="drawer">
    <button class="close" onclick="A.closeDrawer()">×</button>
    <div class="muted" style="letter-spacing:.3em;font-size:11px">凭 证</div>
    <h1 style="font-size:24px">这个数字的依据</h1>
    <h2>发布</h2><dl><dt>业务线</dt><dd>property / claims</dd><dt>版本</dt><dd>${S.effective} <span class="tag red">生效中</span></dd><dt>模型摘要</dt><dd class="mono">sha256:${hash12(S.effective + 'm')}…</dd></dl>
    <h2>指标</h2><dl><dt>业务指标</dt><dd>${metric.name} <span class="mono muted">${metric.id} v${metric.version}</span></dd><dt>实现</dt><dd class="mono">${result.impl.id}</dd><dt>它计算</dt><dd><div class="defn">${esc(result.impl.definition)}</div></dd></dl>
    <h2>为什么是它</h2><table>${result.considered.map((c) => `<tr><td class="mono">${c.impl.id}</td><td>${c.outcome === 'chosen' ? '<span class="tag green">选中</span>' : c.outcome === 'fits' ? '也合适，排在后面' : c.reasons.map(esc).join('；')}</td></tr>`).join('')}</table>
    <h2>谁在问，看到哪些行</h2><dl><dt>询问人</dt><dd>${viewer().name}（${viewer().group}）${S.viewAs ? `，由 ${me().name} 以他的身份查看` : ''}</dd><dt>应用的范围</dt><dd><b>${esc(scopeText(result.scopes))}</b></dd></dl>
    <h2>查询与语句</h2><div class="defn">${esc(json)}</div><dl><dt>语句指纹</dt><dd class="mono">${hash12(json + result.impl.id)}</dd><dt>运行于</dt><dd>${result.at}</dd></dl>
    <p class="muted" style="margin-top:20px">依据随每个数字返回。<span class="proto">事后按编号查询尚未建成</span></p></div>`;
}

// ---------------------------------------------------------------- Studio

const cuOf = (id) => S.changes.find((c) => c.id === id);
const STEPS = [['draft', '草稿'], ['validated', '已校验'], ['review', '评审中'], ['approved', '已批准'], ['released', '已发布']];
function pageStudio() {
  const list = S.changes.map((c) => `<tr class="link" onclick="location.hash='#/change/${c.id}/overview'"><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b></td><td>${PEOPLE[c.by].name}</td><td>${seal(c.state)}</td>
    <td>${c.checks ? `<span class="tag green">数据检查 ${c.checks.passed} 项通过</span>` : c.kind === 'impl' ? '<span class="tag amber">未运行数据检查</span>' : '<span class="muted">不涉及数据</span>'}</td></tr>`).join('');
  const kinds = [['业务指标', Object.keys(METRICS).length, 'metric'], ['技术指标', Object.keys(IMPLS).length, 'tech'], ['分析视图', 2, ''], ['数据集', 5, ''], ['维度', 4, ''], ['对账基准', 1, '']];
  page('studio', `
    <div class="spread"><div><h1>工作台</h1><p class="lede">所有定义的改动都从变更单元开始：草稿只有你看得到，校验通过后提交，另一个人批准，才会进入发布。</p></div>
      <div class="row"><button class="btn" onclick="A.newMetric()">新建业务指标</button><button class="btn ghost" onclick="A.newTech()">新建技术指标</button></div></div>
    <h2>变更单元</h2><table><tr><th>编号</th><th>做什么</th><th>作者</th><th>状态</th><th>数据检查</th></tr>${list}</table>
    <h2>资产</h2><div class="cards">${kinds.map(([name, count, kind]) => `<div class="card" ${kind ? `onclick="location.hash='#/assets/${kind}'"` : 'style="cursor:default"'}><div class="name">${name}</div><p>${count} 个${kind ? '' : ' <span class="proto">原型未展开</span>'}</p></div>`).join('')}</div>`);
}
function pageAssets(kind) {
  const rows = kind === 'metric'
    ? Object.values(METRICS).map((m) => `<tr class="link" onclick="A.editMetric('${m.id}')"><td><b>${m.name}</b></td><td class="mono">${m.id}</td><td>v${m.version}</td><td>${m.owner}</td><td>${implsOf(m.id).length ? '已发布' : '<span class="tag amber">未发布</span>'}</td></tr>`).join('')
    : Object.values(IMPLS).map((i) => `<tr class="link" onclick="A.editTech('${i.id}')"><td class="mono"><b>${i.id}</b></td><td>${METRICS[i.metric].name}</td><td>${ROLE[i.role]}</td><td>${FRESH[i.freshness]}</td><td>${i.since ? '发布于 ' + i.since : '<span class="tag amber">未发布</span>'}</td></tr>`).join('');
  page('studio', `<div class="crumb"><a href="#/studio">工作台</a> / 资产</div><h1>${kind === 'metric' ? '业务指标' : '技术指标'}</h1>
    <p class="lede">点一行打开它的表单。改动会进入一个变更单元的草稿，不会直接改变已发布的内容。</p>
    <table><tr>${(kind === 'metric' ? ['名称', 'id', '版本', '负责人', '状态'] : ['id', '实现的业务指标', '角色', '新鲜度', '状态']).map((h) => `<th>${h}</th>`).join('')}</tr>${rows}</table>`);
}

const yamlMetric = (d) => [`id: ${d.id}`, `version: ${d.version}`, `name: ${d.name}`, `definition: ${d.definition}`, `formula: ${d.formula}`, `unit: ${d.unit}`, `precision: ${d.precision}`, `owner: ${d.owner}`, `synonyms: [${(d.synonyms || []).join(', ')}]`];
function issuesMetric(d) {
  const issues = {};
  if (!/^[a-z][a-z0-9_]{1,63}$/.test(d.id || '')) issues.id = 'id 由小写字母、数字和下划线组成，以字母开头';
  if (!(d.name || '').trim()) issues.name = '需要一个名称';
  if ((d.definition || '').trim().length < 10) issues.definition = '定义太短：用一两句话说清它是什么、不含什么';
  if (!(d.formula || '').trim()) issues.formula = '用文字写出公式，给读的人看';
  if (!(d.unit || '').trim()) issues.unit = '需要单位';
  if (!(d.owner || '').trim()) issues.owner = '需要一位负责人';
  return issues;
}
const similar = (d) => Object.values(METRICS).filter((m) => m.id !== d.id && d.name && [...d.name].filter((ch) => m.name.includes(ch)).length >= 2);
function pageEditMetric(id) {
  const d = S.drafts[id];
  if (!d) return pageStudio();
  const cu = S.changes.find((c) => c.target === id && c.kind === 'text');
  const field = (key, name, area) => `<div class="field"><label>${name}</label>${area
    ? `<textarea rows="3" oninput="A.draft('${id}','${key}',this.value)">${esc(d[key])}</textarea>`
    : `<input type="text" value="${esc(d[key])}" ${key === 'id' && METRICS[id] ? 'disabled' : ''} oninput="A.draft('${id}','${key}',this.value)">`}<div id="e-${key}"></div></div>`;
  page('studio', `
    <div class="crumb"><a href="#/studio">工作台</a> / <a href="#/change/${cu.id}/overview">${cu.id}</a> / 业务指标</div>
    <div class="spread"><h1>${METRICS[id] ? '编辑' : '新建'}业务指标</h1>${seal(cu.state)}</div>
    <p class="lede">业务指标是字典里的一条，用文字写给人看。这里不选表，也不写 SQL。</p>
    <div class="cols"><div>
      ${field('name', '名称')}${field('id', 'id（发布后不能改）')}${field('definition', '定义', true)}${field('formula', '文字公式', true)}
      <div class="cols">${field('unit', '单位')}${field('owner', '负责人')}</div>
      <div class="row" style="margin-top:8px"><button class="btn" id="save" onclick="A.validate('${cu.id}')">校验并保存</button><a class="btn ghost" href="#/change/${cu.id}/overview">回到变更单元</a></div>
    </div><div>
      <h3>第 1 层校验 <span class="proto">随输入在浏览器里运行</span></h3><div id="summary"></div>
      <h3>文本 <span class="proto">被评审和发布的就是它</span></h3><div class="diff" id="yaml"></div>
    </div></div>`);
  refreshMetric(id);
}
function refreshMetric(id) {
  const d = S.drafts[id];
  const issues = issuesMetric(d);
  ['id', 'name', 'definition', 'formula', 'unit', 'owner'].forEach((key) => {
    const el = document.getElementById('e-' + key);
    if (!el) return;
    let html = issues[key] ? `<div class="err">${issues[key]}</div>` : '';
    if (key === 'name' && !issues.name) html += similar(d).map((m) => `<div class="hint">字典里已有相近的条目：${m.name}（${m.id}）。确认不是同一个指标。</div>`).join('');
    el.innerHTML = html;
  });
  const count = Object.keys(issues).length;
  document.getElementById('summary').innerHTML = count ? `<div class="note bad">${count} 处需要修改，见各字段下方。</div>` : '<div class="note good">这份文档是合法的。</div>';
  document.getElementById('save').disabled = count > 0;
  document.getElementById('yaml').innerHTML = yamlMetric(d).map((line) => `<div>${esc(line)}</div>`).join('');
}

const VIEWS = { paid_claims: { name: 'paid_claims（每日批量）', measures: ['paid', 'claim_count'], dims: ['loss_line', 'region', 'payment_kind'], dataset: 'payment_rows' }, paid_stream: { name: 'paid_stream（实时流）', measures: ['paid'], dims: ['loss_line', 'payment_kind'], dataset: 'payment_stream' } };
function techFacts(t) {
  const view = VIEWS[t.view];
  const filter = t.filterValue ? `[payment_kind equals ${t.filterValue}]` : '';
  const definition = t.type === 'ratio' ? `sum(${view.dataset}.paid_amount)${filter} / count(claim_rows) by payment_date` : `sum(${view.dataset}.paid_amount)${filter} by payment_date`;
  const primary = Object.values(IMPLS).find((i) => i.metric === t.metric && i.role === 'primary' && i.id !== t.id);
  const differences = [];
  if (t.role === 'alternative' && primary) {
    if (VIEWS[primary.view].dataset !== view.dataset) differences.push({ logic: false, text: `数据集不同：${view.dataset}，而不是 ${VIEWS[primary.view].dataset}。位置上的差异，交给与主实现的数据检查。` });
    if (filter && !primary.definition.includes(filter)) differences.push({ logic: true, text: `多了一个过滤：赔付类型为${label('payment_kind', t.filterValue)}。这是逻辑上的差异。` });
  }
  const issues = [];
  if (!/^[a-z][a-z0-9_]{1,63}$/.test(t.id)) issues.push('id 由小写字母、数字和下划线组成，以字母开头');
  if (t.type === 'ratio' && !view.measures.includes('claim_count')) issues.push(`视图 ${t.view} 没有赔案件数这个度量，不能配置比率`);
  if (t.role === 'alternative' && !primary) issues.push('这个业务指标还没有主实现；第一个实现应当是主实现');
  if (t.role === 'primary' && primary) issues.push(`这个业务指标已有主实现 ${primary.id}；一个版本只能有一个`);
  if (t.exactness === 'approximate' && !t.tolerance) issues.push('近似的实现需要给出容差');
  if (t.role === 'alternative' && primary && primary.freshness === t.freshness && primary.exactness === t.exactness && primary.view === t.view) issues.push('第二个实现需要一个理由：它的画像（新鲜度、精确性、数据位置）要与主实现有所不同');
  if (differences.some((d) => d.logic) && !(t.deviation || '').trim()) issues.push('与主实现有逻辑上的差异：需要作者用文字说明偏差，才能提交');
  return { definition, differences, issues };
}
function pageEditTech() {
  const t = S.techDraft;
  if (!t) return pageStudio();
  const select = (key, options) => `<select onchange="A.tech('${key}', this.value)">${options.map(([v, n]) => `<option value="${v}" ${String(t[key]) === String(v) ? 'selected' : ''}>${n}</option>`).join('')}</select>`;
  page('studio', `
    <div class="crumb"><a href="#/studio">工作台</a> / 技术指标</div>
    <h1>${IMPLS[t.id] ? '编辑' : '新建'}技术指标</h1>
    <p class="lede">技术指标是一个业务指标的实现：在一个分析视图提供的度量上配置。只能选视图里有的东西，所以写不出一个编译不了的定义。</p>
    <div class="cols"><div>
      <div class="field"><label>id</label><input type="text" value="${esc(t.id)}" oninput="A.tech('id', this.value, true)"></div>
      <div class="cols"><div class="field"><label>实现哪个业务指标</label>${select('metric', Object.values(METRICS).map((m) => [m.id, `${m.name} v${m.version}`]))}</div>
        <div class="field"><label>分析视图</label>${select('view', Object.entries(VIEWS).map(([id, v]) => [id, v.name]))}</div></div>
      <div class="cols"><div class="field"><label>类型</label>${select('type', [['simple', '简单：一个度量'], ['ratio', '比率：两个度量相除']])}</div>
        <div class="field"><label>输入上的过滤（赔付类型）</label>${select('filterValue', [['', '不过滤'], ['INDEMNITY', '只要赔款'], ['EXPENSE', '只要费用']])}</div></div>
      <h3>画像：它与别的实现有什么不同</h3>
      <div class="cols"><div class="field"><label>角色</label>${select('role', [['primary', '主实现'], ['alternative', '备选实现']])}</div>
        <div class="field"><label>新鲜度</label>${select('freshness', [['daily', '每日'], ['intraday', '日内'], ['realtime', '实时']])}</div></div>
      <div class="cols"><div class="field"><label>精确性</label>${select('exactness', [['exact', '精确'], ['approximate', '近似']])}</div>
        <div class="field"><label>容差（近似时）</label>${select('tolerance', [['', '—'], ['0.005', '0.5%'], ['0.02', '2%']])}</div></div>
      <div class="field"><label>偏差说明（与主实现有逻辑差异时必填）</label><textarea rows="2" oninput="A.tech('deviation', this.value, true)">${esc(t.deviation || '')}</textarea></div>
      <button class="btn" id="tsave" onclick="A.saveTech()">校验并放入变更单元</button>
    </div><div id="tside"></div></div>`);
  refreshTech();
}
function refreshTech() {
  const facts = techFacts(S.techDraft);
  document.getElementById('tside').innerHTML = `
    <h3>有效定义 <span class="proto">随配置计算，不由人写</span></h3><div class="defn">${esc(facts.definition)}</div>
    <h3>与主实现的差异</h3>${facts.differences.length ? facts.differences.map((d) => `<div class="note ${d.logic ? 'bad' : ''}">${esc(d.text)}</div>`).join('') : '<p class="muted">没有，或者它就是主实现。</p>'}
    <h3>第 1、2 层校验</h3>${facts.issues.length ? facts.issues.map((i) => `<div class="note bad">${esc(i)}</div>`).join('') : '<div class="note good">可以提交。提交后还需要在引擎上运行数据检查。</div>'}`;
  document.getElementById('tsave').disabled = facts.issues.length > 0;
}

function pageChange(id, tab) {
  const cu = cuOf(id);
  if (!cu) return pageStudio();
  const mine = cu.by === S.user;
  const at = STEPS.findIndex(([state]) => state === cu.state);
  const steps = `<div class="steps">${STEPS.map(([state, name], i) => `<span class="${i < at ? 'done' : i === at ? 'now' : ''}">${name}</span>`).join('')}</div>`;
  const actions = [];
  if (mine && cu.state === 'draft') actions.push(`<button class="btn" onclick="A.validate('${id}')">校验</button>`);
  if (mine && cu.state === 'validated') actions.push(`<button class="btn" onclick="A.move('${id}','review','提交评审')">提交评审</button>`);
  if (mine && ['draft', 'validated'].includes(cu.state)) actions.push(`<a class="btn ghost" href="#" onclick="A.openDraft('${id}');return false">打开表单</a>`);
  if (has('engineer') && cu.kind === 'impl' && !cu.checks) actions.push(`<button class="btn ghost" onclick="A.runChecks('${id}')">运行数据检查</button>`);
  if (has('approver') && !mine && cu.state === 'review') actions.push(`<button class="btn" onclick="A.move('${id}','approved','批准')">批准</button><button class="btn ghost" onclick="A.move('${id}','draft','要求修改')">要求修改</button>`);
  let body = '';
  const impl = cu.kind === 'impl' ? IMPLS[cu.target] : null;
  if (tab === 'overview') {
    body = `<div class="cols"><div class="sheet"><dl><dt>为了什么</dt><dd>${esc(cu.why)}</dd><dt>作者</dt><dd>${PEOPLE[cu.by].name}（${PEOPLE[cu.by].title}）</dd>
      <dt>涉及资产</dt><dd class="mono">${cu.kind === 'impl' ? 'technical-metrics/' : 'metrics/'}${cu.target}</dd></dl></div>
      <div>${cu.state === 'review' && mine ? '<div class="note">已提交。作者不能批准自己的变更，等发布审批人处理。</div>' : ''}
      ${cu.state === 'review' && !has('approver') && !mine ? '<div class="note">评审中。只有发布审批人可以批准。</div>' : ''}
      ${cu.state === 'approved' ? '<div class="note good">已批准。它会进入下一次发布；发布在“发布”工作区进行。</div>' : ''}
      ${cu.state === 'released' ? '<div class="note good">已发布。</div>' : ''}
      <div class="row">${actions.join('')}</div></div></div>`;
  } else if (tab === 'diff') {
    if (impl) {
      const lines = [`id: ${impl.id}`, 'version: 1', `implements: { metric: ${impl.metric}, version: 1 }`, `view: ${impl.view}`, 'type: simple', 'input: paid', 'agg_time_dimension: paid_at',
        `profile: { grain: detail, freshness: ${impl.freshness}, exactness: ${impl.exactness}, tolerance: ${impl.tolerance}, role: ${impl.role} }`,
        `coverage: { from: ${impl.from}-01, scope: { loss_line: [${impl.scope.loss_line.join(', ')}] } }`, `priority: ${impl.priority}`, `deviation: ${impl.deviation}`];
      body = `<div class="note"><b>用文字说：</b>为「${METRICS[impl.metric].name}」新增一个备选实现 <span class="mono">${impl.id}</span>：数据来自实时流，近似，只覆盖车险和财产险、2026 年起。主实现不变。</div>
        <div class="diff">${lines.map((l) => `<div class="add">+ ${esc(l)}</div>`).join('')}</div>`;
    } else {
      const before = yamlMetric(METRICS[cu.target] || {});
      const after = yamlMetric(S.drafts[cu.target]);
      body = `<div class="note"><b>用文字说：</b>${METRICS[cu.target] ? '只改了定义的文字；公式、单位和实现都不变。' : '新增一条业务指标字典条目。'}</div>
        <div class="diff">${after.map((line, i) => (METRICS[cu.target] && before[i] === line ? `<div>  ${esc(line)}</div>` : `${METRICS[cu.target] && before[i] ? `<div class="del">- ${esc(before[i])}</div>` : ''}<div class="add">+ ${esc(line)}</div>`)).join('')}</div>`;
    }
  } else if (tab === 'impact') {
    const metric = impl ? impl.metric : cu.target;
    const groups = S.grants.filter((g) => g.metrics === '*' || g.metrics.includes(metric)).map((g) => g.to);
    body = `<table><tr><th>受影响的</th><th>是什么</th><th>会怎样</th></tr>
      <tr><td>业务指标</td><td>${(METRICS[metric] || S.drafts[metric]).name}</td><td>${impl ? '多一个实现；要求“实时”的查询从此有了回答者' : '定义文字改变，版本加一；它的技术指标会被标记为需要复审'}</td></tr>
      ${impl ? `<tr><td>主实现</td><td class="mono">m_paid</td><td>不变；仍是默认回答者</td></tr><tr><td>数据检查</td><td>与主实现对账</td><td>需要通过，才能在要求检查的业务线上发布</td></tr>` : `<tr><td>技术指标</td><td class="mono">${implsOf(metric).map((i) => i.id).join('、') || '—'}</td><td>需要确认仍然符合新的定义</td></tr>`}
      <tr><td>被授予的人</td><td>${groups.join('、') || '—'}</td><td>${impl ? '范围按区域限定的人用不了新实现：它的视图没有区域字段' : '看到新的定义文字'}</td></tr></table>`;
  } else if (tab === 'checks') {
    body = cu.kind !== 'impl' ? '<div class="note">这个变更只涉及文字，不需要在引擎上检查数据。</div>'
      : cu.checks ? `<div class="kpi"><div><b>${cu.checks.passed}</b><span>通过</span></div><div><b>${cu.checks.failed}</b><span>失败</span></div><div><b>${cu.checks.notRun}</b><span>未运行</span></div><div><b style="font-size:15px;line-height:34px">${cu.checks.at}</b><span>针对当前这批资产</span></div></div>
        <table style="margin-top:14px"><tr><th>检查</th><th>问什么</th><th>结果</th></tr>
        <tr><td>试运行</td><td>每个技术指标按月取一行</td><td><span class="tag green">通过</span></td></tr>
        <tr><td>粒度</td><td>payment_stream 的粒度键是否唯一</td><td><span class="tag green">通过</span></td></tr>
        <tr><td>与主实现对账</td><td>m_paid_fast 与 m_paid 逐月比较，容差 2%</td><td><span class="tag green">通过</span>：2026-01 至 2026-08 每月一致</td></tr></table>
        <p class="muted">“未运行”从不算作通过。报告用摘要绑定资产：资产一改，这份报告就失效。</p>`
        : '<div class="note bad">还没有针对这批资产的数据检查报告。在要求检查的业务线上，没有它就不能发布。</div>' + (has('engineer') ? `<button class="btn" onclick="A.runChecks('${id}')">运行数据检查</button>` : '<p class="muted">数据工程师可以运行。</p>');
  } else {
    body = (cu.talk.length ? cu.talk.map((t) => `<div class="sheet" style="margin-bottom:10px"><b>${t.by}</b><p style="margin:4px 0 0">${esc(t.text)}</p></div>`).join('') : '<p class="muted">还没有讨论。</p>')
      + `<div class="field"><textarea id="say" rows="2" placeholder="写一条意见"></textarea></div><button class="btn ghost" onclick="A.say('${id}')">发表</button>`;
  }
  page('studio', `
    <div class="crumb"><a href="#/studio">工作台</a> / ${cu.id}</div>
    <div class="spread"><div><h1>${esc(cu.title)}</h1><div class="mono muted">${cu.id}</div></div>${seal(cu.state)}</div>
    ${steps}
    ${tabs('#/change/' + id, tab, [['overview', '概览'], ['diff', '差异'], ['impact', '影响'], ['checks', '数据检查'], ['talk', `讨论（${cu.talk.length}）`]])}
    ${body}`);
}

// ---------------------------------------------------------------- Releases

function pageReleases() {
  const waiting = S.changes.filter((c) => c.state === 'review');
  const ready = S.changes.filter((c) => c.state === 'approved');
  const blocked = ready.filter((c) => c.kind === 'impl' && !c.checks);
  const can = has('approver');
  page('releases', `
    <h1>发布</h1>
    <p class="lede">发布把已批准的变更做成一个版本。发布不等于生效：让一个版本生效是单独的一步，回滚就是让更早的版本生效。什么都不会被删除。</p>
    <h2>待评审</h2>${waiting.length ? `<table>${waiting.map((c) => `<tr class="link" onclick="location.hash='#/change/${c.id}/diff'"><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b></td><td>${PEOPLE[c.by].name}</td><td>${seal(c.state)}</td></tr>`).join('')}</table>` : '<p class="muted">没有等待评审的变更。</p>'}
    <h2>下一次发布</h2>${ready.length ? `<table>${ready.map((c) => `<tr><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b></td><td>${c.kind === 'impl' ? (c.checks ? `<span class="tag green">数据检查 ${c.checks.passed} 项通过</span>` : '<span class="tag red">缺数据检查报告</span>') : '<span class="muted">不涉及数据</span>'}</td></tr>`).join('')}</table>
      ${blocked.length ? `<div class="note bad">这条业务线要求数据检查。${blocked.map((c) => c.id).join('、')} 还没有针对当前资产的报告，所以不能发布。</div>` : ''}
      <button class="btn" style="margin-top:10px" ${can && !blocked.length ? '' : 'disabled'} onclick="A.release()">发布为新版本</button>${can ? '' : ' <span class="muted">只有发布审批人可以发布。</span>'}` : '<p class="muted">没有已批准、等待发布的变更。</p>'}
    <h2>版本</h2><table><tr><th>版本</th><th>发布</th><th>内容</th><th>数据检查</th><th></th></tr>
      ${S.versions.slice().reverse().map((v) => `<tr><td><b style="font:700 17px var(--serif)">${v.v}</b></td><td>${v.at}<br><span class="muted">${v.by}</span></td><td>${esc(v.note)}</td><td>${v.checks}</td>
        <td>${v.v === S.effective ? '<span class="seal">生效中</span>' : can ? `<button class="btn ghost" onclick="A.effect('${v.v}')">${v.v < S.effective ? '回滚到此版本' : '使生效'}</button>` : ''}</td></tr>`).join('')}</table>`);
}

// ---------------------------------------------------------------- Access

function pageAccess(tab) {
  let body = '';
  if (tab === 'grants') {
    const groups = [...new Set(Object.values(PEOPLE).map((p) => p.group))];
    body = `<table><tr><th>对象</th><th>指标</th><th>行范围</th><th>有效至</th><th>理由</th><th></th></tr>
      ${S.grants.map((g) => `<tr><td><b>${g.to}</b></td><td>${g.metrics === '*' ? '业务线的全部指标' : g.metrics.map((m) => METRICS[m].name).join('、')}</td>
        <td>${Object.keys(g.scope).length ? esc(scopeWords(g.scope)) : '<span class="muted">全部行</span>'}</td><td class="mono">${g.until}</td><td>${esc(g.why)}</td>
        <td><button class="btn ghost" onclick="A.revoke('${g.id}')">撤销</button></td></tr>`).join('')}</table>
      <h2>新的授权</h2><div class="cols"><div class="sheet">
        <div class="field"><label>授予谁（组来自身份提供方）</label><select id="g-to">${groups.map((g) => `<option>${g}</option>`).join('')}</select></div>
        <div class="field"><label>哪些指标</label><div class="checks">${Object.values(METRICS).map((m) => `<label><input type="checkbox" class="g-metric" value="${m.id}"> ${m.name}</label>`).join('')}</div></div>
        ${['region', 'loss_line'].map((d) => `<div class="field"><label>行范围：${DIMS[d].name}（不选即不限）</label><div class="checks">${Object.entries(DIMS[d].values).map(([v, n]) => `<label><input type="checkbox" class="g-scope" data-dim="${d}" value="${v}"> ${n}</label>`).join('')}</div></div>`).join('')}
        <div class="field"><label>理由（记入审计）</label><input type="text" id="g-why"></div>
        <button class="btn" onclick="A.grant()">授予</button></div>
        <div><div class="note">范围用维度和取值来说，不用表和列。这样它对每个实现、每个引擎都成立。</div>
        <div class="note">一个指标的某个实现如果没有范围所用维度的字段，它就不会被用来回答这个人；没有任何实现可用时，查询被拒绝，而不是给出没被限定的数字。</div>
        <p class="muted">授予之前，可以先“以他人身份查看”，确认对方到底会看到什么。</p></div></div>`;
  } else if (tab === 'viewas') {
    body = `<p class="lede">以某个人的身份打开“指标”。一切按他的授权计算；每个页面都有横幅说明，每次查看都记入审计。</p>
      <table><tr><th>人</th><th>组</th><th>可见指标与范围</th><th></th></tr>${Object.entries(PEOPLE).filter(([id]) => id !== S.user).map(([id, p]) => {
        const lines = metricsIn().map((m) => [m, scopesOf(p, m.id)]).filter(([, s]) => s !== undefined).map(([m, s]) => `${m.name}：${esc(scopeText(s))}`);
        return `<tr><td><b>${p.name}</b><br><span class="muted">${p.title}</span></td><td>${p.group}</td><td>${lines.join('<br>') || '<span class="muted">无</span>'}</td><td><button class="btn ghost" onclick="A.viewAs('${id}')">以此身份查看</button></td></tr>`;
      }).join('')}</table>`;
  } else {
    body = `<table><tr><th>时间</th><th>谁</th><th>做了什么</th><th>理由</th></tr>${S.audit.slice().reverse().map((a) => `<tr><td class="mono">${a.at}</td><td>${a.who}</td><td>${esc(a.what)}</td><td>${esc(a.why || '')}</td></tr>`).join('')}</table>`;
  }
  page('access', `<h1>访问</h1><p class="lede">人从组织的身份提供方登录；在这里决定的是：谁可以询问哪些指标、看到哪些行。</p>
    ${tabs('#/access', tab, [['grants', '授权'], ['viewas', '以他人身份查看'], ['audit', '审计']])}${body}`);
}

// ---------------------------------------------------------------- Operations

function pageOps() {
  const refused = S.execs.filter((e) => e.outcome.startsWith('refused'));
  const counts = {};
  refused.forEach((e) => { counts[e.outcome] = (counts[e.outcome] || 0) + 1; });
  page('ops', `<h1>运维</h1><p class="lede">服务是否健康，调用怎么结束的。最常见的拒绝，就是产品该改进的地方。</p>
    <div class="kpi"><div><b>3 / 3</b><span>指标服务副本</span></div><div><b>${S.effective}</b><span>生效版本</span></div><div><b>0 / 8</b><span>正在计算 / 上限</span></div><div><b>${S.execs.length}</b><span>今日调用</span></div></div>
    <h2>执行</h2><table><tr><th>时间</th><th>谁</th><th>指标</th><th>实现</th><th>结果</th></tr>
      ${S.execs.slice().reverse().map((e) => `<tr><td class="mono">${e.at}</td><td>${e.who}</td><td>${METRICS[e.metric].name}</td><td class="mono">${e.impl}</td><td>${e.outcome === 'ok' ? '<span class="tag green">ok</span>' : `<span class="tag red">${esc(e.outcome)}</span>`}</td></tr>`).join('')}</table>
    <h2>拒绝，按原因</h2>${Object.keys(counts).length ? `<table>${Object.entries(counts).map(([k, n]) => `<tr><td>${esc(k)}</td><td class="num">${n}</td></tr>`).join('')}</table>` : '<p class="muted">没有。</p>'}
    <p class="muted">运维人员看得到调用如何结束，看不到任何指标的数字。</p>`);
}

// ---------------------------------------------------------------- actions

const A = {
  signIn(id) { S.user = id; S.viewAs = null; S.ex = null; location.hash = WORKSPACES.find((w) => w.roles.some(has)).home; route(); },
  viewAs(id) { S.viewAs = id; S.ex = null; S.audit.push({ at: '今天 ' + now().slice(0, 5), who: me().name, what: `以「${PEOPLE[id].name}」的身份查看指标`, why: '核对授权' }); location.hash = '#/metrics'; route(); },
  stopViewAs() { S.viewAs = null; S.ex = null; location.hash = '#/access/viewas'; route(); },
  exDim(dim, on) { const q = S.ex.q; q.dims = on ? [...q.dims, dim] : q.dims.filter((d) => d !== dim); S.ex.result = null; route(); },
  exSet(key, value) { const q = S.ex.q; q[key] = value; if (key === 'from' && value && (!q.to || q.to < value)) q.to = MONTHS[MONTHS.length - 1]; if (key === 'from' && !value) { q.to = ''; } if (key === 'to' && value && !q.from) q.from = MONTHS[0]; S.ex.result = null; route(); },
  exFilter(dim, value, on) { const f = S.ex.q.filters; f[dim] = on ? [...(f[dim] || []), value] : (f[dim] || []).filter((v) => v !== value); S.ex.result = null; route(); },
  run() {
    const planned = plan(S.ex.metric, S.ex.q, viewer());
    if (!planned.chosen) return;
    S.ex.result = { rows: compute(planned.chosen, S.ex.q, planned.scopes), impl: planned.chosen, considered: planned.considered, scopes: planned.scopes, at: now() };
    S.execs.push({ at: now(), who: viewer().name + (S.viewAs ? `（由 ${me().name} 查看）` : ''), metric: S.ex.metric, impl: planned.chosen.id, outcome: 'ok' });
    route();
  },
  basis() { drawerBasis(); },
  closeDrawer() { document.getElementById('drawer').innerHTML = ''; },
  draft(id, key, value) { S.drafts[id][key] = value; refreshMetric(id); },
  newMetric() {
    const id = 'new_metric';
    S.drafts[id] = { id, version: 1, name: '', definition: '', formula: '', unit: '', precision: 0, owner: me().name, synonyms: [] };
    if (!S.changes.some((c) => c.target === id)) S.changes.push({ id: 'CU-' + S.nextCu++, title: '新增一个业务指标', by: S.user, state: 'draft', kind: 'text', target: id, why: '（在这里写为什么需要它）', checks: null, talk: [] });
    location.hash = '#/edit/metric/' + id;
  },
  editMetric(id) {
    if (!S.drafts[id]) S.drafts[id] = Object.assign({}, METRICS[id]);
    if (!S.changes.some((c) => c.target === id && c.kind === 'text')) S.changes.push({ id: 'CU-' + S.nextCu++, title: `修订「${METRICS[id].name}」`, by: S.user, state: 'draft', kind: 'text', target: id, why: '（在这里写为什么要改）', checks: null, talk: [] });
    location.hash = '#/edit/metric/' + id;
  },
  openDraft(cuId) { const cu = cuOf(cuId); if (cu.kind === 'text') location.hash = '#/edit/metric/' + cu.target; else A.editTech(cu.target); },
  validate(cuId) {
    const cu = cuOf(cuId);
    if (cu.kind === 'text' && Object.keys(issuesMetric(S.drafts[cu.target])).length) { toast('还有没通过校验的字段'); location.hash = '#/edit/metric/' + cu.target; return; }
    cu.state = 'validated'; toast('第 1、2 层校验通过，已保存');
    location.hash = `#/change/${cuId}/overview`; route();
  },
  move(cuId, state, verb) { const cu = cuOf(cuId); cu.state = state; cu.talk.push({ by: me().name, text: verb + '。' }); toast(verb); route(); },
  say(cuId) { const el = document.getElementById('say'); if (el.value.trim()) { cuOf(cuId).talk.push({ by: me().name, text: el.value.trim() }); route(); } },
  runChecks(cuId) { toast('正在引擎上运行数据检查…'); setTimeout(() => { cuOf(cuId).checks = { at: '今天 ' + now().slice(0, 5), passed: 19, failed: 0, notRun: 0 }; toast('19 项通过，0 项失败，0 项未运行'); route(); }, 900); },
  newTech() { S.techDraft = { id: 'm_new', metric: 'paid_losses', view: 'paid_stream', type: 'simple', filterValue: '', role: 'alternative', freshness: 'realtime', exactness: 'approximate', tolerance: '', deviation: '' }; location.hash = '#/edit/tech'; },
  editTech(id) { const i = IMPLS[id]; S.techDraft = { id, metric: i.metric, view: i.view, type: i.kind === 'ratio' ? 'ratio' : 'simple', filterValue: i.kind === 'ratio' ? 'INDEMNITY' : '', role: i.role, freshness: i.freshness, exactness: i.exactness, tolerance: i.tolerance || '', deviation: i.deviation || '' }; location.hash = '#/edit/tech'; route(); },
  tech(key, value, typing) { S.techDraft[key] = value; if (typing) refreshTech(); else route(); },
  saveTech() { toast('已放入变更单元的草稿'); location.hash = '#/studio'; },
  release() {
    const ready = S.changes.filter((c) => c.state === 'approved');
    const last = S.versions[S.versions.length - 1].v;
    const [year, month] = last.split('-').map(Number);
    const v = month === 12 ? `${year + 1}-01` : `${year}-${String(month + 1).padStart(2, '0')}`;
    ready.forEach((c) => {
      c.state = 'released';
      if (c.kind === 'impl') IMPLS[c.target].since = v;
      else { const d = S.drafts[c.target]; METRICS[c.target] = Object.assign({}, d, { version: METRICS[c.target] ? METRICS[c.target].version + 1 : 1 }); delete S.drafts[c.target]; }
    });
    S.versions.push({ v, at: '今天', by: me().name, note: ready.map((c) => c.title).join('；'), checks: ready.some((c) => c.checks) ? '19 项通过' : '不涉及数据', cu: ready.map((c) => c.id).join(' ') });
    S.audit.push({ at: '今天 ' + now().slice(0, 5), who: me().name, what: `发布版本 ${v}`, why: ready.map((c) => c.id).join('、') });
    toast(`已发布版本 ${v}。它还没有生效。`); route();
  },
  effect(v) { const back = v < S.effective; S.effective = v; S.ex = null; S.audit.push({ at: '今天 ' + now().slice(0, 5), who: me().name, what: `${back ? '回滚：' : ''}使版本 ${v} 生效`, why: back ? '回滚' : '发布' }); toast(`版本 ${v} 现在生效`); route(); },
  grant() {
    const metrics = [...document.querySelectorAll('.g-metric:checked')].map((el) => el.value);
    const why = document.getElementById('g-why').value.trim();
    if (!metrics.length || !why) return toast('至少选一个指标，并写明理由');
    const scope = {};
    document.querySelectorAll('.g-scope:checked').forEach((el) => { (scope[el.dataset.dim] = scope[el.dataset.dim] || []).push(el.value); });
    const to = document.getElementById('g-to').value;
    S.grants.push({ id: 'G-' + (S.grants.length + 5), to, metrics, scope, until: '2027-12-31', by: me().name, why });
    S.audit.push({ at: '今天 ' + now().slice(0, 5), who: me().name, what: `授予「${to}」${metrics.map((m) => METRICS[m].name).join('、')}，范围：${Object.keys(scope).length ? scopeWords(scope) : '全部行'}`, why });
    toast('已授予，已记入审计'); route();
  },
  revoke(id) { const g = S.grants.find((x) => x.id === id); S.grants = S.grants.filter((x) => x.id !== id); S.audit.push({ at: '今天 ' + now().slice(0, 5), who: me().name, what: `撤销对「${g.to}」的授权 ${id}`, why: '撤销立即生效' }); toast('已撤销'); route(); },
};

// ---------------------------------------------------------------- routes

function route() {
  A.closeDrawer();
  const parts = (location.hash || '').replace(/^#\//, '').split('/');
  const allowed = (id) => (S.viewAs ? id === 'metrics' : WORKSPACES.find((w) => w.id === id).roles.some(has));
  const go = { metrics: 'metrics', metric: 'metrics', explore: 'metrics', studio: 'studio', assets: 'studio', edit: 'studio', change: 'studio', releases: 'releases', access: 'access', ops: 'ops' }[parts[0]];
  if (!go || !allowed(go)) { location.hash = (S.viewAs ? WORKSPACES[0] : WORKSPACES.find((w) => w.roles.some(has))).home; return; }
  switch (parts[0]) {
    case 'metrics': return pageCatalogue();
    case 'metric': return pageMetric(parts[1], parts[2] || 'definition');
    case 'explore': return pageExplore(parts[1]);
    case 'studio': return pageStudio();
    case 'assets': return pageAssets(parts[1]);
    case 'edit': return parts[1] === 'metric' ? pageEditMetric(parts[2]) : pageEditTech();
    case 'change': return pageChange(parts[1], parts[2] || 'overview');
    case 'releases': return pageReleases();
    case 'access': return pageAccess(parts[1] || 'grants');
    default: return pageOps();
  }
}
window.addEventListener('hashchange', route);
if (!PEOPLE[S.user]) S.user = 'lin';
route();
