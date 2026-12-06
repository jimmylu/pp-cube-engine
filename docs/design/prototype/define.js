'use strict';
// Defining metrics: the dictionary entry, its implementations, and what they are reconciled with.

/** A view as it is now: the draft if there is one, else the released one. */
const viewNow = (id) => (S.drafts['view/' + id] ? S.drafts['view/' + id].data : VIEWS[id]);

// ---------------------------------------------------------------- business metric

EDITORS.metric = (draft) => {
  const d = draft.data; const key = 'metric/' + draft.id;
  const area = (path, field, rows = 3) => `<textarea rows="${rows}" onchange="A.set('${key}','${path}',this.value,'${field}')">${esc(d[path])}</textarea>`;
  return {
    lede: '业务指标是字典里的一条，用文字写给人看：它是什么、不含什么、怎么算。这里不选表，也不写 SQL；它怎么算出来，是技术指标的事。',
    form: `${fieldRow('名称', input(key, 'name', d.name, '名称'), draft)}
      ${fieldRow('id（发布后不能改）', input(key, 'id', d.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}
      ${fieldRow('定义', area('definition', '定义'), draft)}
      ${fieldRow('文字公式', area('formula', '文字公式', 2), draft)}
      <div class="cols">${fieldRow('单位', input(key, 'unit', d.unit, '单位'), draft)}${fieldRow('负责人', input(key, 'owner', d.owner, '负责人'), draft)}</div>`,
    side: `<h3>它的实现</h3>${Object.values(IMPLS).filter((i) => i.metric === d.id).map((i) => `<a class="tag mono" href="#/edit/tech/${i.id}">${i.id} · ${ROLE[i.role]}</a>`).join('') || '<p class="muted">还没有技术指标实现它。没有实现的业务指标可以发布进字典，但问不出数字。</p>'}`,
    openText: true,
  };
};
ISSUES.metric = (d) => {
  const out = [];
  if (!ID_RE.test(d.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!(d.name || '').trim()) out.push({ tier: 1, field: '名称', text: '需要一个名称' });
  if ((d.definition || '').trim().length < 10) out.push({ tier: 1, field: '定义', text: '太短：用一两句话说清它是什么、不含什么' });
  if (!(d.formula || '').trim()) out.push({ tier: 1, field: '文字公式', text: '用文字写出公式，给读的人看' });
  if (!(d.unit || '').trim()) out.push({ tier: 1, field: '单位', text: '需要单位' });
  if (!(d.owner || '').trim()) out.push({ tier: 1, field: '负责人', text: '需要一位负责人' });
  Object.values(METRICS).filter((m) => m.id !== d.id && d.name && [...d.name].filter((ch) => m.name.includes(ch)).length >= 2)
    .forEach((m) => out.push({ tier: 2, hint: true, field: '名称', text: `字典里已有相近的条目「${m.name}」（${m.id}）。确认不是同一个指标。` }));
  return out;
};
TEXT.metric = (d) => [`id: ${d.id}`, `version: ${d.version || 1}`, `name: ${d.name}`, `definition: ${d.definition}`, `formula: ${d.formula}`, `unit: ${d.unit}`, `precision: ${d.precision || 0}`, `owner: ${d.owner}`, `synonyms: [${(d.synonyms || []).join(', ')}]`];

// ---------------------------------------------------------------- technical metric

function techFacts(t) {
  const view = viewNow(t.view) || { paths: [], root: '' };
  const members = viewMembers(view);
  const root = datasetNow(view.root) || { id: '?', measures: [] };
  const paid = (root.measures.find((m) => m.name === 'paid') || { col: 'paid_amount' }).col;
  const filter = t.filterValue ? `[payment_kind equals ${t.filterValue}]` : '';
  const definition = t.type === 'ratio' ? `sum(${root.id}.${paid})${filter} / count(claim_rows) by payment_date` : `sum(${root.id}.${paid})${filter} by payment_date`;
  const primary = Object.values(IMPLS).find((i) => i.metric === t.metric && i.role === 'primary' && i.id !== t.id);
  const differences = [];
  if (t.role === 'alternative' && primary) {
    const theirs = (viewNow(primary.view) || {}).root;
    if (theirs !== view.root) differences.push({ logic: false, text: `数据集不同：${view.root}，而不是 ${theirs}。位置上的差异，交给“与主实现对账”的数据检查。` });
    if (filter && !primary.definition.includes(filter)) differences.push({ logic: true, text: `多了一个过滤：赔付类型为${label('payment_kind', t.filterValue)}。这是逻辑上的差异。` });
  }
  const dims = [...new Set(members.fields.map((f) => f.dim).filter((x) => x && x !== TIME.id))];
  return { definition, differences, primary, members, dims };
}
EDITORS.tech = (draft) => {
  const t = draft.data; const key = 'tech/' + draft.id;
  if (!t.type) { t.type = t.kind === 'ratio' ? 'ratio' : 'simple'; t.filterValue = t.kind === 'ratio' ? 'INDEMNITY' : ''; }
  const facts = techFacts(t);
  const views = Object.keys({ ...VIEWS, ...Object.fromEntries(Object.values(S.drafts).filter((x) => x.kind === 'view').map((x) => [x.id, 1])) });
  return {
    lede: '技术指标是一个业务指标的实现：在一个分析视图提供的度量上配置。只能选视图里有的东西，所以写不出一个编译不了的定义。',
    form: `${fieldRow('id', input(key, 'id', t.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}
      <div class="cols">${fieldRow('实现哪个业务指标', pick(key, 'metric', t.metric, Object.values(METRICS).map((m) => [m.id, `${m.name} v${m.version}`]), '实现'), draft, '实现')}
        ${fieldRow('分析视图', pick(key, 'view', t.view, views.map((v) => [v, v]), '分析视图'), draft, '分析视图')}</div>
      <div class="cols">${fieldRow('类型', pick(key, 'type', t.type, [['simple', '简单：一个度量'], ['ratio', '比率：两个度量相除']], '输入'), draft, '输入')}
        ${fieldRow('输入上的过滤（赔付类型）', pick(key, 'filterValue', t.filterValue, [['', '不过滤'], ['INDEMNITY', '只要赔款'], ['EXPENSE', '只要费用']], '输入'))}</div>
      <p class="muted">视图 <span class="mono">${t.view}</span> 提供的度量：${facts.members.measures.map((m) => `<span class="tag mono">${m.name}</span>`).join('') || '无'}</p>
      <h3>画像：它与别的实现有什么不同 ${provBadge(draft, '画像')}</h3>
      <div class="cols">${fieldRow('角色', pick(key, 'role', t.role, [['primary', '主实现'], ['alternative', '备选实现']], '画像'))}
        ${fieldRow('新鲜度', pick(key, 'freshness', t.freshness, [['daily', '每日'], ['intraday', '日内'], ['realtime', '实时']], '画像'))}</div>
      <div class="cols">${fieldRow('精确性', pick(key, 'exactness', t.exactness, [['exact', '精确'], ['approximate', '近似']], '画像'))}
        ${fieldRow('容差（近似时）', pick(key, 'tolerance', t.tolerance || '', [['', '—'], ['0.005', '0.5%'], ['0.02', '2%']], '画像'))}</div>
      <div class="cols">${fieldRow('覆盖时间：从哪个月起', pick(key, 'from', t.from || '', [['', '全部'], ...MONTHS.map((m) => [m, m + ' 起'])], '覆盖范围'), draft, '覆盖范围')}
        ${fieldRow('对账基准', pick(key, 'baseline', t.baseline || '', [['', '不指定'], ...Object.values(BASELINES).filter((b) => b.metric === t.metric).map((b) => [b.id, b.id])], '对账基准'), draft, '对账基准')}</div>
      ${fieldRow('偏差说明（与主实现有逻辑差异，或它是近似的，就要写）', `<textarea rows="2" onchange="A.set('${key}','deviation',this.value,'偏差说明')">${esc(t.deviation || '')}</textarea>`, draft, '偏差说明')}`,
    side: `<h3>有效定义 <span class="proto">随配置计算，不由人写</span></h3><div class="defn">${esc(facts.definition)}</div>
      <h3>与主实现的差异 <span class="proto">计算得出</span></h3>${facts.differences.length ? facts.differences.map((d) => `<div class="note ${d.logic ? 'bad' : ''}">${esc(d.text)}</div>`).join('') : '<p class="muted">没有，或者它就是主实现。</p>'}
      <h3>可以按哪些维度问</h3>${facts.dims.map((d) => `<span class="tag">${DIMS[d].name}</span>`).join('') || '<span class="muted">无</span>'}
      <h3>数据检查 <span class="proto">第 3 层，在引擎上</span></h3><table>
        <tr><td>试运行</td><td>按月取一行</td></tr>${t.baseline ? '<tr><td>对账基准</td><td>基准的每一行，容差内相等</td></tr>' : ''}${t.role === 'alternative' ? '<tr><td>与主实现对账</td><td>在重叠的时期和范围内逐月比较</td></tr>' : ''}</table>`,
  };
};
ISSUES.tech = (t) => {
  const out = []; const facts = techFacts(t);
  if (!ID_RE.test(t.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!viewNow(t.view)) out.push({ tier: 2, field: '分析视图', text: '这个视图不存在' });
  if (!facts.members.measures.some((m) => m.name === 'paid')) out.push({ tier: 2, field: '输入', text: `视图 ${t.view} 没有提供度量 paid` });
  if (t.type === 'ratio' && !facts.members.measures.some((m) => m.name === 'claim_count')) out.push({ tier: 2, field: '输入', text: `视图 ${t.view} 没有赔案件数这个度量，配置不了比率` });
  if (t.role === 'alternative' && !facts.primary) out.push({ tier: 2, field: '画像', text: '这个业务指标还没有主实现；第一个实现应当是主实现' });
  if (t.role === 'primary' && facts.primary) out.push({ tier: 2, field: '画像', text: `这个业务指标已有主实现 ${facts.primary.id}；一个版本只能有一个` });
  if (t.exactness === 'approximate' && !t.tolerance) out.push({ tier: 1, field: '画像', text: '近似的实现需要给出容差' });
  if (t.role === 'alternative' && facts.primary && facts.primary.freshness === t.freshness && facts.primary.exactness === t.exactness && facts.primary.view === t.view) out.push({ tier: 2, field: '画像', text: '第二个实现需要一个理由：它的画像（新鲜度、精确性、数据位置）要与主实现有所不同' });
  if (facts.differences.some((d) => d.logic) && !(t.deviation || '').trim()) out.push({ tier: 2, field: '偏差说明', text: '与主实现有逻辑上的差异：需要作者用文字说明偏差，才能提交' });
  return out;
};
TEXT.tech = (t) => [`id: ${t.id}`, 'version: 1', `implements: { metric: ${t.metric}, version: ${(METRICS[t.metric] || { version: 1 }).version} }`, `view: ${t.view}`,
  ...(t.type === 'ratio' ? ['type: ratio', `numerator: { name: paid${t.filterValue ? `, filter: [{ member: payment_type, operator: equals, values: [${t.filterValue}] }]` : ''} }`, 'denominator: claim_count'] : ['type: simple', t.filterValue ? `input: { name: paid, filter: [{ member: payment_type, operator: equals, values: [${t.filterValue}] }] }` : 'input: paid']),
  'agg_time_dimension: paid_at', `profile: { grain: detail, freshness: ${t.freshness}, exactness: ${t.exactness}${t.tolerance ? `, tolerance: ${t.tolerance}` : ''}, role: ${t.role} }`,
  ...(t.from || Object.keys(t.scope || {}).length ? [`coverage: { ${[t.from ? `from: ${t.from}-01` : '', Object.keys(t.scope || {}).length ? `scope: { ${Object.entries(t.scope).map(([k, v]) => `${k}: [${v.join(', ')}]`).join(', ')} }` : ''].filter(Boolean).join(', ')} }`] : []),
  `priority: ${t.priority || 0}`, ...(t.baseline ? [`baseline: { source: ${t.baseline}, tolerance: 0.001 }`] : []), ...(t.deviation ? [`deviation: ${t.deviation}`] : [])];

// ---------------------------------------------------------------- baseline

EDITORS.baseline = (draft) => {
  const b = draft.data; const key = 'baseline/' + draft.id;
  return {
    lede: '对账基准是有人信得过并抄下来的数：某个业务指标，在某个时期、某个切片上应该是多少。它不定义任何东西，只用来检验实现。切片用维度说，所以同一份基准可以检验不同视图上的多个实现。',
    form: `<div class="cols">${fieldRow('id', input(key, 'id', b.id, 'id', draft.isNew ? '' : 'disabled'), draft, 'id')}
        ${fieldRow('哪个业务指标', pick(key, 'metric', b.metric, Object.values(METRICS).map((m) => [m.id, m.name]), '业务指标'), draft, '业务指标')}</div>
      ${fieldRow('数字抄自哪里', input(key, 'source', b.source, '来源'), draft, '来源')}
      <div class="field"><label>期望值 ${provBadge(draft, '新增一行')}</label><table><tr><th>从</th><th>至</th><th>切片</th><th class="num">值</th><th></th></tr>
        ${b.rows.map((r, at) => `<tr><td class="mono">${r.from}</td><td class="mono">${r.to}</td><td>${Object.keys(r.slice).length ? Object.entries(r.slice).map(([k, v]) => `${dimName(k)}为${label(k, v)}`).join('，') : '（全部）'}</td><td class="num">${fmt(r.value)}</td><td><button class="btn ghost small" onclick="A.del('${key}','rows',${at},'期望值')">去掉</button></td></tr>`).join('')}</table></div>
      <div class="field"><label>从电子表格粘贴</label><textarea rows="2" placeholder="2026-01	2026-08	险种=财产险	750">${draft.agent.asked ? '2026-01	2026-08	险种=财产险	750' : ''}</textarea><p class="muted">粘贴之后，让智能体把每一行读成“时期、切片、值”，你逐行确认。</p></div>`,
    side: `<h3>谁用它对账</h3>${Object.values(IMPLS).filter((i) => i.baseline === b.id).map((i) => `<a class="tag mono" href="#/edit/tech/${i.id}">${i.id}</a>`).join('') || '<p class="muted">还没有技术指标指定它。</p>'}`,
  };
};
ISSUES.baseline = (b) => {
  const out = [];
  if (!ID_RE.test(b.id || '')) out.push({ tier: 1, field: 'id', text: '由小写字母、数字和下划线组成，以字母开头' });
  if (!(b.source || '').trim()) out.push({ tier: 1, field: '来源', text: '要写明数字抄自哪里：没有来源的期望值没法评审' });
  if (!b.rows.length) out.push({ tier: 1, field: '期望值', text: '至少要有一行' });
  b.rows.forEach((r) => Object.entries(r.slice).forEach(([k, v]) => { if (!DIMS[k]) out.push({ tier: 2, field: '切片', text: `维度 ${k} 不存在` }); else if (Object.keys(DIMS[k].values).length && !(v in DIMS[k].values)) out.push({ tier: 2, field: '切片', text: `${v} 不是维度「${DIMS[k].name}」列出的取值` }); }));
  return out;
};
TEXT.baseline = (b) => [`id: ${b.id}`, 'version: 1', `metric: ${b.metric}`, `source: ${b.source}`, 'rows:', ...b.rows.flatMap((r) => [`  - period: { from: ${r.from}-01, to: ${r.to}-28 }`, ...(Object.keys(r.slice).length ? [`    where: { ${Object.entries(r.slice).map(([k, v]) => `${k}: ${v}`).join(', ')} }`] : []), `    value: ${r.value}`])];

Object.assign(A, {
  newMetric() { draftOf('metric', 'new_metric', { id: 'new_metric', version: 1, name: '', definition: '', formula: '', unit: '', precision: 0, owner: me().name, synonyms: [] }); location.hash = '#/edit/metric/new_metric'; },
  newTech() { draftOf('tech', 'm_new', { id: 'm_new', metric: 'paid_losses', view: 'paid_stream', type: 'simple', filterValue: '', role: 'alternative', priority: -1, freshness: 'realtime', exactness: 'approximate', tolerance: '', from: '', scope: {}, dims: [], kind: 'sum', since: null, deviation: '' }); location.hash = '#/edit/tech/m_new'; },
});
