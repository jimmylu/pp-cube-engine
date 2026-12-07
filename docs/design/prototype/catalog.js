'use strict';
// The catalog: a tree of everything defined in a business line, and one page
// for each object with the same tabs. Datasets and analysis views are defined
// here; what they generate for the kernel is a tab of theirs.

const TABS_OF = {
  dimension: [['overview', '概览'], ['definition', '定义'], ['history', '历史']],
  dataset: [['overview', '概览'], ['definition', '定义'], ['lineage', '血缘'], ['quality', '质量'], ['model', '生成的模型'], ['history', '历史']],
  view: [['overview', '概览'], ['definition', '定义'], ['lineage', '血缘'], ['model', '生成的模型'], ['history', '历史']],
  metric: [['overview', '概览'], ['definition', '定义'], ['permissions', '权限'], ['lineage', '血缘'], ['history', '历史']],
  tech: [['overview', '概览'], ['definition', '定义'], ['lineage', '血缘'], ['quality', '质量'], ['history', '历史']],
  baseline: [['overview', '概览'], ['definition', '定义'], ['history', '历史']],
};
const canEdit = () => has('owner', 'engineer', 'agent');
const assetHref = (kind, id) => `#/catalog/${kind}/${encodeURIComponent(id)}/overview`;
const assetLink = (kind, id) => `<a class="ref mono" href="${assetHref(kind, id)}">${icon(KIND_ICON[kind])}${id}</a>`;
/** Everything of a kind: what is released, and what exists only as a draft. */
const allOf = (kind) => [...Object.values(KINDS[kind].all()), ...Object.values(S.drafts).filter((d) => d.kind === kind && d.isNew && !KINDS[kind].all()[d.id]).map((d) => d.data)];

function catalogTree(sel) {
  const item = (key, href, text, mark = '') => `<a href="${href}" class="${key === sel ? 'on' : ''}">${text}${mark}</a>`;
  const dot = '<i class="dot" title="未发布"></i>';
  return `<nav class="tree"><div class="tree-h">property / claims</div>
    <a class="k ${sel === 'source' ? 'on' : ''}" href="#/catalog/source">${icon('server')}数据源</a>
    ${Object.values(SOURCES).map((s) => `<div class="src">${s.name}</div>${Object.keys(TABLES).filter((t) => TABLES[t].source === s.name).map((t) => item('table/' + t, `#/catalog/table/${encodeURIComponent(t)}/overview`, t.split('.')[1])).join('')}`).join('')}
    ${Object.entries(KINDS).map(([kind, k]) => `<a class="k ${sel === kind ? 'on' : ''}" href="#/catalog/${kind}">${icon(KIND_ICON[kind])}${k.name}<small>${allOf(kind).length}</small></a>
      ${allOf(kind).map((a) => item(kind + '/' + a.id, assetHref(kind, a.id), a.id, kind !== 'metric' && !a.since ? dot : '')).join('')}`).join('')}
    <a class="k ${sel === 'model' ? 'on' : ''}" href="#/catalog/model">${icon('code')}生成的模型</a>
    <a class="k ${sel === 'lineage' ? 'on' : ''}" href="#/catalog/lineage">${icon('graph')}血缘</a></nav>`;
}
const catalogPage = (sel, html, title) => page('catalog', `<div class="cat">${catalogTree(sel)}<div class="cat-b">${html}</div></div>`, title);

ROUTES.catalog = function pageCatalog(kind, id, tab) {
  if (!kind) return catalogHome();
  if (kind === 'source') return pageSources();
  if (kind === 'table') return pageTable(decodeURIComponent(id || ''), tab);
  if (kind === 'model') return pageModel(id && decodeURIComponent(id));
  if (kind === 'lineage') return pageLineage(id, tab);
  if (!KINDS[kind]) return catalogHome();
  if (!id) return pageKind(kind);
  return pageAsset(kind, decodeURIComponent(id), tab || 'overview');
};

