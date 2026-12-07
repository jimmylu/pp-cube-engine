'use strict';
// The editor of an asset: a form and its text, two views of one definition.
// What is edited is a draft; saving puts it into a change unit.

const EDITORS = {};
const input = (key, path, value, field, more = '') => `<input type="text" value="${esc(value)}" ${more} onchange="A.set('${key}','${path}',this.value,'${field}')">`;
const pick = (key, path, value, options, field) => `<select onchange="A.set('${key}','${path}',this.value,'${field}')">${options.map(([v, n]) => `<option value="${esc(v)}" ${String(value) === String(v) ? 'selected' : ''}>${esc(n)}</option>`).join('')}</select>`;
/** A mark beside what the assistant or an agent wrote and nobody has confirmed yet. Confirming is a person's act. */
function pv(draft, field) {
  const p = draft.prov[field];
  if (!p || p.by !== 'agent' || p.confirmed) return '';
  return `<span class="pv">${p.model ? '助手' : '智能体'}起草，待确认${p.conf && p.conf !== '高' ? ' · 把握' + p.conf : ''}${me().agent ? '' : ` <button class="btn link" onclick="A.confirm('${draft.kind}/${draft.id}','${field}')">确认</button>`}</span>`;
}
const fieldRow = (name, html, draft, field) => `<div class="field"><label>${name}${draft ? pv(draft, field || name) : ''}</label>${html}</div>`;
const detailsCode = (title, lines) => `<details class="fold"><summary>${title}</summary>${code(lines)}</details>`;
const describeField = (d, f) => { const c = col(d, f.col); return `${f.dim ? dimName(f.dim) + '。' : ''}取自 ${f.col}${c ? `，${c.distinct.toLocaleString()} 个不同取值` : ''}${c && c.sample ? `，如 ${c.sample}` : ''}。`; };

ROUTES.edit = function pageEdit(kind, id, mode = 'ui') {
  if (!KINDS[kind] || !EDITORS[kind] || !canEdit()) return ROUTES.catalog();
  if (!KINDS[kind].all()[id] && !S.drafts[kind + '/' + id]) return ROUTES.catalog(kind);
  const draft = draftOf(kind, id); const key = kind + '/' + id;
  const issues = issuesOf(kind, draft.data);
  const bad = issues.filter((i) => i.tier < 3 && !i.hint);
  const open = provSummary(draft).unconfirmed;
  const easy = Object.values(draft.prov).filter((p) => p.by === 'agent' && !p.confirmed && sure(p)).length;
  const cu = changeOf(kind, id);
  const editor = mode === 'yaml' ? null : EDITORS[kind](draft);
  const base = `#/edit/${kind}/${id}`;
  page('catalog', `${head({ path: crumb(['目录', '#/catalog'], [KINDS[kind].name, '#/catalog/' + kind], [id, assetHref(kind, id)], '编辑'),
    title: `${icon(KIND_ICON[kind])}${esc(draft.data.id || id)}`, mono: true, tags: `${tag(draft.isNew ? '新建' : '修改', 'amber')}${cu ? ` <a href="#/change/${cu.id}/overview">${cu.id}</a>` : ''}`,
    sub: `<span class="mono">${KINDS[kind].dir}/${draft.data.id || id}.yaml</span>`,
    actions: `<div class="seg"><a class="${mode === 'ui' ? 'on' : ''}" href="${base}/ui">界面</a><a class="${mode === 'yaml' ? 'on' : ''}" href="${base}/yaml">&lt;&gt; 文本</a></div>
      <button class="btn" id="save" ${bad.length ? 'disabled' : ''} onclick="A.toChange('${key}')">${cu ? '保存到 ' + cu.id : '放入变更'}</button>` })}
    ${open ? note(`<b>${open} 项</b>内容由助手起草，还没有人确认。未确认的内容不能提交评审。${open - easy ? `其中 ${open - easy} 项把握不高，要逐个确认。` : ''}${me().agent || !easy ? '' : ` <button class="btn ghost small" onclick="A.confirmAll('${key}')">确认把握高的（${easy}）</button>`}`, 'warn') : ''}
    ${mode === 'yaml' ? `<textarea class="text" id="text" rows="${Math.max(12, TEXT[kind](draft.data).length + (draft.data.unknown || []).length + 2)}" spellcheck="false" onchange="A.textSet('${key}',this.value)">${esc([...TEXT[kind](draft.data), ...(draft.data.unknown || []).map((k) => k + ': …')].join('\n'))}</textarea>
      <p class="hint">界面和文本是同一份定义的两种视图；被评审和发布的是文本。改这里，界面随之变。原型只读取顶层一行一值的键，列表和嵌套的部分在界面里改。</p>`
    : `<div class="split"><div>${editor.form}</div><aside>${editor.side || ''}</aside></div>`}
    <section class="problems"><div class="panel-h"><b>问题</b><span class="muted">${bad.length ? `${bad.length} 处挡着保存` : '第 1、2 层通过'}${issues.length - bad.length ? ` · ${issues.length - bad.length} 条提示` : ''}</span></div>
      ${issues.length ? `<table>${issues.map((i) => `<tr><td class="tier">${i.hint ? tag('提示') : tag('第 ' + i.tier + ' 层', i.tier < 3 ? 'red' : 'amber')}</td><td class="pf">${esc(i.field)}</td><td>${esc(i.text)}</td><td class="num">${canAssist() && i.tier < 3 && !i.hint ? `<button class="btn link" onclick="A.asstAsk('/修复')">修复</button>` : ''}</td></tr>`).join('')}</table>` : ''}</section>`, `编辑 ${id}`);
};

