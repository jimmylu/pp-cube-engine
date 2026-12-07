'use strict';
// State and the rules every page shares. Nothing here draws a page.

// ---------------------------------------------------------------- state

const S = {
  user: new URLSearchParams(location.search).get('user') || 'lin',
  viewAs: null,
  effective: '2026-12',
  versions: [
    { v: '2026-11', at: '2026-11-03', by: '顾衡', approved: 'CU-3、CU-5：顾衡', note: '首次发布：四个数据集、视图 paid_claims、已付赔款、案均赔款', checks: '14 项通过', cu: 'CU-3 CU-5' },
    { v: '2026-12', at: '2026-12-01', by: '顾衡', approved: 'CU-9：顾衡', note: '新增年累计已付赔款', checks: '17 项通过', cu: 'CU-9' },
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
      talk: [{ by: '沈拓', text: '数据集和视图由助手根据表结构起草，我逐项确认过；技术指标是我配置的。与主实现按月对账一致。' }],
    },
    {
      id: 'CU-13', title: '修订「案均赔款」的定义文字', by: 'zhoulan', state: 'draft', origin: 'person',
      why: '原定义没有说明“赔案”是指有赔款支付的赔案。',
      assets: [{ kind: 'metric', id: 'indemnity_severity', op: 'edit' }], checks: null, questions: [], talk: [],
    },
  ],
  drafts: {},
  runs: [],
  execs: [
    { no: 'E-1041', at: '09:02:11', who: '林珂', metric: 'paid_losses', impl: 'm_paid', outcome: 'ok' },
    { no: 'E-1042', at: '09:02:40', who: '林珂', metric: 'paid_year_to_date', impl: '—', outcome: 'refused: 未被授予' },
    { no: 'E-1043', at: '09:15:03', who: '理赔看板服务（代 林珂）', metric: 'indemnity_severity', impl: 'm_indemnity_severity', outcome: 'ok' },
  ],
  recents: [],
  asst: { open: false, mode: 'agent', thread: [] },
  gen: {},
  // The model behind the assistant is the deployer's to configure; the product names none.
  model: { name: 'authoring-model', version: '2026-11' },
  ex: null, nextCu: 14, nextExec: 1044,
};

// ---------------------------------------------------------------- helpers

const esc = (text) => String(text == null ? '' : text).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const clone = (value) => JSON.parse(JSON.stringify(value));
const me = () => PEOPLE[S.user];
const viewer = () => PEOPLE[S.viewAs || S.user];
const has = (...roles) => roles.some((role) => me().roles.includes(role));
const fmt = (value, metric) => (value == null ? '—' : Number(value).toLocaleString('zh-CN', { maximumFractionDigits: metric ? metric.precision : 0 }));
const label = (dim, value) => (DIMS[dim] && DIMS[dim].values[value]) || value;
const dimName = (id) => (id === TIME.id ? TIME.name : DIMS[id] ? DIMS[id].name : id);
const now = () => new Date().toTimeString().slice(0, 8);
const today = () => '今天 ' + now().slice(0, 5);
const hash12 = (text) => { let h = 2166136261; for (const c of text) { h ^= c.charCodeAt(0); h = Math.imul(h, 16777619); } return (h >>> 0).toString(16).padStart(8, '0') + (Math.imul(h, 31) >>> 0).toString(16).padStart(8, '0').slice(0, 4); };
const log = (what, why) => S.audit.push({ at: today(), who: me().name, what, why });
const released = (asset, version) => asset.since && asset.since <= (version || S.effective);
/** The implementations of a metric in a release, in the order they are tried. */
function implsOf(metric, version) {
  return Object.values(IMPLS).filter((impl) => impl.metric === metric && released(impl, version))
    .sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));
}
const metricsIn = (version) => Object.values(METRICS).filter((metric) => implsOf(metric.id, version).length);
/** An asset as it is now: the draft if there is one, else the released one. */
const assetNow = (kind, id) => (S.drafts[kind + '/' + id] ? S.drafts[kind + '/' + id].data : KINDS[kind].all()[id]);
const datasetNow = (id) => assetNow('dataset', id);
const viewNow = (id) => assetNow('view', id);
const col = (dataset, name) => ((TABLES[dataset.table] || { cols: [] }).cols.find((c) => c.n === name));
const numeric = (c) => c && /decimal|double|int/.test(c.t);