function catalogHome() {
  const drafts = Object.values(S.drafts);
  catalogPage('', `${head({ title: '目录', sub: '业务线 property / claims 里定义的一切：从引擎里的表，到业务能问的指标。' })}
    <table><tr><th>种类</th><th class="num">已发布</th><th class="num">未发布</th><th>发布时生成</th></tr>
    <tr class="link" onclick="location.hash='#/catalog/source'"><td>${icon('server')}数据源和表</td><td class="num">${Object.keys(TABLES).length}</td><td class="num">—</td><td class="muted">只读：结构和画像</td></tr>
    ${Object.entries(KINDS).map(([kind, k]) => { const all = allOf(kind); const live = all.filter((a) => (kind === 'metric' ? KINDS.metric.all()[a.id] : a.since)).length; return `<tr class="link" onclick="location.hash='#/catalog/${kind}'"><td>${icon(KIND_ICON[kind])}${k.name}</td><td class="num">${live}</td><td class="num">${all.length - live || '—'}</td><td class="muted">${{ dataset: '一个 cube', view: '一个 Cube view', tech: '视图上的一个度量', metric: '绑定文件里的一项', dimension: '绑定文件里的一项', baseline: '不生成，只供数据检查读取' }[kind]}</td></tr>`; }).join('')}</table>
    <h2>草稿</h2>${drafts.length ? `<table><tr><th>资产</th><th>种类</th><th></th><th>变更</th><th>待确认</th></tr>${drafts.map((d) => { const cu = changeOf(d.kind, d.id); const p = provSummary(d); return `<tr><td>${assetLink(d.kind, d.id)}</td><td>${KINDS[d.kind].name}</td><td>${d.isNew ? '新建' : '修改'}</td><td>${cu ? `<a href="#/change/${cu.id}/overview">${cu.id}</a>` : '<span class="muted">尚未放入变更</span>'}</td><td>${p.unconfirmed ? tag(p.unconfirmed + ' 项', 'amber') : '—'}</td></tr>`; }).join('')}</table>` : empty('没有草稿。')}`, '目录');
}

function pageSources() {
  catalogPage('source', `${head({ path: crumb(['目录', '#/catalog'], '数据源'), title: '数据源', sub: '由专用的只读账号读取结构和画像。不显示任何一行数据，也不显示凭据。' })}
    <table><tr><th>数据源</th><th>引擎</th><th>类型</th><th>读取账号</th><th>状态</th></tr>${Object.values(SOURCES).map((s) => `<tr><td class="mono">${s.name}</td><td>${s.engine}</td><td>${s.kind}</td><td>${s.account}</td><td>${tag(s.state, 'green')}</td></tr>`).join('')}</table>
    <h2>表</h2><table><tr><th>表</th><th>数据源</th><th class="num">行数</th><th>说明</th><th>数据集</th></tr>
    ${Object.entries(TABLES).map(([name, t]) => `<tr><td><a class="ref mono" href="#/catalog/table/${encodeURIComponent(name)}/overview">${icon('table')}${name}</a></td><td>${t.source}</td><td class="num">${t.rows.toLocaleString()}</td><td>${t.note}</td><td>${allOf('dataset').filter((d) => d.table === name).map((d) => assetLink('dataset', d.id)).join(' ') || '<span class="muted">—</span>'}</td></tr>`).join('')}</table>`, '数据源');
}