// ---------------------------------------------------------------- dimension

EDITORS.dimension = (draft) => {
  const d = draft.data; const key = 'dimension/' + draft.id;
  const used = Object.values(DATASETS).flatMap((ds) => ds.fields.filter((f) => f.dim === d.id).map((f) => `${ds.id}.${f.name}`));
  return {
    form: panel('属性', `<div class="grid2">${fieldRow('显示名', input(key, 'name', d.name, '名称'), draft, '名称')}${fieldRow('名称（发布后不能改）', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'))}</div>
      <div class="grid2">${fieldRow('类型', pick(key, 'type', d.type, [['categorical', '分类'], ['entity', '实体'], ['time', '时间']], '类型'), draft)}${fieldRow('取值在别处治理（主数据）', input(key, 'master', d.master || '', '主数据'), draft, '主数据')}</div>`)
      + panel('取值', `<table><tr><th>取值</th><th>显示为</th><th></th></tr>${Object.entries(d.values).map(([v, n]) => `<tr><td class="mono">${v}</td><td>${n}</td><td class="num"><button class="btn link" onclick="A.dimDrop('${key}','${v}')">移除</button></td></tr>`).join('')}
        <tr><td><input type="text" id="dv" placeholder="CODE"></td><td><input type="text" id="dn" placeholder="显示名"></td><td class="num"><button class="btn ghost small" onclick="A.dimAdd('${key}')">添加</button></td></tr></table>`, pv(draft, '取值')),
    side: panel('代表它的字段', used.map((u) => `<div class="mono">${u}</div>`).join('') || '<span class="muted">还没有字段代表它。</span>'),
  };
};

// ---------------------------------------------------------------- dataset

