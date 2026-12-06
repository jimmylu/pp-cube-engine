'use strict';
// Modeling: from the tables of an engine to an analysis view, and what is
// generated from them. A dataset is projected to a cube and an analysis view
// to a Cube view, one to one; nobody writes a Cube model by hand.

const TEXT = {}; // the text of an asset, as it is stored and reviewed
const ISSUES = {}; // what validation finds: { tier, field, text }
const PROJECT = {}; // what is generated for the kernel
const EDITORS = {};
const DATA_VALUES = { loss_line: ['MOTOR', 'PROPERTY', 'LIABILITY'], region: ['East', 'North'], payment_kind: ['INDEMNITY', 'EXPENSE'] };
const ID_RE = /^[a-z][a-z0-9_]{1,63}$/;
/** A dataset as it is now: the draft if there is one, else the released one. */
const datasetNow = (id) => (S.drafts['dataset/' + id] ? S.drafts['dataset/' + id].data : DATASETS[id]);
const col = (dataset, name) => ((TABLES[dataset.table] || { cols: [] }).cols.find((c) => c.n === name));
const numeric = (c) => c && /decimal|double|int/.test(c.t);

// ---------------------------------------------------------------- overview, sources, lists

ROUTES.model = function pageModel(sub, arg, arg2) {
  if (sub === 'sources') return pageSources();
  if (sub === 'table') return pageTable(decodeURIComponent(arg));
  if (sub === 'list') return pageList(arg);
  if (sub === 'projection') return pageProjection(arg && decodeURIComponent(arg));
  if (sub === 'lineage') return pageLineage(arg, arg2);
  const count = (kind) => { const all = Object.values(KINDS[kind].all()); return `${all.filter((a) => a.since).length} 个已发布${all.some((a) => !a.since) ? `，${all.filter((a) => !a.since).length} 个未发布` : ''}`; };
  const step = (n, name, text, href, sub2) => `<a class="chain" href="${href}"><i>${n}</i><b>${name}</b><span>${text}</span><small>${sub2}</small></a>`;
  page('model', `
    <h1>建模</h1>
    <p class="lede">从引擎里的表，到业务能问的指标，是一条链。后一环只能引用前一环已有的东西；每一环都以表单编辑、以文本评审、经变更单元发布。数据集投影成 cube，分析视图投影成 view——没有人手写 Cube 模型。</p>
    <div class="chainrow">
      ${step(1, '数据源', '引擎里的表、列和画像', '#/model/sources', `${Object.keys(SOURCES).length} 个数据源，${Object.keys(TABLES).length} 张表`)}
      ${step(2, '维度', '全业务线共用的分析口径', '#/model/list/dimension', count('dimension'))}
      ${step(3, '数据集', '一张表的粒度、字段、度量、关联 → cube', '#/model/list/dataset', count('dataset'))}
      ${step(4, '分析视图', '哪些数据集的哪些度量和字段一起提供 → view', '#/model/list/view', count('view'))}
      ${step(5, '业务指标', '字典条目：文字', '#/model/list/metric', `${Object.keys(METRICS).length} 个`)}
      ${step(6, '技术指标', '在视图的度量上配置的实现', '#/model/list/tech', count('tech'))}
      ${step(7, '对账基准', '抄录的期望值', '#/model/list/baseline', count('baseline'))}
    </div>
    <div class="cols" style="margin-top:26px">
      <a class="sheet link" href="#/model/projection"><b style="font:700 18px var(--serif)">投影预览</b><p class="muted">这些资产生成的 Cube 模型：每个数据集一个 cube，每个分析视图一个 view，以及绑定文件。编译服务读的就是它。</p></a>
      <a class="sheet link" href="#/model/lineage"><b style="font:700 18px var(--serif)">血缘与影响</b><p class="muted">从表到业务指标，谁依赖谁。改一个数据集之前，先看它会影响哪些视图、指标和被授权的人。</p></a>
    </div>
    ${Object.values(S.drafts).length ? `<h2>你手上的草稿</h2><table>${Object.values(S.drafts).map((d) => `<tr class="link" onclick="location.hash='#/edit/${d.kind}/${d.id}'"><td>${KINDS[d.kind].name}</td><td class="mono"><b>${d.id}</b></td><td>${d.isNew ? '新建' : '修改已发布的'}</td><td>${(() => { const p = provSummary(d); return p.agent ? `智能体起草 ${p.agent} 项${p.unconfirmed ? `，<span class="tag amber">${p.unconfirmed} 项待确认</span>` : '，均已确认'}` : '由人填写'; })()}</td></tr>`).join('')}</table>` : ''}`);
};

function pageSources() {
  page('model', `${crumb(['建模', '#/model'], '数据源')}<h1>数据源</h1>
    <p class="lede">引擎里有什么。这里只读结构和画像（行数、空值率、不同取值数），用专门的只读账号；看不到任何一行数据，也看不到凭据。</p>
    <table><tr><th>数据源</th><th>引擎</th><th>是什么</th><th>读它的账号</th><th>状态</th></tr>${Object.values(SOURCES).map((s) => `<tr><td class="mono"><b>${s.name}</b></td><td>${s.engine}</td><td>${s.kind}</td><td>${s.account}</td><td><span class="tag green">${s.state}</span></td></tr>`).join('')}</table>
    <h2>表</h2><table><tr><th>表</th><th>数据源</th><th class="num">行数</th><th>是什么</th><th>已建数据集</th></tr>
    ${Object.entries(TABLES).map(([name, t]) => { const ds = Object.values(DATASETS).filter((d) => d.table === name); return `<tr class="link" onclick="location.hash='#/model/table/${encodeURIComponent(name)}'"><td class="mono"><b>${name}</b></td><td>${t.source}</td><td class="num">${t.rows.toLocaleString()}</td><td>${t.note}</td><td>${ds.map((d) => `<span class="tag ${d.since ? '' : 'amber'}">${d.id}${d.since ? '' : ' 未发布'}</span>`).join('') || '<span class="muted">还没有</span>'}</td></tr>`; }).join('')}</table>`);
}