function pageTable(name, tab = 'overview') {
  const t = TABLES[name];
  if (!t) return pageSources();
  const body = tab === 'lineage' ? lineageBlock('table/' + name)
    : `<table><tr><th>列</th><th>类型</th><th class="num">不同取值</th><th class="num">空值率</th><th>画像提示</th><th>样例取值</th></tr>
      ${t.cols.map((c) => `<tr><td class="mono">${c.n}</td><td class="mono muted">${c.t}</td><td class="num">${c.distinct.toLocaleString()}</td><td class="num">${(c.nulls * 100).toFixed(0)}%</td>
      <td>${c.key ? tag('唯一键', 'green') : ''}${c.ref ? tag('引用 ' + c.ref) : ''}${c.sensitive ? tag('敏感', 'red') : ''}</td><td class="muted">${c.sensitive ? '不显示' : c.sample || ''}</td></tr>`).join('')}</table>
      <p class="hint">画像提示是建议。数据集声明的粒度和关联基数，由数据检查在引擎上证明。敏感列不能成为字段。</p>`;
  catalogPage('table/' + name, `${head({ path: crumb(['目录', '#/catalog'], ['数据源', '#/catalog/source'], t.source), title: `${icon('table')}${name}`, mono: true, tags: tag(SOURCES[t.source].engine), sub: `${t.note} · ${t.rows.toLocaleString()} 行 · 画像于 2026-12-05`,
    actions: has('engineer', 'agent') ? `<button class="btn" onclick="A.menu(event,'table','${name}')">创建 ▾</button>` : '' })}
    ${tabs(`#/catalog/table/${encodeURIComponent(name)}`, tab, [['overview', '概览'], ['lineage', '血缘']])}${body}`, name);
}

function pageKind(kind) {
  const k = KINDS[kind];
  const more = { dimension: (a) => a.master || Object.values(a.values).join('、'), dataset: (a) => `<span class="mono">${a.table}</span>`, view: (a) => `根 <span class="mono">${a.root}</span>`, metric: (a) => esc(a.definition), tech: (a) => `${(METRICS[a.metric] || { name: a.metric }).name} · ${ROLE[a.role]} · <span class="mono">${a.view}</span>`, baseline: (a) => `${(METRICS[a.metric] || { name: a.metric }).name} · ${a.rows.length} 行` }[kind];
  const state = (a) => (kind === 'metric' ? (!KINDS.metric.all()[a.id] ? tag('未发布', 'amber') : implsOf(a.id).length ? tag('可询问', 'green') : tag('没有实现', 'amber')) : liveTag(a));
  catalogPage(kind, `${head({ path: crumb(['目录', '#/catalog'], k.name), title: k.name, actions: canEdit() ? `${kind === 'dataset' ? '' : `<button class="btn ghost" onclick="A.importDialog('${kind}')">导入文本</button>`}<button class="btn" onclick="A.newAsset('${kind}')">新建${k.name}</button>` : '' })}
    <table><tr><th>名称</th><th>显示名</th><th></th><th>状态</th><th>草稿</th></tr>
    ${allOf(kind).map((a) => { const cu = changeOf(kind, a.id); return `<tr><td>${assetLink(kind, a.id)}</td><td>${esc(a.name || '')}</td><td class="muted">${more(a)}</td><td>${state(a)}</td><td>${S.drafts[kind + '/' + a.id] ? (cu ? `<a href="#/change/${cu.id}/overview">${cu.id}</a>` : '有') : ''}</td></tr>`; }).join('')}</table>`, k.name);
}

// ---------------------------------------------------------------- one object

const checksOf = (kind, d) => (kind === 'dataset' ? [['粒度', `按 ${d.grain.join('、') || '—'} 分组，找出现多于一次的`], ...d.joins.map((j) => ['关联键', `${j.to} 里的 ${j.key} 是否唯一`])]
  : kind === 'tech' ? [['试运行', '按月取一行'], ...(d.baseline ? [['对账基准', `${d.baseline} 的每一行，容差内相等`]] : []), ...(d.role === 'alternative' ? [['与主实现对账', '在重叠的时期和范围内逐月比较']] : [])] : []);
function qualityBlock(kind, d) {
  const cu = changeOf(kind, d.id); const ran = d.since || (cu && cu.checks);
  return `<table><tr><th>检查</th><th>问什么</th><th>结果</th><th>运行于</th></tr>${checksOf(kind, d).map(([n, q]) => `<tr><td>${n}</td><td>${q}</td><td>${ran ? tag('通过', 'green') : tag('未运行')}</td><td class="mono muted">${d.since ? '2026-12-01 08:30' : cu && cu.checks ? cu.checks.at : '—'}</td></tr>`).join('')}</table>
    <p class="hint">第 3 层校验，在引擎上运行。报告针对的是当时的资产：资产一改，报告失效。未运行不算通过。</p>`;
}

/** The lineage graph with one node chosen: what it rests on, what rests on it, and what changing it affects. */
function lineageBlock(sel) {
  const { cols, edges, reach } = lineage();
  const pos = {};
  cols.forEach(([k, , items], c) => items.forEach((it, r) => { pos[k + '/' + it.id] = { x: c * 186 + 4, y: r * 40 + 30, it, k }; }));
  const down = sel ? reach(sel, 1) : new Set(); const up = sel ? reach(sel, -1) : new Set();
  const lit = (n) => !sel || down.has(n) || up.has(n);
  const height = Math.max(...cols.map(([, , items]) => items.length)) * 40 + 40;
  const impacted = sel ? [...down].filter((n) => n !== sel).map((n) => pos[n]).filter(Boolean) : [];
  const groups = [...new Set(S.grants.filter((g) => impacted.some((p) => p.k === 'metric' && (g.metrics === '*' || g.metrics.includes(p.it.id)))).map((g) => g.to))];
  return `<div class="scroll"><svg class="graph" viewBox="0 0 930 ${height}" style="width:930px;height:${height}px">
      ${cols.map(([, name], c) => `<text x="${c * 186 + 4}" y="14" class="head">${name}</text>`).join('')}
      ${edges.map(([a, b]) => (pos[a] && pos[b] ? `<path d="M${pos[a].x + 160} ${pos[a].y + 14} C${pos[a].x + 174} ${pos[a].y + 14} ${pos[b].x - 14} ${pos[b].y + 14} ${pos[b].x} ${pos[b].y + 14}" class="${sel && ((down.has(a) && down.has(b)) || (up.has(a) && up.has(b))) ? 'on' : sel ? 'dim' : ''}"/>` : '')).join('')}
      ${Object.entries(pos).map(([n, p]) => `<a href="#/catalog/lineage/${p.k}/${encodeURIComponent(p.it.id)}"><rect x="${p.x}" y="${p.y}" width="160" height="28" rx="3" class="${n === sel ? 'sel' : lit(n) ? '' : 'dim'} ${p.it.live ? '' : 'draft'}"/><text x="${p.x + 8}" y="${p.y + 18}" class="${lit(n) ? '' : 'dim'}">${p.it.name}</text></a>`).join('')}</svg></div>
    <p class="hint">虚线框是尚未发布的资产。点一个节点查看它的上游和下游。</p>
    ${sel && pos[sel] ? `<h2>改动 <span class="mono">${pos[sel].it.name}</span> 的影响</h2>${impacted.length ? `<table><tr><th>受影响的</th><th></th></tr>
      ${cols.map(([k, name]) => { const hit = impacted.filter((p) => p.k === k); return hit.length ? `<tr><td>${name}</td><td class="impact-${k}">${hit.map((p) => (k === 'table' ? tag(p.it.name) : assetLink(k, p.it.id))).join(' ')}</td></tr>` : ''; }).join('')}
      <tr><td>被授予这些指标的组</td><td class="impact-groups">${groups.map((g) => tag(g)).join(' ') || '—'}</td></tr>
      <tr><td>需要重跑的数据检查</td><td class="impact-checks">${impacted.some((p) => p.k === 'tech') ? '粒度、关联键、对账基准、与主实现对账' : '—'}</td></tr></table>` : empty('没有下游。')}` : ''}`;
}
function pageLineage(kind, id) {
  catalogPage('lineage', `${head({ path: crumb(['目录', '#/catalog'], '血缘'), title: '血缘', sub: '从表到业务指标，谁依赖谁。' })}${lineageBlock(kind ? kind + '/' + decodeURIComponent(id) : null)}`, '血缘');
}

function pageModel(file) {
  const files = modelFiles();
  const shown = files.find(([name]) => name === file) || files[0];
  catalogPage('model', `${head({ path: crumb(['目录', '#/catalog'], '生成的模型'), title: '生成的模型', tags: tag('版本 ' + S.effective, 'green'), sub: '发布写出、编译服务读取的文件。由发布生成，没有人编辑它们。' })}
    <table><tr><th>定义的</th><th>生成的</th><th></th></tr>
      <tr><td>数据集</td><td>一个 cube，不公开</td><td class="muted">粒度成为主键，字段成为 dimension，度量成为 measure，关联成为 join；强制过滤写进 cube</td></tr>
      <tr><td>分析视图</td><td>一个 Cube view</td><td class="muted">每条路径一项 join_path，取用的成员是它的 includes</td></tr>
      <tr><td>技术指标</td><td>视图上的一个度量</td><td class="muted">带着它实现的业务指标</td></tr>
      <tr><td>业务指标、维度</td><td>绑定文件里的一项</td><td class="muted">每个业务指标的各个实现，代表每个维度的成员</td></tr>
      <tr><td>对账基准</td><td>不生成</td><td class="muted">只被数据检查读取</td></tr></table>
    <h2>文件</h2><div class="files"><div>${files.map(([name]) => `<a class="file ${name === shown[0] ? 'on' : ''}" href="#/catalog/model/${encodeURIComponent(name)}">${name}</a>`).join('')}</div><div>${code(shown[1]())}</div></div>`, '生成的模型');
}

function overviewOf(kind, d) {
  const dimCell = (dim) => (dim ? (dim === TIME.id ? TIME.name : assetLink('dimension', dim)) : '<span class="muted">—</span>');
  if (kind === 'dataset') {
    return `${kv([['表', `<a class="ref mono" href="#/catalog/table/${encodeURIComponent(d.table)}/overview">${icon('table')}${d.table}</a>`], ['粒度', `<span class="mono">${d.grain.join(', ') || '—'}</span>`], ['时间字段', `<span class="mono">${d.timeField || '—'}</span>`],
      ['强制过滤', d.mandatory.map((m) => `<span class="mono">${m.col} = ${esc(m.value)}</span>`).join('，') || '—'], d.timeRequired && ['查询限制', '必须给出时间范围']])}
      <h2>字段 <small>${d.fields.length}</small></h2><table><tr><th>字段</th><th>列</th><th>类型</th><th>代表维度</th><th>说明</th></tr>${d.fields.map((f) => `<tr><td class="mono">${f.name}</td><td class="mono muted">${f.col}</td><td class="muted">${f.type}</td><td>${dimCell(f.dim)}</td><td class="muted">${esc(f.desc || '')}</td></tr>`).join('')}</table>
      <h2>度量 <small>${d.measures.length}</small></h2>${d.measures.length ? `<table><tr><th>度量</th><th>聚合</th><th>列</th><th>可加</th></tr>${d.measures.map((m) => `<tr><td class="mono">${m.name}</td><td class="mono">${m.agg}</td><td class="mono muted">${m.col || '（行）'}</td><td>${m.additive ? '是' : '否'}</td></tr>`).join('')}</table>` : empty('没有度量。')}
      <h2>关联 <small>${d.joins.length}</small></h2>${d.joins.length ? `<table><tr><th>到</th><th>键</th><th>基数</th></tr>${d.joins.map((j) => `<tr><td>${assetLink('dataset', j.to)}</td><td class="mono">${j.key}</td><td>${CARD[j.card]}</td></tr>`).join('')}</table>` : empty('没有向外的关联。')}`;
  }
  if (kind === 'view') {
    const m = viewMembers(d); const miss = Object.values(DIMS).filter((x) => !m.fields.some((f) => f.dim === x.id));
    return `${kv([['根数据集', assetLink('dataset', d.root)], ['关联路径', d.paths.map((p) => `<span class="mono">${p.path.join(' → ')}</span>`).join('<br>')]])}
      <h2>成员 <small>${m.measures.length + m.fields.length}</small></h2><table><tr><th>成员</th><th></th><th>来自</th><th>代表维度</th></tr>
      ${m.measures.map((x) => `<tr><td class="mono">${x.name}</td><td>${tag('度量', 'blue')}</td><td class="mono muted">${x.dataset}</td><td></td></tr>`).join('')}
      ${m.fields.map((f) => `<tr><td class="mono">${f.name}</td><td>${tag('字段')}</td><td class="mono muted">${f.path}</td><td>${dimCell(f.dim)}</td></tr>`).join('')}</table>
      ${miss.length ? note(`到不了的维度：<b class="unreach">${miss.map((x) => x.name).join('、')}</b>。建在这个视图上的指标不能按它们询问；范围按它们限定的人不能使用这些指标。`, 'warn') : ''}`;
  }
  if (kind === 'metric') {
    const impls = Object.values(IMPLS).filter((i) => i.metric === d.id);
    return `${kv([['定义', esc(d.definition)], ['文字公式', esc(d.formula)], ['单位', `${esc(d.unit)}，保留 ${d.precision || 0} 位小数`], ['同义词', (d.synonyms || []).map((s) => tag(esc(s))).join(' ') || '—'], ['可见性', d.restricted ? `${tag('受限', 'amber')} 没有被授予的人看不到它的名称和定义` : '业务线成员可见名称和定义']])}
      <h2>实现 <small>${impls.length}</small></h2>${impls.length ? `<table><tr><th>技术指标</th><th>角色</th><th>视图</th><th>新鲜度</th><th>精确性</th><th>状态</th></tr>${impls.map((i) => `<tr><td>${assetLink('tech', i.id)}</td><td>${ROLE[i.role]}</td><td>${assetLink('view', i.view)}</td><td>${FRESH[i.freshness]}</td><td>${i.exactness === 'exact' ? '精确' : '近似'}</td><td>${liveTag(i)}</td></tr>`).join('')}</table>` : empty('还没有实现。没有实现的业务指标可以发布进字典，但不能被询问。')}`;
  }
  if (kind === 'tech') {
    const f = techFacts(d);
    return `${kv([['实现', assetLink('metric', d.metric)], ['分析视图', assetLink('view', d.view)], ['有效定义', `<span class="mono">${esc(f.definition)}</span>`], ['角色', `${ROLE[d.role]}，优先级 ${d.priority || 0}`], ['新鲜度', FRESH[d.freshness]], ['精确性', d.exactness === 'exact' ? '精确' : `近似，容差 ${Number(d.tolerance || 0) * 100}%`],
      ['覆盖', `${d.from ? d.from + ' 起' : '全部时期'}${Object.keys(d.scope || {}).length ? '；' + esc(scopeWords(d.scope)) : ''}`], ['可按维度', f.dims.map((x) => assetLink('dimension', x)).join(' ') || '—'], d.baseline && ['对账基准', assetLink('baseline', d.baseline)]])}
      ${f.differences.length ? `<h2>与主实现的差异</h2>${f.differences.map((x) => note(esc(x.text), x.logic ? 'bad' : '')).join('')}${d.deviation ? kv([['作者的说明', esc(d.deviation)]]) : ''}` : ''}`;
  }
  if (kind === 'dimension') {
    const used = Object.values(DATASETS).flatMap((ds) => ds.fields.filter((f) => f.dim === d.id).map((f) => `${ds.id}.${f.name}`));
    return `${kv([['类型', { categorical: '分类', entity: '实体', time: '时间' }[d.type]], d.master && ['主数据', esc(d.master)], ['代表它的字段', used.map((u) => `<span class="mono">${u}</span>`).join('，') || '—']])}
      <h2>取值 <small>${Object.keys(d.values).length}</small></h2>${Object.keys(d.values).length ? `<table><tr><th>取值</th><th>显示为</th></tr>${Object.entries(d.values).map(([v, n]) => `<tr><td class="mono">${v}</td><td>${n}</td></tr>`).join('')}</table>` : empty('取值在别处治理。')}`;
  }
  return `${kv([['业务指标', assetLink('metric', d.metric)], ['来源', esc(d.source)], ['容差', `${d.tolerance * 100}%`]])}
    <h2>期望值 <small>${d.rows.length}</small></h2><table><tr><th>时期</th><th>切片</th><th class="num">值</th></tr>${d.rows.map((r) => `<tr><td class="mono">${r.from} – ${r.to}</td><td>${Object.keys(r.slice).length ? Object.entries(r.slice).map(([k, v]) => `${dimName(k)}为${label(k, v)}`).join('，') : '全部'}</td><td class="num">${fmt(r.value)}</td></tr>`).join('')}</table>`;
}

function pageAsset(kind, id, tab) {
  const live = KINDS[kind].all()[id]; const draft = S.drafts[kind + '/' + id];
  if (!live && !draft) return pageKind(kind);
  const d = live || draft.data; const cu = changeOf(kind, id);
  let body = '';
  if (tab === 'overview') {
    const usedBy = kind === 'dataset' ? Object.values(VIEWS).filter((v) => v.paths.some((p) => p.path.includes(id))).map((v) => assetLink('view', v.id))
      : kind === 'view' ? Object.values(IMPLS).filter((i) => i.view === id).map((i) => assetLink('tech', i.id))
        : kind === 'baseline' ? Object.values(IMPLS).filter((i) => i.baseline === id).map((i) => assetLink('tech', i.id)) : null;
    body = `<div class="split"><div>${['metric', 'baseline'].includes(kind) ? '' : descBlock(kind, id)}${overviewOf(kind, d)}</div>
      <aside>${panel('关于', kv([['负责人', esc(d.owner || '数据平台')], ['状态', kind === 'metric' ? (live ? tag('已发布', 'green') : tag('未发布', 'amber')) : liveTag(d)], ['版本', 'v' + (d.version || 1)], ['文件', `<span class="mono">${KINDS[kind].dir}/${id}.yaml</span>`],
        ['草稿', draft ? (cu ? `<a href="#/change/${cu.id}/overview">${cu.id}</a> · ${STATE[cu.state][0]}` : '有，尚未放入变更') : '—'], usedBy && ['被使用', usedBy.join(' ') || '—']]))}</aside></div>`;
  } else if (tab === 'definition') {
    body = `${code(TEXT[kind](d))}${live && draft ? `<h2>草稿 ${cu ? `<small><a href="#/change/${cu.id}/diff">${cu.id}</a></small>` : ''}</h2>${code(TEXT[kind](draft.data))}` : ''}`;
  } else if (tab === 'lineage') body = lineageBlock(kind + '/' + id);
  else if (tab === 'quality') body = qualityBlock(kind, d);
  else if (tab === 'model') body = `${code(PROJECT[kind](d))}<p class="hint">发布时由投影生成。${kind === 'dataset' ? '这个 cube 不公开，只经由分析视图被问到。' : ''}</p>`;
  else if (tab === 'permissions') {
    const grants = S.grants.filter((g) => g.metrics === '*' || g.metrics.includes(id));
    body = `<table><tr><th>对象</th><th>行范围</th><th>有效至</th><th>授予人</th></tr>${grants.map((g) => `<tr><td>${g.to}</td><td>${Object.keys(g.scope).length ? esc(scopeWords(g.scope)) : '全部行'}</td><td class="mono">${g.until}</td><td>${g.by}</td></tr>`).join('')}</table>
      <p class="hint">授权由域负责人在“访问”里管理。定义一个指标不等于能看它的数据。</p>`;
  } else {
    const vs = S.versions.filter((v) => (kind === 'metric' ? implsOf(id, v.v).length : released(d, v.v)));
    const cus = S.changes.filter((c) => c.assets.some((a) => a.kind === kind && a.id === id));
    body = `<table><tr><th>版本</th><th>发布</th><th>说明</th></tr>${vs.slice().reverse().map((v) => `<tr><td><a href="#/release/${v.v}">${v.v}</a> ${v.v === S.effective ? tag('生效中', 'green') : ''}</td><td>${v.at} · ${v.by}</td><td class="muted">${esc(v.note)}</td></tr>`).join('') || '<tr><td colspan="3" class="muted">还没有进入任何版本。</td></tr>'}</table>
      ${cus.length ? `<h2>变更</h2><table>${cus.map((c) => `<tr><td><a href="#/change/${c.id}/overview">${c.id}</a></td><td>${esc(c.title)}</td><td>${stateTag(c.state)}</td></tr>`).join('')}</table>` : ''}`;
  }
  const granted = kind === 'metric' && live && allowed('metrics') && scopesOf(me(), id) !== undefined && implsOf(id).length;
  catalogPage(kind + '/' + id, `${head({ path: crumb(['目录', '#/catalog'], [KINDS[kind].name, '#/catalog/' + kind], id), title: `${icon(KIND_ICON[kind])}${id}`, mono: true,
    tags: `${kind === 'metric' ? (live ? tag('已发布', 'green') : tag('未发布', 'amber')) : liveTag(d)}${draft ? tag(cu ? '草稿 · ' + cu.id : '有草稿', 'amber') : ''}`, sub: esc(d.name || ''),
    actions: `${granted ? `<a class="btn ghost" href="#/metric/${id}/overview">在指标里打开</a>` : ''}${canEdit() ? `<a class="btn" href="#/edit/${kind}/${id}">编辑</a>` : ''}` })}
    ${tabs(`#/catalog/${kind}/${id}`, tab, TABS_OF[kind])}${body}`, `${KINDS[kind].name} ${id}`);
}