EDITORS.dataset = (draft) => {
  const d = draft.data; const key = 'dataset/' + draft.id;
  const table = TABLES[d.table] || { cols: [], rows: 0 };
  const cols = table.cols.map((c) => [c.n, `${c.n}（${c.t}）`]);
  const dimOptions = [['', '—'], [TIME.id, TIME.name], ...Object.values(DIMS).map((x) => [x.id, x.name])];
  const g = d.grain.length === 1 ? col(d, d.grain[0]) : null;
  const verdict = !d.grain.length ? '' : g ? (g.distinct === table.rows ? `<p class="hint good" id="grain-v">画像：${g.n} 在 ${table.rows.toLocaleString()} 行里有 ${g.distinct.toLocaleString()} 个不同取值，看起来唯一。</p>` : `<p class="hint bad" id="grain-v">画像：${g.n} 在 ${table.rows.toLocaleString()} 行里只有 ${g.distinct.toLocaleString()} 个不同取值，不能标识一行。</p>`) : '<p class="hint" id="grain-v">多列粒度：由“粒度”数据检查确认。</p>';
  const unused = table.cols.filter((c) => !d.fields.some((f) => f.col === c.n));
  const sugg = S.gen[key + '#fields'] || {};
  const others = Object.keys(DATASETS).filter((x) => x !== d.id).map((x) => [x, x]);
  const users = Object.values(VIEWS).filter((v) => v.paths.some((p) => p.path.includes(d.id)));
  return {
    form: panel('来源', `<div class="grid2">${fieldRow('显示名', input(key, 'name', d.name, '名称'), draft, '名称')}${fieldRow('名称', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'))}</div>
        ${fieldRow('表', pick(key, 'table', d.table, Object.keys(TABLES).map((n) => [n, `${n}（${TABLES[n].source}）`]), '表'), draft)}
        <div class="field"><label>粒度：哪些列标识一行${pv(draft, '粒度')}</label><div class="checks">${table.cols.filter((c) => !c.sensitive).map((c) => `<label><input type="checkbox" ${d.grain.includes(c.n) ? 'checked' : ''} onchange="A.grain('${key}','${c.n}',this.checked)"><span class="mono">${c.n}</span></label>`).join('')}</div>${verdict}</div>
        ${fieldRow('时间字段', pick(key, 'timeField', d.timeField, [['', '没有（维表）'], ...d.fields.filter((f) => f.type === 'time').map((f) => [f.name, f.name])], '时间字段'), draft, '时间字段')}`)
      + panel(`关联 <small>${d.joins.length}</small>`, d.joins.length ? `<table><tr><th>到</th><th>本表的列</th><th>基数</th><th>画像</th><th></th></tr>
        ${d.joins.map((j, at) => { const target = datasetNow(j.to); const ok = target && target.grain.length === 1; return `<tr><td>${pick(key, `joins.${at}.to`, j.to, others, '关联')}</td><td>${pick(key, `joins.${at}.key`, j.key, cols, '关联')}</td>
        <td>${pick(key, `joins.${at}.card`, j.card, [['many_to_one', '多对一'], ['one_to_one', '一对一']], '关联')}</td><td>${ok ? tag(`目标粒度是 ${target.grain[0]}`, 'green') : tag('需要关联键检查', 'amber')}</td>
        <td class="num"><button class="btn link" onclick="A.del('${key}','joins',${at},'关联')">移除</button></td></tr>`; }).join('')}</table>` : '<span class="muted">没有向外的关联。</span>', `<button class="btn ghost small" onclick="A.addJoin('${key}')">＋ 关联</button>`)
      + panel(`字段 <small>${d.fields.length}</small>`, `<table><tr><th>字段</th><th>列</th><th>代表维度</th><th>说明</th><th></th></tr>
        ${d.fields.map((f, at) => `<tr><td>${input(key, `fields.${at}.name`, f.name, '字段 ' + f.name)}</td><td class="mono muted">${f.col}</td><td>${pick(key, `fields.${at}.dim`, f.dim, dimOptions, '字段 ' + f.name)}${pv(draft, '字段 ' + f.name)}</td>
          <td>${sugg[f.name] && !f.desc ? `<span class="gen-inline">${esc(sugg[f.name])} <button class="btn link" title="采纳" onclick="A.genFieldTake('${key}','${f.name}',true)">采纳</button> <button class="btn link" title="忽略" onclick="A.genFieldTake('${key}','${f.name}',false)">忽略</button></span>` : input(key, `fields.${at}.desc`, f.desc || '', '字段 ' + f.name)}</td>
          <td class="num"><button class="btn link" onclick="A.del('${key}','fields',${at},'字段')">移除</button></td></tr>`).join('')}</table>
        <div class="unused">未使用的列：${unused.map((c) => (c.sensitive ? tag(c.n + ' 敏感', 'red') : `<button class="chip" onclick="A.addField('${key}','${c.n}')">＋ ${c.n}</button>`)).join(' ') || '<span class="muted">无</span>'}</div>`,
      canAssist() ? `<button class="btn ghost small" onclick="A.genFields('${key}')">生成说明</button>` : '')
      + panel(`度量 <small>${d.measures.length}</small>`, `${d.measures.length ? `<table><tr><th>度量</th><th>聚合</th><th>列</th><th>可加</th><th></th></tr>
        ${d.measures.map((m, at) => `<tr><td>${input(key, `measures.${at}.name`, m.name, '度量 ' + m.name)}${pv(draft, '度量 ' + m.name)}</td>
        <td>${pick(key, `measures.${at}.agg`, m.agg, [['sum', 'sum'], ['count', 'count'], ['count_distinct', 'count_distinct'], ['min', 'min'], ['max', 'max']], '度量 ' + m.name)}</td>
        <td>${m.agg === 'count' ? '<span class="muted">行</span>' : pick(key, `measures.${at}.col`, m.col, [['', '选择列'], ...cols], '度量 ' + m.name)}</td>
        <td><input type="checkbox" ${m.additive ? 'checked' : ''} onchange="A.set('${key}','measures.${at}.additive',this.checked,'度量 ${m.name}')"></td>
        <td class="num"><button class="btn link" onclick="A.del('${key}','measures',${at},'度量')">移除</button></td></tr>`).join('')}</table>` : '<span class="muted">没有度量。</span>'}
        <p class="hint">度量是一列的聚合，没有自由 SQL。</p>`, `<button class="btn ghost small" onclick="A.addMeasure('${key}')">＋ 度量</button>`)
      + panel('过滤', `${d.mandatory.length ? `<table><tr><th>列</th><th></th><th>值</th><th></th></tr>${d.mandatory.map((m, at) => `<tr><td>${pick(key, `mandatory.${at}.col`, m.col, cols, '强制过滤')}</td><td class="muted">等于</td><td>${input(key, `mandatory.${at}.value`, m.value, '强制过滤')}</td><td class="num"><button class="btn link" onclick="A.del('${key}','mandatory',${at},'强制过滤')">移除</button></td></tr>`).join('')}</table>` : '<span class="muted">没有强制过滤。</span>'}
        <p class="hint">强制过滤写进生成的 cube，任何查询都绕不开。${pv(draft, '强制过滤')}</p>
        <label class="inline"><input type="checkbox" ${d.timeRequired ? 'checked' : ''} onchange="A.set('${key}','timeRequired',this.checked,'查询限制')">查询必须给出时间范围${pv(draft, '查询限制')}</label>`, `<button class="btn ghost small" onclick="A.addMandatory('${key}')">＋ 过滤</button>`),
    side: panel('数据检查', `<table>${checksOf('dataset', d).map(([n, q]) => `<tr><td>${n}</td><td class="muted">${q}</td></tr>`).join('')}</table><p class="hint">第 3 层，提交后在引擎上运行。</p>`)
      + panel('被分析视图使用', users.map((v) => assetLink('view', v.id)).join(' ') || '<span class="muted">还没有。</span>')
      + panel('生成的 cube', code(PROJECT.dataset(d))),
  };
};