/** The members a view offers: its measures, and its fields with the dimension each stands for. */
function viewMembers(view) {
  const measures = []; const fields = [];
  for (const p of view.paths) {
    const dataset = datasetNow(p.path[p.path.length - 1]);
    if (!dataset) continue;
    p.measures.forEach((name) => measures.push({ name, dataset: dataset.id }));
    p.fields.forEach((name) => { const f = dataset.fields.find((x) => x.name === name); fields.push({ name, dataset: dataset.id, dim: f ? f.dim : '', path: p.path.join(' → ') }); });
  }
  return { measures, fields };
}
/** Every path from a root dataset along declared joins. */
function pathsFrom(root) {
  const out = [];
  const walk = (path) => { out.push(path); const d = datasetNow(path[path.length - 1]); (d ? d.joins : []).forEach((j) => { if (!path.includes(j.to) && datasetNow(j.to)) walk([...path, j.to]); }); };
  if (datasetNow(root)) walk([root]);
  return out;
}

// ---------------------------------------------------------------- access

/** What a person may see of a metric: undefined, not granted; null, every row; else the scopes, any of which admits a row. */
function scopesOf(person, metric) {
  const grants = S.grants.filter((g) => !g.pending && (g.to === person.group || g.to === person.name) && (g.metrics === '*' || g.metrics.includes(metric)));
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
  if (person.agent) return '读已发布资产和结构，不读数据';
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
  return { refusal: { code: 'NO_IMPLEMENTATION', text: '没有实现能回答这个查询。' }, considered, scopes };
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
const wrote = (draft, field) => { draft.prov[field] = { by: me().agent ? 'agent' : me().name }; };
/** What the assistant wrote: which model, and how sure it was. A person's name is added when they confirm it. */
const byAssistant = (more) => Object.assign({ by: 'agent', model: `${S.model.name} ${S.model.version}` }, more);
/** What can be confirmed together: only what the assistant was sure of. The rest is read one by one. */
const sure = (p) => p.conf === '高';
/** How much of a draft an agent wrote, and how much of that a person has looked at. */
function provSummary(draft) {
  const all = Object.values(draft.prov);
  const agent = all.filter((p) => p.by === 'agent');
  return { people: all.length - agent.length, agent: agent.length, unconfirmed: agent.filter((p) => !p.confirmed).length };
}
const changeOf = (kind, id) => S.changes.find((c) => c.assets.some((a) => a.kind === kind && a.id === id) && c.state !== 'released');

// ---------------------------------------------------------------- what validation finds, the text, and what is generated

const ISSUES = {}; // { tier, field, text, hint }
const TEXT = {}; // the text of an asset, as it is stored, reviewed and released
const PROJECT = {}; // what is generated for the kernel
const DATA_VALUES = { loss_line: ['MOTOR', 'PROPERTY', 'LIABILITY'], region: ['East', 'North'], payment_kind: ['INDEMNITY', 'EXPENSE'] };
const ID_RE = /^[a-z][a-z0-9_]{1,63}$/;
const idIssue = (d, out) => { if (!ID_RE.test(d.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' }); };
const descLine = (d) => (d.desc ? [`description: ${d.desc}`] : []);

ISSUES.dimension = (d) => {
  const out = []; idIssue(d, out);
  if (!(d.name || '').trim()) out.push({ tier: 1, field: '名称', text: '需要一个名称' });
  if (d.type === 'categorical' && !Object.keys(d.values).length && !d.master) out.push({ tier: 1, field: '取值', text: '分类维度要么列出取值，要么指明取值在哪里治理' });
  (DATA_VALUES[d.id] || []).filter((v) => !d.master && !(v in d.values)).forEach((v) => out.push({ tier: 3, field: '取值', text: `数据里出现了没有列出的取值 ${v}：取值完整性检查会失败` }));
  return out;
};
TEXT.dimension = (d) => [`id: ${d.id}`, 'version: 1', `name: ${d.name}`, ...descLine(d), `type: ${d.type}`, 'data_type: string', ...(d.master ? [`master_data: ${d.master}`] : ['values:', ...Object.entries(d.values).map(([v, n]) => `  - { value: ${v}, label: ${n} }`)])];

ISSUES.dataset = (d) => {
  const out = []; const table = TABLES[d.table]; idIssue(d, out);
  if (!table) out.push({ tier: 1, field: '表', text: '需要选一张表' });
  if (!d.grain.length) out.push({ tier: 1, field: '粒度', text: '需要说明哪些列唯一标识一行' });
  const g = d.grain.length === 1 && col(d, d.grain[0]);
  if (g && table && g.distinct < table.rows) out.push({ tier: 3, field: '粒度', text: `${g.n} 在 ${table.rows.toLocaleString()} 行里只有 ${g.distinct.toLocaleString()} 个不同取值：“粒度”数据检查会失败` });
  const names = d.fields.map((f) => f.name);
  names.filter((n, i) => names.indexOf(n) !== i).forEach((n) => out.push({ tier: 1, field: '字段', text: `字段名 ${n} 重复` }));
  d.fields.filter((f) => (col(d, f.col) || {}).sensitive).forEach((f) => out.push({ tier: 2, field: '字段 ' + f.name, text: '取自敏感列，不能成为字段' }));
  const dims = d.fields.map((f) => f.dim).filter(Boolean);
  [...new Set(dims.filter((x, i) => dims.indexOf(x) !== i))].forEach((x) => out.push({ tier: 2, field: '字段', text: `两个字段都代表维度「${dimName(x)}」：一个数据集里一个维度只能有一个字段` }));
  d.fields.filter((f) => f.dim && f.dim !== TIME.id && !DIMS[f.dim]).forEach((f) => out.push({ tier: 2, field: '字段 ' + f.name, text: `维度 ${f.dim} 不存在` }));
  if (d.timeField && !d.fields.some((f) => f.name === d.timeField && f.type === 'time')) out.push({ tier: 1, field: '时间字段', text: '要是一个时间类型的字段' });
  d.measures.forEach((m) => { if (!ID_RE.test(m.name)) out.push({ tier: 1, field: '度量', text: `度量名 ${m.name || '（空）'} 不合法` }); if (['sum', 'min', 'max'].includes(m.agg) && !numeric(col(d, m.col))) out.push({ tier: 1, field: '度量 ' + m.name, text: `${m.agg} 需要一个数值列，${m.col || '（未选）'} 不是` }); });
  d.joins.forEach((j) => { if (!datasetNow(j.to)) out.push({ tier: 2, field: '关联', text: `数据集 ${j.to} 不存在` }); if (!col(d, j.key)) out.push({ tier: 1, field: '关联', text: `本表没有列 ${j.key}` }); });
  if (d.timeRequired && !d.timeField) out.push({ tier: 1, field: '查询限制', text: '要求时间范围，但没有时间字段' });
  return out;
};
TEXT.dataset = (d) => [`id: ${d.id}`, `version: ${d.version || 1}`, `name: ${d.name}`, ...descLine(d), `data_source: ${(TABLES[d.table] || {}).source || ''}`, `table: ${d.table}`, `grain: [${d.grain.join(', ')}]`,
  'fields:', ...d.fields.map((f) => `  - { name: ${f.name}, ${f.col !== f.name ? `expr: "{CUBE}.${f.col}", ` : ''}type: ${f.type}${f.dim ? `, dimension: ${f.dim}` : ''}${f.desc ? `, description: ${f.desc}` : ''} }`),
  ...(d.measures.length ? ['measures:', ...d.measures.map((m) => `  - { name: ${m.name}, agg: ${m.agg}${m.agg === 'count' ? '' : `, field: ${m.col}`}, additive: ${m.additive} }`)] : []),
  ...(d.joins.length ? ['joins:', ...d.joins.map((j) => `  - { to: ${j.to}, on: ${j.key}, relationship: ${j.card} }`)] : []),
  ...(d.mandatory.length ? ['mandatory_filters:', ...d.mandatory.map((m) => `  - { member: ${m.col}, operator: equals, values: [${m.value}] }`)] : []),
  ...(d.timeRequired ? ['limits: { time_range_required: true }'] : [])];
PROJECT.dataset = (d) => ['cubes:', `- name: ${d.id}`, '  public: false', `  data_source: ${(TABLES[d.table] || {}).source || ''}`, `  sql_table: ${d.table}`,
  ...d.mandatory.map((m) => `  # mandatory filter ${m.col} = '${m.value}' is written into this cube by the projection`),
  '  dimensions:', ...d.grain.map((g) => `  - { name: ${g}, sql: "{CUBE}.${g}", type: string, primary_key: true }`),
  ...d.fields.map((f) => `  - { name: ${f.name}, sql: "{CUBE}.${f.col}", type: ${f.type} }`),
  ...(d.measures.length ? ['  measures:', ...d.measures.map((m) => `  - { name: ${m.name}, type: ${m.agg}${m.agg === 'count' ? '' : `, sql: "{CUBE}.${m.col}"`} }`)] : []),
  ...(d.joins.length ? ['  joins:', ...d.joins.map((j) => `  - { name: ${j.to}, relationship: ${j.card}, sql: "{CUBE}.${j.key} = {${j.to}}.${(datasetNow(j.to) || { grain: ['?'] }).grain[0]}" }`)] : [])];

ISSUES.view = (v) => {
  const out = []; const members = viewMembers(v); idIssue(v, out);
  if (!datasetNow(v.root)) out.push({ tier: 2, field: '根数据集', text: '需要选一个存在的数据集' });
  if (!members.measures.length) out.push({ tier: 1, field: '取用', text: '一个度量都没有取用：这个视图上配置不出任何技术指标' });
  const dims = members.fields.map((f) => f.dim).filter(Boolean);
  [...new Set(dims.filter((x, i) => dims.indexOf(x) !== i))].forEach((x) => out.push({ tier: 2, field: '取用', text: `维度「${dimName(x)}」经两条路径到达：按它分组会有两种意思` }));
  v.paths.forEach((p) => { if (!pathsFrom(v.root).some((x) => x.join('.') === p.path.join('.'))) out.push({ tier: 2, field: '路径', text: `${p.path.join(' → ')} 不是从根出发的关联路径` }); });
  return out;
};
TEXT.view = (v) => [`id: ${v.id}`, `version: ${v.version || 1}`, `name: ${v.name}`, ...descLine(v), `root: ${v.root}`, 'paths:', ...v.paths.flatMap((p) => [`  - path: ${p.path.join('.')}`, ...(p.measures.length ? [`    measures: [${p.measures.join(', ')}]`] : []), ...(p.fields.length ? [`    fields: [${p.fields.join(', ')}]`] : [])])];
PROJECT.view = (v) => ['views:', `- name: ${v.id}`, '  cubes:', ...v.paths.flatMap((p) => [`  - join_path: ${p.path.join('.')}`, `    includes: [${[...p.measures, ...p.fields].join(', ')}]`]),
  ...(() => { const t = Object.values(IMPLS).filter((i) => i.view === v.id); return t.length ? ['  measures:', ...t.map((i) => `  - { name: ${i.id}, meta: { technical_metric: ${i.id}, business_metric: ${i.metric} } }`)] : []; })()];

ISSUES.metric = (d) => {
  const out = []; idIssue(d, out);
  if (!(d.name || '').trim()) out.push({ tier: 1, field: '名称', text: '需要一个名称' });
  if ((d.definition || '').trim().length < 10) out.push({ tier: 1, field: '定义', text: '太短：用一两句话说清它是什么、不含什么' });
  if (!(d.formula || '').trim()) out.push({ tier: 1, field: '文字公式', text: '用文字写出公式' });
  if (!(d.unit || '').trim()) out.push({ tier: 1, field: '单位', text: '需要单位' });
  if (!(d.owner || '').trim()) out.push({ tier: 1, field: '负责人', text: '需要一位负责人' });
  Object.values(METRICS).filter((m) => m.id !== d.id && d.name && [...d.name].filter((ch) => m.name.includes(ch)).length >= 2)
    .forEach((m) => out.push({ tier: 2, hint: true, field: '名称', text: `字典里已有相近的条目「${m.name}」（${m.id}）` }));
  return out;
};
TEXT.metric = (d) => [`id: ${d.id}`, `version: ${d.version || 1}`, `name: ${d.name}`, `definition: ${d.definition}`, `formula: ${d.formula}`, `unit: ${d.unit}`, `precision: ${d.precision || 0}`, `owner: ${d.owner}`, `synonyms: [${(d.synonyms || []).join(', ')}]`, ...(d.restricted ? ['visibility: restricted'] : [])];

/** What a technical metric computes and how it differs from the primary, from how it is configured. */
function techFacts(t) {
  const view = viewNow(t.view) || { paths: [], root: '' };
  const members = viewMembers(view);
  const root = datasetNow(view.root) || { id: '?', measures: [] };
  const paid = (root.measures.find((m) => m.name === 'paid') || { col: 'paid_amount' }).col;
  const type = t.type || (t.kind === 'ratio' ? 'ratio' : 'simple');
  const filterValue = t.type ? t.filterValue : t.kind === 'ratio' ? 'INDEMNITY' : '';
  const filter = filterValue ? `[payment_kind equals ${filterValue}]` : '';
  const definition = type === 'ratio' ? `sum(${root.id}.${paid})${filter} / count(claim_rows) by payment_date` : `sum(${root.id}.${paid})${filter} by payment_date`;
  const primary = Object.values(IMPLS).find((i) => i.metric === t.metric && i.role === 'primary' && i.id !== t.id);
  const differences = [];
  if (t.role === 'alternative' && primary) {
    const theirs = (viewNow(primary.view) || {}).root;
    if (theirs !== view.root) differences.push({ logic: false, text: `数据集不同：${view.root}，而不是 ${theirs}。位置上的差异，由“与主实现对账”的数据检查验证。` });
    if (filter && !primary.definition.includes(filter)) differences.push({ logic: true, text: `多了一个过滤：赔付类型为${label('payment_kind', filterValue)}。逻辑上的差异。` });
  }
  const dims = [...new Set(members.fields.map((f) => f.dim).filter((x) => x && x !== TIME.id))];
  return { definition, differences, primary, members, dims, type, filterValue };
}
ISSUES.tech = (t) => {
  const out = []; const facts = techFacts(t); idIssue(t, out);
  if (!viewNow(t.view)) out.push({ tier: 2, field: '分析视图', text: '这个视图不存在' });
  if (!facts.members.measures.some((m) => m.name === 'paid')) out.push({ tier: 2, field: '输入', text: `视图 ${t.view} 没有提供度量 paid` });
  if (facts.type === 'ratio' && !facts.members.measures.some((m) => m.name === 'claim_count')) out.push({ tier: 2, field: '输入', text: `视图 ${t.view} 没有赔案件数这个度量，配置不了比率` });
  if (t.role === 'alternative' && !facts.primary) out.push({ tier: 2, field: '画像', text: '这个业务指标还没有主实现；第一个实现应当是主实现' });
  if (t.role === 'primary' && facts.primary) out.push({ tier: 2, field: '画像', text: `这个业务指标已有主实现 ${facts.primary.id}` });
  if (t.exactness === 'approximate' && !t.tolerance) out.push({ tier: 1, field: '画像', text: '近似的实现需要给出容差' });
  if (t.role === 'alternative' && facts.primary && facts.primary.freshness === t.freshness && facts.primary.exactness === t.exactness && facts.primary.view === t.view) out.push({ tier: 2, field: '画像', text: '第二个实现需要一个理由：它的画像要与主实现有所不同' });
  if (facts.differences.some((d) => d.logic) && !(t.deviation || '').trim()) out.push({ tier: 2, field: '偏差说明', text: '与主实现有逻辑上的差异：需要作者用文字说明偏差' });
  return out;
};
TEXT.tech = (t) => { const f = techFacts(t); return [`id: ${t.id}`, 'version: 1', ...descLine(t), `implements: { metric: ${t.metric}, version: ${(METRICS[t.metric] || { version: 1 }).version} }`, `view: ${t.view}`,
  ...(f.type === 'ratio' ? ['type: ratio', `numerator: { name: paid${f.filterValue ? `, filter: [{ member: payment_type, operator: equals, values: [${f.filterValue}] }]` : ''} }`, 'denominator: claim_count'] : ['type: simple', f.filterValue ? `input: { name: paid, filter: [{ member: payment_type, operator: equals, values: [${f.filterValue}] }] }` : 'input: paid']),
  'agg_time_dimension: paid_at', `profile: { grain: detail, freshness: ${t.freshness}, exactness: ${t.exactness}${t.tolerance ? `, tolerance: ${t.tolerance}` : ''}, role: ${t.role} }`,
  ...(t.from || Object.keys(t.scope || {}).length ? [`coverage: { ${[t.from ? `from: ${t.from}-01` : '', Object.keys(t.scope || {}).length ? `scope: { ${Object.entries(t.scope).map(([k, v]) => `${k}: [${v.join(', ')}]`).join(', ')} }` : ''].filter(Boolean).join(', ')} }`] : []),
  `priority: ${t.priority || 0}`, ...(t.baseline ? [`baseline: { source: ${t.baseline}, tolerance: 0.001 }`] : []), ...(t.deviation ? [`deviation: ${t.deviation}`] : [])]; };

ISSUES.baseline = (b) => {
  const out = []; idIssue(b, out);
  if (!(b.source || '').trim()) out.push({ tier: 1, field: '来源', text: '要写明数字抄自哪里' });
  if (!b.rows.length) out.push({ tier: 1, field: '期望值', text: '至少要有一行' });
  b.rows.forEach((r) => Object.entries(r.slice).forEach(([k, v]) => { if (!DIMS[k]) out.push({ tier: 2, field: '切片', text: `维度 ${k} 不存在` }); else if (Object.keys(DIMS[k].values).length && !(v in DIMS[k].values)) out.push({ tier: 2, field: '切片', text: `${v} 不是维度「${DIMS[k].name}」列出的取值` }); }));
  return out;
};
TEXT.baseline = (b) => [`id: ${b.id}`, 'version: 1', `metric: ${b.metric}`, `source: ${b.source}`, 'rows:', ...b.rows.flatMap((r) => [`  - period: { from: ${r.from}-01, to: ${r.to}-28 }`, ...(Object.keys(r.slice).length ? [`    where: { ${Object.entries(r.slice).map(([k, v]) => `${k}: ${v}`).join(', ')} }`] : []), `    value: ${r.value}`])];

/** Everything validation finds in an asset, with the keys its text has that the contract does not know. */
const issuesOf = (kind, data) => [...(data.unknown || []).map((k) => ({ tier: 1, field: '文本', text: `未知的键 ${k}：契约不接受它` })), ...ISSUES[kind](data)];
const blocking = (kind, data) => issuesOf(kind, data).filter((i) => i.tier < 3 && !i.hint);
/** The top-level keys whose value is one line of text, and where each is kept. */
const TEXT_KEYS = { name: 'name', description: 'desc', definition: 'definition', formula: 'formula', unit: 'unit', owner: 'owner', source: 'source', root: 'root', deviation: 'deviation', master_data: 'master' };
/**
 * Takes an edited text into a draft. The prototype reads what a form field holds
 * as one line; lists and nested keys are edited in the form. A key the contract
 * does not have is kept, to be told as a finding.
 */
function applyText(kind, data, text) {
  const known = new Set([...TEXT[kind](data).filter((l) => /^[a-z_]+:/.test(l)).map((l) => l.split(':')[0]), ...Object.keys(TEXT_KEYS), 'visibility']);
  const seen = {}; let changed = 0;
  text.split('\n').forEach((line) => { const m = /^([a-z_]+):\s*(.*)$/.exec(line); if (m) seen[m[1]] = m[2].trim(); });
  data.unknown = Object.keys(seen).filter((k) => !known.has(k));
  Object.entries(TEXT_KEYS).forEach(([key, field]) => { if (key in seen && String(data[field] == null ? '' : data[field]) !== seen[key]) { data[field] = seen[key]; changed += 1; } });
  if (kind === 'metric') { const r = seen.visibility === 'restricted'; if (!!data.restricted !== r) { data.restricted = r; changed += 1; } }
  if (!data.unknown.length) delete data.unknown;
  return changed;
}

/** The files a release generates for the kernel and the services. */
function modelFiles(v = S.effective) {
  const cubes = Object.values(DATASETS).filter((d) => released(d, v));
  const views = Object.values(VIEWS).filter((x) => released(x, v));
  return [...cubes.map((d) => [`models/${v}/cubes/${d.id}.yml`, () => PROJECT.dataset(d)]), ...views.map((x) => [`models/${v}/views/${x.id}.yml`, () => PROJECT.view(x)]),
    [`models/${v}/manifest.json`, () => ['{', '  "schema": 1,', `  "digest": "sha256:${hash12(v + 'm')}…"`, '}']],
    [`releases/${v}/bindings.json`, () => JSON.stringify({ metrics: Object.fromEntries(metricsIn(v).map((m) => [m.id, { name: m.name, implementations: implsOf(m.id, v).map((i) => ({ technical_metric: i.id, member: `${i.view}.${i.id}`, dimensions: Object.fromEntries(i.dims.map((d) => [d, `${i.view}.${(viewMembers(VIEWS[i.view]).fields.find((f) => f.dim === d) || {}).name}`])), role: i.role, priority: i.priority })) }])) }, null, 1).split('\n')]];
}

// ---------------------------------------------------------------- lineage

/** What refers to what, from tables to business metrics. */
function lineage() {
  const cols = [['table', '表', Object.keys(TABLES).map((n) => ({ id: n, name: n.split('.')[1], live: true }))],
    ['dataset', '数据集', Object.values(DATASETS).map((d) => ({ id: d.id, name: d.id, live: !!d.since }))],
    ['view', '分析视图', Object.values(VIEWS).map((v) => ({ id: v.id, name: v.id, live: !!v.since }))],
    ['tech', '技术指标', Object.values(IMPLS).map((i) => ({ id: i.id, name: i.id, live: !!i.since }))],
    ['metric', '业务指标', Object.values(METRICS).map((m) => ({ id: m.id, name: m.name, live: true }))]];
  const edges = [...Object.values(DATASETS).map((d) => ['table/' + d.table, 'dataset/' + d.id]),
    ...Object.values(VIEWS).flatMap((v) => [...new Set(v.paths.flatMap((p) => p.path))].map((d) => ['dataset/' + d, 'view/' + v.id])),
    ...Object.values(IMPLS).map((i) => ['view/' + i.view, 'tech/' + i.id]), ...Object.values(IMPLS).map((i) => ['tech/' + i.id, 'metric/' + i.metric])];
  const reach = (from, dir) => { const seen = new Set([from]); const todo = [from]; while (todo.length) { const n = todo.pop(); edges.forEach(([a, b]) => { const next = dir > 0 ? (a === n ? b : null) : (b === n ? a : null); if (next && !seen.has(next)) { seen.add(next); todo.push(next); } }); } return seen; };
  return { cols, edges, reach };
}

// ---------------------------------------------------------------- change units and admission

const cuOf = (id) => S.changes.find((c) => c.id === id);
const STATE = { draft: ['草稿', ''], validated: ['已校验', 'blue'], review: ['评审中', 'amber'], approved: ['已批准', 'green'], released: ['已发布', 'green'], rejected: ['已驳回', ''] };
const ORIGIN = { person: '由人编写', agent: '由助手起草，待人确认', together: '人与助手一起' };
const draftsOf = (cu) => cu.assets.map((a) => S.drafts[a.kind + '/' + a.id]).filter(Boolean);
const needsData = (cu) => cu.assets.some((a) => a.kind !== 'metric' && a.kind !== 'dimension');
/** Why a change unit cannot be submitted yet; empty when it can. */
function blockers(cu) {
  const out = [];
  draftsOf(cu).forEach((d) => {
    const bad = blocking(d.kind, d.data).length;
    if (bad) out.push(`${KINDS[d.kind].name} ${d.id} 有 ${bad} 处没通过校验`);
    const open = provSummary(d).unconfirmed;
    if (open) out.push(`${KINDS[d.kind].name} ${d.id} 有 ${open} 项助手起草的内容还没有人确认`);
  });
  const unanswered = cu.questions.filter((q) => !q.answer).length;
  if (unanswered) out.push(`助手留下的 ${unanswered} 个问题还没有回答`);
  return out;
}
/** The admission checks of the next release: each says whether it holds and why. */
function admission(ready) {
  const drafts = ready.flatMap(draftsOf);
  const noOwner = drafts.filter((d) => d.kind === 'metric' && !(d.data.owner || '').trim());
  const invalid = drafts.filter((d) => blocking(d.kind, d.data).length);
  const unchecked = ready.filter((c) => needsData(c) && !c.checks);
  const open = drafts.filter((d) => provSummary(d).unconfirmed);
  const item = (ok, text, detail) => ({ ok, text, detail });
  return [
    ['含义与责任', [item(!noOwner.length, '每个业务指标都有负责人', noOwner.map((d) => d.id).join('、')), item(true, '每个变更都由作者之外的人批准', ''), item(!open.length, '助手起草的内容都已有人确认', open.map((d) => d.id).join('、'))]],
    ['实现与安全', [item(!invalid.length, '第 1、2 层校验通过', invalid.map((d) => d.id).join('、')), item(!unchecked.length, '数据检查报告针对当前资产，且每项都通过', unchecked.map((c) => c.id + ' 没有报告').join('、')), item(true, '没有字段取自敏感列', '')]],
    ['交付与运行', [item(true, '投影成功：生成的 Cube 模型可以编译', ''), item(true, '绑定文件已生成', ''), item(true, '发布是资产文件的函数', '')]],
  ];
}

// ---------------------------------------------------------------- what the assistant derives from an asset
// No model is behind these: each is a sentence put together from the asset itself.

/** A description for an asset, as the assistant would suggest one. */
function describe(kind, d) {
  if (kind === 'dataset') { const t = TABLES[d.table] || { note: '' }; return `${t.note}，取自 ${d.table}。一行由 ${d.grain.join('、') || '（未定）'} 标识；提供 ${d.measures.map((m) => m.name).join('、') || '0 个度量'}${d.joins.length ? `，可关联到 ${d.joins.map((j) => j.to).join('、')}` : ''}。`; }
  if (kind === 'view') { const m = viewMembers(d); return `从 ${d.root} 出发，提供度量 ${m.measures.map((x) => x.name).join('、') || '—'}，可按${[...new Set(m.fields.map((f) => dimName(f.dim)).filter(Boolean))].join('、') || '—'}分析。`; }
  if (kind === 'tech') return `${(METRICS[d.metric] || { name: d.metric }).name}的${ROLE[d.role]}：${FRESH[d.freshness]}、${d.exactness === 'exact' ? '精确' : '近似'}，建在视图 ${d.view} 上。`;
  if (kind === 'dimension') return `按${d.name}切分。${d.master ? '取值由' + d.master + '治理' : '取值：' + Object.values(d.values).join('、')}。`;
  return '';
}
/** What an asset is, in a few sentences. */
function explain(kind, d) {
  if (kind === 'dataset') return `${d.id} 是表 ${d.table} 的语义：一行由 ${d.grain.join('、') || '（未定）'} 标识。它有 ${d.fields.length} 个字段、${d.measures.length} 个度量${d.joins.length ? `，按 ${d.joins.map((j) => `${j.key} 关联到 ${j.to}`).join('、')}` : '，没有向外的关联'}。${d.mandatory.length ? `经过它的每个查询都带着过滤 ${d.mandatory.map((m) => `${m.col} = ${m.value}`).join('、')}。` : ''}发布时它生成一个不公开的 cube。`;
  if (kind === 'view') { const m = viewMembers(d); const miss = Object.values(DIMS).filter((x) => !m.fields.some((f) => f.dim === x.id)).map((x) => x.name); return `${d.id} 从 ${d.root} 出发，取了 ${d.paths.length} 条关联路径，提供 ${m.measures.length} 个度量和 ${m.fields.length} 个字段。${miss.length ? `它到不了${miss.join('、')}：建在它上面的指标不能按这些维度问，范围按它们限定的人也用不了。` : '全部维度都到得了。'}`; }
  if (kind === 'tech') { const f = techFacts(d); return `${d.id} 实现「${(METRICS[d.metric] || { name: d.metric }).name}」，计算 ${f.definition}。${f.differences.length ? '与主实现的差异：' + f.differences.map((x) => x.text).join(' ') : '与主实现没有差异，或它就是主实现。'}`; }
  if (kind === 'metric') return `「${d.name}」：${d.definition} 它是字典条目，只有文字；现有 ${Object.values(IMPLS).filter((i) => i.metric === d.id).length} 个技术指标实现它。`;
  if (kind === 'dimension') return `「${d.name}」是全业务线共用的切分方式。${Object.values(DATASETS).flatMap((ds) => ds.fields.filter((f) => f.dim === d.id).map((f) => `${ds.id}.${f.name}`)).join('、') || '还没有字段'}代表它；授权的行范围和实现的覆盖范围都用它来说。`;
  if (kind === 'baseline') return `${d.id} 是「${(METRICS[d.metric] || { name: d.metric }).name}」的 ${d.rows.length} 行期望值，抄自${d.source || '（未写明）'}。它不定义任何东西，只用来检验实现。`;
  return '';
}
/** A repair the assistant can propose for a finding, or nothing when the decision is a person's. */
function fixFor(kind, d, issue) {
  if (kind === 'dataset' && issue.field === '粒度') { const k = (TABLES[d.table] || { cols: [] }).cols.find((c) => c.key); if (k) return { field: '粒度', value: k.n, why: `画像里 ${k.n} 的不同取值数等于行数，没有空值。`, apply: (x) => { x.grain = [k.n]; } }; }
  if (kind === 'tech' && issue.text.includes('容差')) return { field: '画像', value: '容差 2%', why: '过去 8 个月按月与主实现比较，最大偏差 1.2%。', apply: (x) => { x.tolerance = '0.02'; } };
  if (kind === 'metric' && issue.field === '单位') return { field: '单位', value: '元', why: '同一业务线的金额类指标都以元为单位。', apply: (x) => { x.unit = '元'; } };
  if (kind === 'metric' && issue.field === '负责人') return { field: '负责人', value: me().name, why: '草稿的作者。', apply: (x) => { x.owner = me().name; } };
  if (kind === 'baseline' && issue.field === '来源') return null;
  return null;
}

// ---------------------------------------------------------------- the drafts the seeded change units hold

(function seed() {
  const by = (who) => ({ by: who });
  const agent = (who) => byAssistant({ conf: '高', confirmed: who });
  let d = draftOf('dataset', 'payment_stream');
  Object.assign(d.prov, { 粒度: agent('沈拓'), 时间字段: agent('沈拓'), '字段 line_of_business': agent('沈拓'), '度量 paid': agent('沈拓'), 强制过滤: agent('沈拓'), 查询限制: by('沈拓') });
  d = draftOf('view', 'paid_stream');
  Object.assign(d.prov, { 根数据集: agent('沈拓'), 取用: agent('沈拓') });
  d = draftOf('tech', 'm_paid_fast');
  Object.assign(d.prov, { 输入: by('沈拓'), 画像: agent('沈拓'), 覆盖范围: by('沈拓'), 偏差说明: by('沈拓') });
  d = draftOf('metric', 'indemnity_severity');
  d.data.definition = '平均每件有赔款支付的赔案所支付的赔款，不含理赔费用；只有费用支付的赔案不计入件数。';
  d.prov.定义 = by('周岚');
}());