function pageTable(name) {
  const t = TABLES[name];
  if (!t) return pageSources();
  page('model', `${crumb(['建模', '#/model'], ['数据源', '#/model/sources'], name)}
    <div class="spread"><div><h1 class="mono" style="font-size:24px">${name}</h1><p class="lede">${t.note} · ${t.rows.toLocaleString()} 行 · 画像于 2026-12-05</p></div>
      <div class="row"><button class="btn" onclick="A.newDataset('${name}', false)">由这张表新建数据集</button><button class="btn ghost" onclick="A.newDataset('${name}', true)">让智能体起草</button></div></div>
    <table><tr><th>列</th><th>类型</th><th class="num">不同取值</th><th class="num">空值率</th><th>看起来是</th></tr>
    ${t.cols.map((c) => `<tr><td class="mono"><b>${c.n}</b></td><td class="mono">${c.t}</td><td class="num">${c.distinct.toLocaleString()}</td><td class="num">${(c.nulls * 100).toFixed(0)}%</td>
      <td>${c.key ? '<span class="tag green">唯一键</span>' : ''}${c.ref ? `<span class="tag">指向 ${c.ref}</span>` : ''}${c.sensitive ? '<span class="tag red">敏感：不能成为字段</span>' : ''}${c.sample ? `<span class="muted">${c.sample}</span>` : ''}</td></tr>`).join('')}</table>
    <p class="muted">“唯一键”和“指向”是从画像推断的建议，不是结论：数据集里声明的粒度和关联基数，由数据检查在引擎上验证。</p>`);
}

function pageList(kind) {
  const k = KINDS[kind];
  if (!k) return ROUTES.model();
  const all = Object.values(k.all());
  const more = { dimension: (a) => `${a.master || Object.values(a.values).join('、')}`, dataset: (a) => `<span class="mono">${a.table}</span> → cube`, view: (a) => `根：<span class="mono">${a.root}</span> → view`, metric: (a) => esc(a.definition), tech: (a) => `${METRICS[a.metric].name} · ${ROLE[a.role]} · 视图 <span class="mono">${a.view}</span>`, baseline: (a) => `${METRICS[a.metric].name} · ${a.rows.length} 行 · ${a.source}` }[kind];
  const state = (a) => (kind === 'metric' ? (implsOf(a.id).length ? `v${a.version}，可以询问` : '<span class="tag amber">还没有实现，问不出数字</span>') : a.since ? `发布于 ${a.since}` : '<span class="tag amber">未发布，在变更单元里</span>');
  page('model', `${crumb(['建模', '#/model'], k.name)}
    <div class="spread"><div><h1>${k.name}</h1><p class="lede">点一行打开它的表单。改动进入变更单元的草稿，不会直接改变已发布的内容。</p></div>
      <button class="btn" onclick="A.newAsset('${kind}')">新建${k.name}</button></div>
    <table><tr><th>id</th><th>名称</th><th>是什么</th><th>状态</th></tr>
    ${all.map((a) => `<tr class="link" onclick="location.hash='#/edit/${kind}/${a.id}'"><td class="mono"><b>${a.id}</b></td><td>${a.name || ''}</td><td>${more(a)}</td><td>${state(a)}</td></tr>`).join('')}
    ${Object.values(S.drafts).filter((d) => d.kind === kind && d.isNew && !k.all()[d.id]).map((d) => `<tr class="link" onclick="location.hash='#/edit/${kind}/${d.id}'"><td class="mono"><b>${d.id}</b></td><td>${d.data.name || ''}</td><td class="muted">草稿</td><td><span class="tag amber">草稿</span></td></tr>`).join('')}</table>`);
}

// ---------------------------------------------------------------- the editor's frame

ROUTES.edit = function pageEdit(kind, id, tab) {
  if (!KINDS[kind] || !EDITORS[kind]) return ROUTES.model();
  if (!KINDS[kind].all()[id] && !S.drafts[kind + '/' + id]) return pageList(kind);
  const draft = draftOf(kind, id);
  const editor = EDITORS[kind](draft, tab);
  const issues = ISSUES[kind](draft.data, draft);
  const blocking = issues.filter((i) => i.tier < 3 && !i.hint);
  const open = provSummary(draft).unconfirmed;
  const cu = S.changes.find((c) => c.assets.some((a) => a.kind === kind && a.id === id) && c.state !== 'released');
  const project = PROJECT[kind];
  page('model', `
    ${crumb(['建模', '#/model'], [KINDS[kind].name, '#/model/list/' + kind], draft.data.id || id)}
    <div class="spread"><div><h1>${draft.isNew ? '新建' : ''}${KINDS[kind].name}：${esc(draft.data.name || draft.data.id || id)}</h1>
      <div class="mono muted">${KINDS[kind].dir}/${draft.data.id || id}.yaml${cu ? ` · 在 <a href="#/change/${cu.id}/overview" style="text-decoration:underline">${cu.id}</a> 里` : ''}</div></div>
      ${cu ? seal(cu.state) : KINDS[kind].all()[id] && KINDS[kind].all()[id].since ? '<span class="seal">已发布</span>' : '<span class="seal grey">草稿</span>'}</div>
    <p class="lede">${editor.lede}</p>
    ${editor.tabs || ''}
    <div class="cols editor"><div>${editor.form}
      <div class="row" style="margin-top:16px"><button class="btn" ${blocking.length ? 'disabled' : ''} onclick="A.toChange('${kind}/${id}')">${cu ? '保存到 ' + cu.id : '放入变更单元'}</button>
        ${blocking.length ? `<span class="muted">还有 ${blocking.length} 处没通过校验</span>` : ''}</div>
    </div><div>
      ${agentPanel(draft)}
      <h3>校验 <span class="proto">第 1 层在浏览器里随编辑运行，第 2 层在服务端</span></h3>
      ${issues.length ? issues.map((i) => `<div class="note ${i.tier < 3 && !i.hint ? 'bad' : ''}"><b>${i.hint ? '提示' : `第 ${i.tier} 层`}</b> · ${esc(i.field)}：${esc(i.text)}</div>`).join('') : '<div class="note good">第 1、2 层通过。</div>'}
      ${open ? `<div class="note"><b>${open} 项内容由智能体起草，还没有人确认。</b>逐项看过后点“确认”；没有确认的内容不能提交评审。${me().agent ? '' : ` <button class="btn ghost small" onclick="A.confirmAll('${kind}/${id}')">我都看过了，全部确认</button>`}</div>` : ''}
      ${editor.side || ''}
      <details ${editor.openText ? 'open' : ''}><summary><b>文本</b> <span class="proto">被评审和发布的就是它</span></summary>${textBlock(TEXT[kind](draft.data))}</details>
      ${project ? `<details><summary><b>投影</b> <span class="proto">由它生成、交给内核编译的 Cube ${kind === 'dataset' ? 'cube' : 'view'}</span></summary>${textBlock(project(draft.data))}</details>` : ''}
    </div></div>`);
};
const input = (key, path, value, field, more = '') => `<input type="text" value="${esc(value)}" ${more} onchange="A.set('${key}','${path}',this.value,'${field}')">`;
const pick = (key, path, value, options, field) => `<select onchange="A.set('${key}','${path}',this.value,'${field}')">${options.map(([v, n]) => `<option value="${esc(v)}" ${String(value) === String(v) ? 'selected' : ''}>${esc(n)}</option>`).join('')}</select>`;
const fieldRow = (name, html, draft, field) => `<div class="field"><label>${name} ${draft ? provBadge(draft, field || name) : ''}</label>${html}</div>`;