// ---------------------------------------------------------------- analysis view

EDITORS.view = (draft) => {
  const v = draft.data; const key = 'view/' + draft.id;
  const all = pathsFrom(v.root);
  const taken = (path) => v.paths.find((p) => p.path.join('.') === path.join('.'));
  const members = viewMembers(v);
  const clash = members.fields.filter((f) => f.dim && members.fields.filter((x) => x.dim === f.dim).length > 1);
  const nodes = [...new Set(all.flat())];
  const svg = `<svg class="graph" viewBox="0 0 ${Math.max(1, nodes.length) * 176} 60" style="width:${Math.max(1, nodes.length) * 176}px;height:60px">${nodes.map((n, i) => { const on = v.paths.some((p) => p.path.includes(n)); return `${i ? `<path d="M${i * 176 - 24} 30h28" class="${on ? 'on' : ''}"/><text x="${i * 176 - 10}" y="24" text-anchor="middle" class="head">n:1</text>` : ''}<rect x="${i * 176 + 4}" y="12" width="148" height="36" rx="3" class="${on ? 'sel' : ''}"/><text x="${i * 176 + 12}" y="27">${n}</text><text x="${i * 176 + 12}" y="41" class="head">${(datasetNow(n) || {}).name || ''}</text>`; }).join('')}</svg>`;
  const techs = Object.values(IMPLS).filter((i) => i.view === v.id);
  const roots = [...new Set([...Object.keys(DATASETS), ...Object.values(S.drafts).filter((x) => x.kind === 'dataset').map((x) => x.id)])];
  const miss = Object.values(DIMS).filter((x) => !members.fields.some((f) => f.dim === x.id));
  return {
    form: panel('来源', `<div class="grid2">${fieldRow('显示名', input(key, 'name', v.name, '名称'), draft, '名称')}${fieldRow('名称', input(key, 'id', v.id, 'id', draft.isNew ? '' : 'disabled'))}</div>
        ${fieldRow('根数据集：度量所在的事实', pick(key, 'root', v.root, roots.map((x) => [x, x]), '根数据集'), draft, '根数据集')}<div class="scroll">${svg}</div>`)
      + panel(`关联路径 <small>${v.paths.length} / ${all.length}</small>`, all.map((path) => { const p = taken(path); const d = datasetNow(path[path.length - 1]); const pk = path.join('.'); return `<div class="path ${p ? 'on' : ''}">
        <label class="inline"><input type="checkbox" ${p ? 'checked' : ''} onchange="A.viewPath('${key}','${pk}',this.checked)"><span class="mono">${path.join(' → ')}</span></label>
        ${p ? `<div class="checks">${d.measures.map((m) => `<label><input type="checkbox" ${p.measures.includes(m.name) ? 'checked' : ''} onchange="A.viewTake('${key}','${pk}','measures','${m.name}',this.checked)"><span class="mono">${m.name}</span>${tag('度量', 'blue')}</label>`).join('')}
          ${d.fields.filter((f) => f.dim).map((f) => `<label><input type="checkbox" ${p.fields.includes(f.name) ? 'checked' : ''} onchange="A.viewTake('${key}','${pk}','fields','${f.name}',this.checked)"><span class="mono">${f.name}</span><span class="muted">${dimName(f.dim)}</span></label>`).join('')}</div>` : ''}</div>`; }).join(''), pv(draft, '取用')),
    side: panel(`成员 <small>${members.measures.length + members.fields.length}</small>`, `<table id="members">${members.measures.map((m) => `<tr><td class="mono">${m.name}</td><td>${tag('度量', 'blue')}</td></tr>`).join('')}
        ${members.fields.map((f) => `<tr><td class="mono">${f.name}</td><td class="muted">${f.dim ? dimName(f.dim) : '—'}${clash.includes(f) ? ' ' + tag('重复', 'red') : ''}</td></tr>`).join('')}</table>
        ${miss.length ? `<p class="hint bad">到不了：<span class="unreach">${miss.map((x) => x.name).join('、')}</span>。不能按它们询问，范围按它们限定的人不能使用。</p>` : '<p class="hint">全部维度都到得了。<span class="unreach"></span></p>'}`)
      + panel('技术指标', techs.map((t) => assetLink('tech', t.id)).join(' ') || '<span class="muted">还没有。</span>')
      + panel('生成的 view', code(PROJECT.view(v))),
  };
};

// ---------------------------------------------------------------- business metric

EDITORS.metric = (draft) => {
  const d = draft.data; const key = 'metric/' + draft.id;
  const area = (path, field, rows = 3) => `<textarea rows="${rows}" onchange="A.set('${key}','${path}',this.value,'${field}')">${esc(d[path])}</textarea>`;
  const impls = Object.values(IMPLS).filter((i) => i.metric === d.id);
  return {
    form: panel('字典条目', `<div class="grid2">${fieldRow('显示名', input(key, 'name', d.name, '名称'), draft, '名称')}${fieldRow('名称（发布后不能改）', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'))}</div>
      ${fieldRow('定义', area('definition', '定义'), draft)}${fieldRow('文字公式', area('formula', '文字公式', 2), draft)}
      <div class="grid2">${fieldRow('单位', input(key, 'unit', d.unit, '单位'), draft)}${fieldRow('负责人', input(key, 'owner', d.owner, '负责人'), draft)}</div>
      <label class="inline"><input type="checkbox" id="restricted" ${d.restricted ? 'checked' : ''} onchange="A.set('${key}','restricted',this.checked,'可见性')">受限：没有被授予的人看不到它的名称和定义${pv(draft, '可见性')}</label>
      <p class="hint">只有文字，没有表和 SQL。它怎么算出来，是技术指标的事。</p>`),
    side: panel('实现', impls.map((i) => `<div>${assetLink('tech', i.id)} <span class="muted">${ROLE[i.role]}</span></div>`).join('') || '<span class="muted">还没有技术指标实现它。</span>'),
  };
};

// ---------------------------------------------------------------- technical metric