// ---------------------------------------------------------------- dimension

EDITORS.dimension = (draft) => {
  const d = draft.data; const key = 'dimension/' + draft.id;
  const used = Object.values(DATASETS).flatMap((ds) => ds.fields.filter((f) => f.dim === d.id).map((f) => `${ds.id}.${f.name}`));
  return {
    lede: '维度是全业务线共用的口径：数据集的字段声明自己“代表”哪个维度，于是不同表里名字不同的列可以被说成同一件事；授权的行范围、实现的覆盖范围、对账基准的切片，都用维度来说。',
    form: `${fieldRow('名称', input(key, 'name', d.name, '名称'), draft)}
      <div class="cols">${fieldRow('id（发布后不能改）', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}
        ${fieldRow('类型', pick(key, 'type', d.type, [['categorical', '分类：一组取值'], ['entity', '实体：有身份的事物'], ['time', '时间']], '类型'), draft)}</div>
      ${fieldRow('取值在别处治理（主数据）', input(key, 'master', d.master || '', '主数据'), draft, '主数据')}
      <div class="field"><label>在这里列出的取值 ${provBadge(draft, '取值')}</label>
        <table><tr><th>取值</th><th>显示为</th><th></th></tr>${Object.entries(d.values).map(([v, n]) => `<tr><td class="mono">${v}</td><td>${n}</td><td><button class="btn ghost small" onclick="A.dimDrop('${key}','${v}')">去掉</button></td></tr>`).join('')}
        <tr><td><input type="text" id="dv" placeholder="CODE"></td><td><input type="text" id="dn" placeholder="显示名"></td><td><button class="btn ghost small" onclick="A.dimAdd('${key}')">加入</button></td></tr></table></div>`,
    side: `<h3>用到它的字段</h3>${used.length ? used.map((u) => `<span class="tag mono">${u}</span>`).join('') : '<p class="muted">还没有字段代表它。</p>'}`,
  };
};
ISSUES.dimension = (d) => {
  const out = [];
  if (!ID_RE.test(d.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!(d.name || '').trim()) out.push({ tier: 1, field: '名称', text: '需要一个名称' });
  if (d.type === 'categorical' && !Object.keys(d.values).length && !d.master) out.push({ tier: 1, field: '取值', text: '分类维度要么在这里列出取值，要么指明取值在哪里治理' });
  (DATA_VALUES[d.id] || []).filter((v) => !d.master && !(v in d.values)).forEach((v) => out.push({ tier: 3, field: '取值', text: `数据里出现了没有列出的取值 ${v}：取值完整性检查会失败` }));
  return out;
};
TEXT.dimension = (d) => [`id: ${d.id}`, 'version: 1', `name: ${d.name}`, `type: ${d.type}`, 'data_type: string', ...(d.master ? [`master_data: ${d.master}`] : ['values:', ...Object.entries(d.values).map(([v, n]) => `  - { value: ${v}, label: ${n} }`)])];

// ---------------------------------------------------------------- dataset

EDITORS.dataset = (draft, tab = 'source') => {
  const d = draft.data; const key = 'dataset/' + draft.id;
  const table = TABLES[d.table] || { cols: [], rows: 0 };
  const cols = table.cols.map((c) => [c.n, `${c.n}（${c.t}）`]);
  const dimOptions = [['', '不代表任何维度'], [TIME.id, TIME.name], ...Object.values(DIMS).map((x) => [x.id, x.name])];
  let form = '';
  if (tab === 'source') {
    const g = d.grain.length === 1 ? col(d, d.grain[0]) : null;
    const verdict = !d.grain.length ? '' : g ? (g.distinct === table.rows ? `<div class="note good">画像：${g.n} 在 ${table.rows.toLocaleString()} 行里有 ${g.distinct.toLocaleString()} 个不同取值——看起来唯一。发布前由“粒度”数据检查在引擎上确认。</div>` : `<div class="note bad">画像：${g.n} 在 ${table.rows.toLocaleString()} 行里只有 ${g.distinct.toLocaleString()} 个不同取值——它不能唯一标识一行。</div>`) : '<div class="note">多列粒度：画像判断不了是否唯一，由“粒度”数据检查确认。</div>';
    form = `<div class="cols">${fieldRow('名称', input(key, 'name', d.name, '名称'), draft)}${fieldRow('id', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}</div>
      ${fieldRow('表', pick(key, 'table', d.table, Object.keys(TABLES).map((n) => [n, `${n}（${TABLES[n].source}）`]), '表'), draft)}
      <div class="field"><label>粒度：哪些列唯一标识一行 ${provBadge(draft, '粒度')}</label><div class="checks">${table.cols.filter((c) => !c.sensitive).map((c) => `<label><input type="checkbox" ${d.grain.includes(c.n) ? 'checked' : ''} onchange="A.grain('${key}','${c.n}',this.checked)"> <span class="mono">${c.n}</span></label>`).join('')}</div>${verdict}</div>
      ${fieldRow('时间字段：按时间读它时用哪个字段', pick(key, 'timeField', d.timeField, [['', '没有（维表）'], ...d.fields.filter((f) => f.type === 'time').map((f) => [f.name, f.name])], '时间字段'), draft, '时间字段')}`;
  } else if (tab === 'fields') {
    const unused = table.cols.filter((c) => !d.fields.some((f) => f.col === c.n));
    form = `<table><tr><th>字段</th><th>取自列</th><th>代表维度</th><th></th></tr>
      ${d.fields.map((f, at) => `<tr><td>${input(key, `fields.${at}.name`, f.name, '字段 ' + f.name)}</td><td class="mono">${f.col}</td>
        <td>${pick(key, `fields.${at}.dim`, f.dim, dimOptions, '字段 ' + f.name)} ${provBadge(draft, '字段 ' + f.name)}</td><td><button class="btn ghost small" onclick="A.del('${key}','fields',${at},'字段')">去掉</button></td></tr>`).join('')}</table>
      <h3>还没用到的列</h3>${unused.map((c) => (c.sensitive ? `<span class="tag red mono">${c.n} 敏感</span>` : `<button class="btn ghost small" onclick="A.addField('${key}','${c.n}')">＋ ${c.n}</button> `)).join('') || '<span class="muted">都用上了。</span>'}
      <p class="muted">字段“代表”一个维度，是这个数据集对全业务线说的话：按这个维度问指标、按它授权行范围，都会落到这一列上。</p>`;
  } else if (tab === 'measures') {
    form = `<table><tr><th>度量</th><th>聚合</th><th>列</th><th>可加</th><th></th></tr>
      ${d.measures.map((m, at) => `<tr><td>${input(key, `measures.${at}.name`, m.name, '度量 ' + m.name)} ${provBadge(draft, '度量 ' + m.name)}</td>
        <td>${pick(key, `measures.${at}.agg`, m.agg, [['sum', 'sum'], ['count', 'count'], ['count_distinct', 'count_distinct'], ['min', 'min'], ['max', 'max']], '度量 ' + m.name)}</td>
        <td>${m.agg === 'count' ? '<span class="muted">行</span>' : pick(key, `measures.${at}.col`, m.col, cols, '度量 ' + m.name)}</td>
        <td><input type="checkbox" ${m.additive ? 'checked' : ''} onchange="A.set('${key}','measures.${at}.additive',this.checked,'度量 ${m.name}')"></td>
        <td><button class="btn ghost small" onclick="A.del('${key}','measures',${at},'度量')">去掉</button></td></tr>`).join('')}</table>
      <button class="btn ghost small" onclick="A.addMeasure('${key}')">＋ 度量</button>
      <p class="muted">度量只能是“某一列的聚合，加结构化的过滤”。这里没有自由 SQL：所以每个技术指标都能被展开成看得懂的有效定义，两个实现才能逐项比较。</p>`;
  } else if (tab === 'joins') {
    const others = Object.keys(DATASETS).filter((x) => x !== d.id).map((x) => [x, x]);
    form = `<table><tr><th>关联到</th><th>用本表的列</th><th>基数</th><th>画像怎么看</th><th></th></tr>
      ${d.joins.map((j, at) => { const target = datasetNow(j.to); const ok = target && target.grain.length === 1; return `<tr><td>${pick(key, `joins.${at}.to`, j.to, others, '关联')}</td><td>${pick(key, `joins.${at}.key`, j.key, cols, '关联')}</td>
        <td>${pick(key, `joins.${at}.card`, j.card, [['many_to_one', '多对一'], ['one_to_one', '一对一']], '关联')}</td>
        <td>${ok ? `<span class="tag green">目标的粒度是 ${target.grain[0]}，一行对一行</span>` : '<span class="tag amber">目标键不是它的粒度：需要“关联键”数据检查</span>'}</td>
        <td><button class="btn ghost small" onclick="A.del('${key}','joins',${at},'关联')">去掉</button></td></tr>`; }).join('')}</table>
      <button class="btn ghost small" onclick="A.addJoin('${key}')">＋ 关联</button>
      <p class="muted">这里声明的基数是一个要被证明的说法。说“多对一”而目标键其实重复，度量就会被悄悄放大；所以发布前由数据检查在引擎上数一遍。</p>`;
  } else {
    form = `<div class="field"><label>强制过滤：任何经过这个数据集的查询都带着它，绕不开 ${provBadge(draft, '强制过滤')}</label>
      <table><tr><th>列</th><th></th><th>值</th><th></th></tr>${d.mandatory.map((m, at) => `<tr><td>${pick(key, `mandatory.${at}.col`, m.col, cols, '强制过滤')}</td><td>等于</td><td>${input(key, `mandatory.${at}.value`, m.value, '强制过滤')}</td><td><button class="btn ghost small" onclick="A.del('${key}','mandatory',${at},'强制过滤')">去掉</button></td></tr>`).join('')}</table>
      <button class="btn ghost small" onclick="A.addMandatory('${key}')">＋ 强制过滤</button></div>
      <div class="field"><label><input type="checkbox" ${d.timeRequired ? 'checked' : ''} onchange="A.set('${key}','timeRequired',this.checked,'查询限制')"> 查询必须给出时间范围（大表）${provBadge(draft, '查询限制')}</label></div>`;
  }
  const users = Object.values(VIEWS).filter((v) => v.paths.some((p) => p.path.includes(d.id)));
  return {
    lede: '数据集是一张表的语义：它的一行是什么（粒度）、哪些列是字段并代表哪个维度、有哪些度量、怎么关联到别的数据集。它投影成一个 cube。',
    tabs: tabs(`#/edit/dataset/${draft.id}`, tab, [['source', '① 来源与粒度'], ['fields', `② 字段（${d.fields.length}）`], ['measures', `③ 度量（${d.measures.length}）`], ['joins', `④ 关联（${d.joins.length}）`], ['rules', '⑤ 约束']]),
    form,
    side: `<h3>数据检查 <span class="proto">第 3 层，在引擎上</span></h3><table>
      <tr><td>粒度</td><td>按 ${d.grain.join('、') || '—'} 分组，找出现多于一次的</td><td>${d.since ? '<span class="tag green">通过</span>' : '<span class="tag amber">提交后运行</span>'}</td></tr>
      ${d.joins.map((j) => `<tr><td>关联键</td><td>${j.to} 里的 ${j.key} 是否唯一</td><td>${d.since ? '<span class="tag green">通过</span>' : '<span class="tag amber">提交后运行</span>'}</td></tr>`).join('')}</table>
      <h3>用到它的分析视图</h3>${users.map((v) => `<a class="tag mono" href="#/edit/view/${v.id}">${v.id}</a>`).join('') || '<p class="muted">还没有。数据集要被一个分析视图取用，它的度量才能成为指标的输入。</p>'}`,
  };
};
ISSUES.dataset = (d) => {
  const out = []; const table = TABLES[d.table];
  if (!ID_RE.test(d.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!table) out.push({ tier: 1, field: '表', text: '需要选一张表' });
  if (!d.grain.length) out.push({ tier: 1, field: '粒度', text: '需要说明哪些列唯一标识一行' });
  const g = d.grain.length === 1 && col(d, d.grain[0]);
  if (g && table && g.distinct < table.rows) out.push({ tier: 3, field: '粒度', text: `${g.n} 不唯一：“粒度”数据检查会失败` });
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
TEXT.dataset = (d) => [`id: ${d.id}`, `version: ${d.version || 1}`, `name: ${d.name}`, `data_source: ${(TABLES[d.table] || {}).source || ''}`, `table: ${d.table}`, `grain: [${d.grain.join(', ')}]`,
  'fields:', ...d.fields.map((f) => `  - { name: ${f.name}, ${f.col !== f.name ? `expr: "{CUBE}.${f.col}", ` : ''}type: ${f.type}${f.dim ? `, dimension: ${f.dim}` : ''} }`),
  ...(d.measures.length ? ['measures:', ...d.measures.map((m) => `  - { name: ${m.name}, agg: ${m.agg}${m.agg === 'count' ? '' : `, field: ${m.col}`}, additive: ${m.additive} }`)] : []),
  ...(d.joins.length ? ['joins:', ...d.joins.map((j) => `  - { to: ${j.to}, on: ${j.key}, relationship: ${j.card} }`)] : []),
  ...(d.mandatory.length ? ['mandatory_filters:', ...d.mandatory.map((m) => `  - { member: ${m.col}, operator: equals, values: [${m.value}] }`)] : []),
  ...(d.timeRequired ? ['limits: { time_range_required: true }'] : [])];
PROJECT.dataset = (d) => ['cubes:', `- name: ${d.id}`, '  public: false          # 只经由分析视图被问到', `  data_source: ${(TABLES[d.table] || {}).source || ''}`, `  sql_table: ${d.table}`,
  ...d.mandatory.map((m) => `  # 强制过滤 ${m.col} = '${m.value}' 由投影写进这个 cube，查询绕不开`),
  '  dimensions:', ...d.grain.map((g) => `  - { name: ${g}, sql: "{CUBE}.${g}", type: string, primary_key: true }`),
  ...d.fields.map((f) => `  - { name: ${f.name}, sql: "{CUBE}.${f.col}", type: ${f.type} }`),
  ...(d.measures.length ? ['  measures:', ...d.measures.map((m) => `  - { name: ${m.name}, type: ${m.agg}${m.agg === 'count' ? '' : `, sql: "{CUBE}.${m.col}"`} }`)] : []),
  ...(d.joins.length ? ['  joins:', ...d.joins.map((j) => `  - { name: ${j.to}, relationship: ${j.card}, sql: "{CUBE}.${j.key} = {${j.to}}.${(datasetNow(j.to) || { grain: ['?'] }).grain[0]}" }`)] : [])];

// ---------------------------------------------------------------- analysis view

/** Every path from a root dataset along declared joins. */
function pathsFrom(root) {
  const out = [];
  const walk = (path) => { out.push(path); const d = datasetNow(path[path.length - 1]); (d ? d.joins : []).forEach((j) => { if (!path.includes(j.to) && datasetNow(j.to)) walk([...path, j.to]); }); };
  if (datasetNow(root)) walk([root]);
  return out;
}
EDITORS.view = (draft) => {
  const v = draft.data; const key = 'view/' + draft.id;
  const all = pathsFrom(v.root);
  const taken = (path) => v.paths.find((p) => p.path.join('.') === path.join('.'));
  const members = viewMembers(v);
  const clash = members.fields.filter((f) => f.dim && members.fields.filter((x) => x.dim === f.dim).length > 1);
  const nodes = [...new Set(all.flat())];
  const svg = `<svg class="graph" viewBox="0 0 ${Math.max(1, nodes.length) * 170} 86" style="height:86px">${nodes.map((n, i) => { const on = v.paths.some((p) => p.path.includes(n)); return `${i ? `<line x1="${i * 170 - 26}" y1="43" x2="${i * 170 + 4}" y2="43" class="${on ? 'on' : ''}"/><text x="${i * 170 - 11}" y="36" text-anchor="middle" class="edge">n:1</text>` : ''}<rect x="${i * 170 + 6}" y="20" width="138" height="46" class="${on ? 'on' : ''}"/><text x="${i * 170 + 75}" y="40" text-anchor="middle" class="${on ? 'on' : ''}">${n}</text><text x="${i * 170 + 75}" y="56" text-anchor="middle" class="sub">${(datasetNow(n) || {}).name || ''}</text>`; }).join('')}</svg>`;
  const techs = Object.values(IMPLS).filter((i) => i.view === v.id);
  return {
    lede: '分析视图说的是：从一个根数据集出发，沿哪些关联路径，把哪些度量和字段放在一起提供。技术指标只能在一个视图提供的度量上配置。它投影成一个 Cube view。',
    form: `<div class="cols">${fieldRow('名称', input(key, 'name', v.name, '名称'), draft)}${fieldRow('id', input(key, 'id', v.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}</div>
      ${fieldRow('根数据集：度量所在的事实', pick(key, 'root', v.root, Object.keys({ ...DATASETS, ...Object.fromEntries(Object.values(S.drafts).filter((x) => x.kind === 'dataset').map((x) => [x.id, 1])) }).map((x) => [x, x]), '根数据集'), draft, '根数据集')}
      <div class="field"><label>关联路径 ${provBadge(draft, '取用')}</label>${svg}</div>
      ${all.map((path) => { const p = taken(path); const d = datasetNow(path[path.length - 1]); const pk = path.join('.'); return `<div class="sheet path ${p ? 'on' : ''}">
        <label><input type="checkbox" ${p ? 'checked' : ''} onchange="A.viewPath('${key}','${pk}',this.checked)"> <b class="mono">${path.join(' → ')}</b></label>
        ${p ? `<div class="checks" style="margin-top:8px">${d.measures.map((m) => `<label><input type="checkbox" ${p.measures.includes(m.name) ? 'checked' : ''} onchange="A.viewTake('${key}','${pk}','measures','${m.name}',this.checked)"> 度量 <span class="mono">${m.name}</span></label>`).join('')}
          ${d.fields.filter((f) => f.dim).map((f) => `<label><input type="checkbox" ${p.fields.includes(f.name) ? 'checked' : ''} onchange="A.viewTake('${key}','${pk}','fields','${f.name}',this.checked)"> 字段 <span class="mono">${f.name}</span>（${dimName(f.dim)}）</label>`).join('')}</div>` : ''}</div>`; }).join('')}`,
    side: `<h3>这个视图提供什么</h3><table><tr><th>成员</th><th>来自</th><th>代表维度</th></tr>
      ${members.measures.map((m) => `<tr><td class="mono"><b>${m.name}</b></td><td class="mono">${m.dataset}</td><td class="muted">度量</td></tr>`).join('')}
      ${members.fields.map((f) => `<tr><td class="mono">${f.name}</td><td class="mono">${f.path}</td><td>${f.dim ? dimName(f.dim) : '—'}${clash.includes(f) ? ' <span class="tag red">重复</span>' : ''}</td></tr>`).join('')}</table>
      <p class="muted">到不了的维度：${Object.values(DIMS).filter((x) => !members.fields.some((f) => f.dim === x.id)).map((x) => x.name).join('、') || '无'}。按这些维度问不了建在这个视图上的指标，按它们授权的人也用不了。</p>
      <h3>建在它上面的技术指标</h3>${techs.map((t) => `<a class="tag mono" href="#/edit/tech/${t.id}">${t.id}</a>`).join('') || '<p class="muted">还没有。</p>'}`,
  };
};
ISSUES.view = (v) => {
  const out = []; const members = viewMembers(v);
  if (!ID_RE.test(v.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!datasetNow(v.root)) out.push({ tier: 2, field: '根数据集', text: '需要选一个存在的数据集' });
  if (!members.measures.length) out.push({ tier: 1, field: '取用', text: '一个度量都没有取用：这个视图上配置不出任何技术指标' });
  const dims = members.fields.map((f) => f.dim).filter(Boolean);
  [...new Set(dims.filter((x, i) => dims.indexOf(x) !== i))].forEach((x) => out.push({ tier: 2, field: '取用', text: `维度「${dimName(x)}」经两条路径到达：一个视图里一个维度只能有一个来处，否则“按它分组”就有两种意思` }));
  v.paths.forEach((p) => { if (!pathsFrom(v.root).some((x) => x.join('.') === p.path.join('.'))) out.push({ tier: 2, field: '路径', text: `${p.path.join(' → ')} 不是从根出发的关联路径` }); });
  return out;
};
TEXT.view = (v) => [`id: ${v.id}`, `version: ${v.version || 1}`, `name: ${v.name}`, `root: ${v.root}`, 'paths:', ...v.paths.flatMap((p) => [`  - path: ${p.path.join('.')}`, ...(p.measures.length ? [`    measures: [${p.measures.join(', ')}]`] : []), ...(p.fields.length ? [`    fields: [${p.fields.join(', ')}]`] : [])])];
PROJECT.view = (v) => ['views:', `- name: ${v.id}`, '  cubes:', ...v.paths.flatMap((p) => [`  - join_path: ${p.path.join('.')}`, `    includes: [${[...p.measures, ...p.fields].join(', ')}]`]),
  ...(() => { const t = Object.values(IMPLS).filter((i) => i.view === v.id); return t.length ? ['  measures:               # 每个技术指标成为视图上的一个度量', ...t.map((i) => `  - { name: ${i.id}, meta: { technical_metric: ${i.id}, business_metric: ${i.metric} } }`)] : []; })()];

// ---------------------------------------------------------------- projection, lineage

function pageProjection(file) {
  const v = S.effective;
  const cubes = Object.values(DATASETS).filter((d) => released(d));
  const views = Object.values(VIEWS).filter((x) => released(x));
  const files = [...cubes.map((d) => [`models/${v}/cubes/${d.id}.yml`, () => PROJECT.dataset(d)]), ...views.map((x) => [`models/${v}/views/${x.id}.yml`, () => PROJECT.view(x)]),
    [`models/${v}/manifest.json`, () => ['{', '  "schema": 1,', `  "digest": "sha256:${hash12(v + 'm')}…"`, '}']],
    [`releases/${v}/bindings.json`, () => JSON.stringify({ metrics: Object.fromEntries(metricsIn().map((m) => [m.id, { name: m.name, implementations: implsOf(m.id).map((i) => ({ technical_metric: i.id, member: `${i.view}.${i.id}`, dimensions: Object.fromEntries(i.dims.map((d) => [d, `${i.view}.${(viewMembers(VIEWS[i.view]).fields.find((f) => f.dim === d) || {}).name}`])), role: i.role, priority: i.priority })) }])) }, null, 1).split('\n')]];
  const shown = files.find(([name]) => name === file) || files[0];
  page('model', `${crumb(['建模', '#/model'], '投影预览')}<h1>投影预览</h1>
    <p class="lede">版本 ${v} 的资产生成的东西。左边是对应关系，右边是生成的文件——编译服务从共享存储里读的就是这些。它们由发布生成，不由人编辑。</p>
    <table><tr><th>你定义的</th><th>生成的</th><th>说明</th></tr>
      <tr><td><b>数据集</b></td><td>一个 cube，不公开</td><td>粒度成为主键，字段成为 dimension，度量成为 measure，关联成为 join；强制过滤写进 cube</td></tr>
      <tr><td><b>分析视图</b></td><td>一个 Cube view</td><td>每条路径一项 join_path，取用的度量和字段是它的 includes</td></tr>
      <tr><td><b>技术指标</b></td><td>视图上的一个度量</td><td>带着它实现的业务指标，编译出的 SQL 由此能追回定义</td></tr>
      <tr><td><b>业务指标、维度</b></td><td>不进 Cube 模型</td><td>写在绑定文件里：每个业务指标有哪些实现，每个维度对应视图的哪个成员</td></tr>
      <tr><td><b>对账基准</b></td><td>不投影</td><td>只被数据检查读取</td></tr></table>
    <h2>生成的文件</h2><div class="cols wide"><div>${files.map(([name]) => `<a class="file ${name === shown[0] ? 'on' : ''}" href="#/model/projection/${encodeURIComponent(name)}">${name}</a>`).join('')}</div>
      <div><div class="mono muted" style="margin-bottom:6px">${shown[0]}</div>${textBlock(shown[1]())}</div></div>`);
}

function pageLineage(kind, id) {
  const cols = [['table', '表', Object.keys(TABLES).map((n) => ({ id: n, name: n.split('.')[1], live: true }))],
    ['dataset', '数据集', Object.values(DATASETS).map((d) => ({ id: d.id, name: d.id, live: !!d.since }))],
    ['view', '分析视图', Object.values(VIEWS).map((v) => ({ id: v.id, name: v.id, live: !!v.since }))],
    ['tech', '技术指标', Object.values(IMPLS).map((i) => ({ id: i.id, name: i.id, live: !!i.since }))],
    ['metric', '业务指标', Object.values(METRICS).map((m) => ({ id: m.id, name: m.name, live: true }))]];
  const edges = [...Object.values(DATASETS).map((d) => ['table/' + d.table, 'dataset/' + d.id]),
    ...Object.values(VIEWS).flatMap((v) => [...new Set(v.paths.flatMap((p) => p.path))].map((d) => ['dataset/' + d, 'view/' + v.id])),
    ...Object.values(IMPLS).map((i) => ['view/' + i.view, 'tech/' + i.id]), ...Object.values(IMPLS).map((i) => ['tech/' + i.id, 'metric/' + i.metric])];
  const pos = {};
  cols.forEach(([k, , items], c) => items.forEach((it, r) => { pos[k + '/' + it.id] = { x: c * 216 + 8, y: r * 52 + 40, it, k }; }));
  const sel = kind ? kind + '/' + decodeURIComponent(id) : null;
  const reach = (from, dir) => { const seen = new Set([from]); const todo = [from]; while (todo.length) { const n = todo.pop(); edges.forEach(([a, b]) => { const next = dir > 0 ? (a === n ? b : null) : (b === n ? a : null); if (next && !seen.has(next)) { seen.add(next); todo.push(next); } }); } return seen; };
  const down = sel ? reach(sel, 1) : new Set(); const up = sel ? reach(sel, -1) : new Set();
  const lit = (n) => !sel || down.has(n) || up.has(n);
  const height = Math.max(...cols.map(([, , items]) => items.length)) * 52 + 60;
  const impacted = sel ? [...down].filter((n) => n !== sel).map((n) => pos[n]).filter(Boolean) : [];
  const groups = sel ? [...new Set(S.grants.filter((g) => impacted.some((p) => p.k === 'metric' && (g.metrics === '*' || g.metrics.includes(p.it.id)))).map((g) => g.to))] : [];
  page('model', `${crumb(['建模', '#/model'], '血缘与影响')}<h1>血缘与影响</h1>
    <p class="lede">点任何一个节点：它的上游（它依赖谁）和下游（改了它会影响谁）会亮起来。虚线框是还没发布的。</p>
    <svg class="graph lineage" viewBox="0 0 1090 ${height}" style="height:${height}px">
      ${cols.map(([, name], c) => `<text x="${c * 216 + 8}" y="18" class="head">${name}</text>`).join('')}
      ${edges.map(([a, b]) => (pos[a] && pos[b] ? `<line x1="${pos[a].x + 188}" y1="${pos[a].y + 18}" x2="${pos[b].x}" y2="${pos[b].y + 18}" class="${sel && lit(a) && lit(b) && ((down.has(a) && down.has(b)) || (up.has(a) && up.has(b))) ? 'on' : sel ? 'dim' : ''}"/>` : '')).join('')}
      ${Object.entries(pos).map(([n, p]) => `<a href="#/model/lineage/${p.k}/${encodeURIComponent(p.it.id)}"><rect x="${p.x}" y="${p.y}" width="188" height="36" class="${n === sel ? 'sel' : lit(n) ? (sel ? 'on' : '') : 'dim'} ${p.it.live ? '' : 'draft'}"/><text x="${p.x + 94}" y="${p.y + 23}" text-anchor="middle" class="${lit(n) ? '' : 'dim'}">${p.it.name}</text></a>`).join('')}</svg>
    ${sel ? `<h2>改动 <span class="mono">${pos[sel].it.name}</span> 会影响</h2>${impacted.length ? `<table><tr><th>种类</th><th>哪些</th></tr>
      ${cols.map(([k, name]) => { const hit = impacted.filter((p) => p.k === k); return hit.length ? `<tr><td>${name}</td><td>${hit.map((p) => `<span class="tag mono">${p.it.name}</span>`).join('')}</td></tr>` : ''; }).join('')}
      <tr><td>被授予这些指标的人</td><td>${groups.map((g) => `<span class="tag">${g}</span>`).join('') || '—'}</td></tr>
      <tr><td>需要重跑的数据检查</td><td>${impacted.some((p) => p.k === 'tech') ? '粒度、关联键、对账基准、与主实现对账' : '—'}</td></tr></table>` : '<p class="muted">没有下游。</p>'}` : ''}`);
}

// ---------------------------------------------------------------- actions

Object.assign(A, {
  set(key, path, value, field) {
    const draft = S.drafts[key]; const parts = path.split('.');
    let at = draft.data; parts.slice(0, -1).forEach((p) => { at = at[p]; });
    at[parts[parts.length - 1]] = value; wrote(draft, field); route();
  },
  del(key, list, index, field) { S.drafts[key].data[list].splice(index, 1); wrote(S.drafts[key], field); route(); },
  grain(key, column, on) { const d = S.drafts[key]; d.data.grain = on ? [...d.data.grain, column] : d.data.grain.filter((c) => c !== column); wrote(d, '粒度'); route(); },
  addField(key, column) { const d = S.drafts[key]; const c = col(d.data, column); d.data.fields.push({ name: column.replace(/^_+/, ''), col: column, type: /time/.test(c.t) ? 'time' : 'string', dim: '' }); wrote(d, '字段 ' + column); route(); },
  addMeasure(key) { const d = S.drafts[key]; d.data.measures.push({ name: 'measure_' + (d.data.measures.length + 1), agg: 'sum', col: '', additive: true }); wrote(d, '度量'); route(); },
  addJoin(key) { const d = S.drafts[key]; const to = Object.keys(DATASETS).find((x) => x !== d.id); d.data.joins.push({ to, key: (TABLES[d.data.table].cols.find((c) => c.ref) || TABLES[d.data.table].cols[0]).n, card: 'many_to_one' }); wrote(d, '关联'); route(); },
  addMandatory(key) { const d = S.drafts[key]; d.data.mandatory.push({ col: TABLES[d.data.table].cols[0].n, op: 'equals', value: '' }); wrote(d, '强制过滤'); route(); },
  dimAdd(key) { const v = document.getElementById('dv').value.trim(); const n = document.getElementById('dn').value.trim(); if (!v || !n) return toast('取值和显示名都要填'); S.drafts[key].data.values[v] = n; wrote(S.drafts[key], '取值'); route(); },
  dimDrop(key, value) { delete S.drafts[key].data.values[value]; wrote(S.drafts[key], '取值'); route(); },
  viewPath(key, pk, on) { const d = S.drafts[key]; d.data.paths = on ? [...d.data.paths, { path: pk.split('.'), measures: [], fields: [] }] : d.data.paths.filter((p) => p.path.join('.') !== pk); wrote(d, '取用'); route(); },
  viewTake(key, pk, list, name, on) { const d = S.drafts[key]; const p = d.data.paths.find((x) => x.path.join('.') === pk); p[list] = on ? [...p[list], name] : p[list].filter((x) => x !== name); wrote(d, '取用'); route(); },
  newDataset(table, withAgent) {
    const id = table.split('.')[1].replace(/^ins_/, '') + '_rows';
    const draft = draftOf('dataset', id, { id, name: '', table, source: TABLES[table].source, since: null, version: 1, grain: [], timeField: '', fields: [], measures: [], joins: [], mandatory: [], timeRequired: false });
    if (withAgent) { draft.agent.asked = true; TABLES[table].cols.filter((c) => !c.sensitive && !c.key && c.t !== 'double' && !/decimal/.test(c.t)).forEach((c) => draft.data.fields.push({ name: c.n === '__time' ? 'paid_at' : c.n === 'line_cd' ? 'line_of_business' : c.n, col: c.n, type: /time/.test(c.t) ? 'time' : 'string', dim: c.n === '__time' ? TIME.id : c.n === 'payment_type' ? 'payment_kind' : '' })); toast('智能体读了表结构和画像，起草了字段，并给出建议'); }
    location.hash = `#/edit/dataset/${id}`;
  },
  newAsset(kind) {
    if (kind === 'dataset') { location.hash = '#/model/sources'; return toast('数据集从一张表开始：先选表'); }
    if (kind === 'metric') return A.newMetric();
    if (kind === 'tech') return A.newTech();
    const id = { dimension: 'new_dimension', view: 'new_view', baseline: 'new_baseline' }[kind];
    draftOf(kind, id, { dimension: { id, name: '', type: 'categorical', owner: me().name, since: null, values: {} }, view: { id, name: '', root: 'payment_rows', since: null, version: 1, paths: [] }, baseline: { id, metric: 'paid_losses', source: '', since: null, tolerance: 0.001, rows: [] } }[kind]);
    location.hash = `#/edit/${kind}/${id}`;
  },
  toChange(key) {
    const draft = S.drafts[key]; const [kind, id] = key.split('/');
    let cu = S.changes.find((c) => c.assets.some((a) => a.kind === kind && a.id === id) && c.state !== 'released');
    if (!cu) {
      cu = S.changes.find((c) => c.by === S.user && c.state === 'draft' && c.fresh);
      if (!cu) { cu = { id: 'CU-' + S.nextCu++, title: `${draft.isNew ? '新增' : '修订'}${KINDS[kind].name} ${draft.data.id}`, by: me().agent ? 'shentuo' : S.user, state: 'draft', origin: me().agent ? 'agent' : provSummary(draft).agent ? 'together' : 'person', why: '（写明为什么需要这个改动）', assets: [], checks: null, questions: [], talk: [], fresh: true }; S.changes.push(cu); }
      cu.assets.push({ kind, id, op: draft.isNew ? 'new' : 'edit' });
      (AGENT[kind].questions || []).filter(() => draft.agent.asked).forEach((text) => cu.questions.push({ text, answer: '', by: '' }));
    }
    if (cu.state === 'validated') cu.state = 'draft';
    toast(`已保存到 ${cu.id} 的草稿`); location.hash = `#/change/${cu.id}/overview`;
  },
});