EDITORS.tech = (draft) => {
  const t = draft.data; const key = 'tech/' + draft.id;
  if (!t.type) { t.type = t.kind === 'ratio' ? 'ratio' : 'simple'; t.filterValue = t.kind === 'ratio' ? 'INDEMNITY' : ''; }
  const facts = techFacts(t);
  const views = [...new Set([...Object.keys(VIEWS), ...Object.values(S.drafts).filter((x) => x.kind === 'view').map((x) => x.id)])];
  return {
    form: panel('实现', `${fieldRow('名称', input(key, 'id', t.id, 'id', draft.isNew ? '' : 'disabled'))}
        <div class="grid2">${fieldRow('业务指标', pick(key, 'metric', t.metric, Object.values(METRICS).map((m) => [m.id, `${m.name} v${m.version}`]), '实现'), draft, '实现')}
          ${fieldRow('分析视图', pick(key, 'view', t.view, views.map((v) => [v, v]), '分析视图'), draft, '分析视图')}</div>
        <div class="grid2">${fieldRow('类型', pick(key, 'type', t.type, [['simple', '简单：一个度量'], ['ratio', '比率：两个度量相除']], '输入'), draft, '输入')}
          ${fieldRow('输入上的过滤（赔付类型）', pick(key, 'filterValue', t.filterValue, [['', '不过滤'], ['INDEMNITY', '只要赔款'], ['EXPENSE', '只要费用']], '输入'))}</div>
        <p class="hint">视图 <span class="mono">${t.view}</span> 提供的度量：${facts.members.measures.map((m) => `<span class="mono">${m.name}</span>`).join('、') || '无'}。只能选视图里有的。</p>`)
      + panel('画像', `<div class="grid2">${fieldRow('角色', pick(key, 'role', t.role, [['primary', '主实现'], ['alternative', '备选实现']], '画像'))}${fieldRow('新鲜度', pick(key, 'freshness', t.freshness, [['daily', '每日'], ['intraday', '日内'], ['realtime', '实时']], '画像'))}</div>
        <div class="grid2">${fieldRow('精确性', pick(key, 'exactness', t.exactness, [['exact', '精确'], ['approximate', '近似']], '画像'))}${fieldRow('容差（近似时）', pick(key, 'tolerance', t.tolerance || '', [['', '—'], ['0.005', '0.5%'], ['0.02', '2%']], '画像'))}</div>`, pv(draft, '画像'))
      + panel('覆盖与对账', `<div class="grid2">${fieldRow('覆盖时间', pick(key, 'from', t.from || '', [['', '全部'], ...MONTHS.map((m) => [m, m + ' 起'])], '覆盖范围'), draft, '覆盖范围')}
          ${fieldRow('对账基准', pick(key, 'baseline', t.baseline || '', [['', '不指定'], ...Object.values(BASELINES).filter((b) => b.metric === t.metric).map((b) => [b.id, b.id])], '对账基准'), draft, '对账基准')}</div>
        ${fieldRow('偏差说明', `<textarea rows="2" id="deviation" placeholder="与主实现有逻辑差异，或它是近似的，就要写" onchange="A.set('${key}','deviation',this.value,'偏差说明')">${esc(t.deviation || '')}</textarea>`, draft, '偏差说明')}`),
    side: panel('有效定义', `<div class="mono" id="effective">${esc(facts.definition)}</div><p class="hint">随配置计算，不由人写。</p>`)
      + panel('与主实现的差异', facts.differences.length ? facts.differences.map((d) => `<p class="hint ${d.logic ? 'bad' : ''} diffline">${esc(d.text)}</p>`).join('') : '<span class="muted">没有，或它就是主实现。</span>')
      + panel('可按维度', facts.dims.map((d) => assetLink('dimension', d)).join(' ') || '<span class="muted">无</span>')
      + panel('数据检查', `<table>${checksOf('tech', t).map(([n, q]) => `<tr><td>${n}</td><td class="muted">${q}</td></tr>`).join('')}</table>`),
  };
};

// ---------------------------------------------------------------- baseline

EDITORS.baseline = (draft) => {
  const b = draft.data; const key = 'baseline/' + draft.id;
  return {
    form: panel('属性', `<div class="grid2">${fieldRow('名称', input(key, 'id', b.id, 'id', draft.isNew ? '' : 'disabled'))}${fieldRow('业务指标', pick(key, 'metric', b.metric, Object.values(METRICS).map((m) => [m.id, m.name]), '业务指标'), draft, '业务指标')}</div>
        ${fieldRow('数字抄自哪里', input(key, 'source', b.source, '来源'), draft, '来源')}`)
      + panel(`期望值 <small>${b.rows.length}</small>`, `<table><tr><th>从</th><th>至</th><th>切片</th><th class="num">值</th><th></th></tr>
        ${b.rows.map((r, at) => `<tr><td class="mono">${r.from}</td><td class="mono">${r.to}</td><td>${Object.keys(r.slice).length ? Object.entries(r.slice).map(([k, v]) => `${dimName(k)}为${label(k, v)}`).join('，') : '全部'}</td><td class="num">${fmt(r.value)}</td><td class="num"><button class="btn link" onclick="A.del('${key}','rows',${at},'期望值')">移除</button></td></tr>`).join('')}</table>
        <div class="field"><label>从电子表格粘贴</label><textarea rows="2" placeholder="2026-01	2026-08	险种=财产险	750"></textarea></div>
        <p class="hint">粘贴后用助手的 /起草 读成行，逐行采纳。</p>`, pv(draft, '新增一行')),
    side: panel('用它对账的技术指标', Object.values(IMPLS).filter((i) => i.baseline === b.id).map((i) => assetLink('tech', i.id)).join(' ') || '<span class="muted">还没有。</span>'),
  };
};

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
  /** In place: a description for each field, each to accept or ignore. */
  genFields(key) { const d = S.drafts[key].data; S.gen[key + '#fields'] = Object.fromEntries(d.fields.filter((f) => !f.desc).map((f) => [f.name, describeField(d, f)])); route(); },
  genFieldTake(key, name, yes) {
    const draft = S.drafts[key]; const sugg = S.gen[key + '#fields'];
    if (yes) { draft.data.fields.find((f) => f.name === name).desc = sugg[name]; draft.prov['字段 ' + name] = byAssistant({ confirmed: me().name }); }
    delete sugg[name]; route();
  },
  /** A dataset starts from a table. With the assistant, the columns that can be fields are taken first. */
  newDataset(table, withAssistant, ask) {
    const id = table.split('.')[1].replace(/^ins_/, '') + '_rows';
    const draft = draftOf('dataset', id, { id, name: '', table, source: TABLES[table].source, since: null, version: 1, grain: [], timeField: '', fields: [], measures: [], joins: [], mandatory: [], timeRequired: false });
    if (withAssistant && !draft.data.fields.length) TABLES[table].cols.filter((c) => !c.sensitive && !c.key && c.t !== 'double' && !/decimal/.test(c.t)).forEach((c) => draft.data.fields.push({ name: c.n === '__time' ? 'paid_at' : c.n === 'line_cd' ? 'line_of_business' : c.n, col: c.n, type: /time/.test(c.t) ? 'time' : 'string', dim: c.n === '__time' ? TIME.id : c.n === 'payment_type' ? 'payment_kind' : '' }));
    location.hash = `#/edit/dataset/${id}`;
    if (withAssistant && ask !== false && canAssist()) A.asstAsk('/起草');
    return id;
  },
  newAsset(kind) {
    if (kind === 'dataset') { location.hash = '#/catalog/source'; return toast('数据集从一张表开始：先选表，再“创建”'); }
    const id = { dimension: 'new_dimension', view: 'new_view', baseline: 'new_baseline', metric: 'new_metric', tech: 'm_new' }[kind];
    draftOf(kind, id, {
      dimension: { id, name: '', type: 'categorical', owner: me().name, since: null, values: {} },
      view: { id, name: '', root: 'payment_rows', since: null, version: 1, paths: [] },
      baseline: { id, metric: 'paid_losses', source: '', since: null, tolerance: 0.001, rows: [] },
      metric: { id, version: 1, name: '', definition: '', formula: '', unit: '', precision: 0, owner: me().name, synonyms: [] },
      tech: { id, metric: 'paid_losses', view: 'paid_stream', type: 'simple', filterValue: '', role: 'alternative', priority: -1, freshness: 'realtime', exactness: 'approximate', tolerance: '', from: '', scope: {}, dims: [], kind: 'sum', since: null, deviation: '' },
    }[kind]);
    location.hash = `#/edit/${kind}/${id}`;
  },
  confirm(key, field) { S.drafts[key].prov[field].confirmed = me().name; route(); },
  /** Confirms together what the assistant was sure of. What it was less sure of is left, to be read one by one. */
  confirmAll(key) {
    const open = Object.values(S.drafts[key].prov).filter((p) => p.by === 'agent' && !p.confirmed);
    open.filter(sure).forEach((p) => { p.confirmed = me().name; });
    const left = open.filter((p) => !p.confirmed).length;
    toast(left ? `已确认 ${open.length - left} 项；还有 ${left} 项把握不高，要逐个确认` : `已确认 ${open.length} 项`); route();
  },
  /** The text of an asset, edited: what changed goes into the draft, and the form follows. */
  textSet(key, text) {
    const draft = S.drafts[key];
    const changed = applyText(draft.kind, draft.data, text);
    if (changed) wrote(draft, '文本');
    toast(draft.data.unknown ? `文本里有契约不认识的键：${draft.data.unknown.join('、')}` : changed ? `已从文本更新 ${changed} 处` : '没有可读取的改动'); route();
  },
  /** A whole text pasted or uploaded becomes a draft of its kind. */
  importDialog(kind) {
    document.getElementById('drawer').innerHTML = `<div class="veil" onclick="A.closeDrawer()"></div><div class="drawer"><div class="drawer-h"><b>导入${KINDS[kind].name}的文本</b><button class="x" onclick="A.closeDrawer()">${icon('x')}</button></div><div class="drawer-b">
      <p class="hint">粘贴一份资产文件的内容。它成为一份草稿，照常校验，照常经变更单元发布。</p>
      <div class="field"><textarea class="text" id="import-text" rows="12" spellcheck="false">id: reopened_claims\nname: 重开赔案数\ndefinition: 在一段时期内，结案后又被重新打开的赔案件数。\nformula: 重开赔案数 = 时期内重开的赔案件数\nunit: 件\nowner: ${me().name}</textarea></div>
      <button class="btn" onclick="A.importText('${kind}')">成为草稿</button></div></div>`;
  },
  importText(kind) {
    const text = document.getElementById('import-text').value;
    const id = (/^id:\s*(\S+)/m.exec(text) || [])[1];
    if (!id || !ID_RE.test(id)) return toast('文本里要有一个合法的 id');
    if (KINDS[kind].all()[id] || S.drafts[kind + '/' + id]) return toast(`${id} 已经存在`);
    A.newAsset(kind); const made = { dimension: 'new_dimension', view: 'new_view', baseline: 'new_baseline', metric: 'new_metric', tech: 'm_new' }[kind];
    const draft = S.drafts[kind + '/' + made]; delete S.drafts[kind + '/' + made];
    Object.assign(draft, { id }); draft.data.id = id; S.drafts[kind + '/' + id] = draft;
    applyText(kind, draft.data, text); wrote(draft, '文本');
    A.closeDrawer(); location.hash = `#/edit/${kind}/${id}`; route();
  },
  toChange(key) {
    const draft = S.drafts[key]; const [kind, id] = key.split('/');
    let cu = changeOf(kind, id);
    if (!cu) {
      cu = S.changes.find((c) => c.by === S.user && c.state === 'draft' && c.fresh);
      if (!cu) { cu = { id: 'CU-' + S.nextCu++, title: `${draft.isNew ? '新增' : '修订'}${KINDS[kind].name} ${draft.data.id}`, by: me().agent ? 'shentuo' : S.user, state: 'draft', origin: me().agent ? 'agent' : provSummary(draft).agent ? 'together' : 'person', why: '（写明为什么需要这个改动）', assets: [], checks: null, questions: [], talk: [], fresh: true }; S.changes.push(cu); }
      cu.assets.push({ kind, id, op: draft.isNew ? 'new' : 'edit' });
      if (draft.agent.asked) (AGENT[kind].questions || []).forEach((text) => cu.questions.push({ text, answer: '', by: '' }));
    }
    if (cu.state === 'validated') cu.state = 'draft';
    toast(`已保存到 ${cu.id} 的草稿`); location.hash = `#/change/${cu.id}/overview`;
  },
});
