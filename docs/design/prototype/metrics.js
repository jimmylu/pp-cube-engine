'use strict';
// Asking: finding a metric, understanding it, composing a query, and what a
// number rests on. A query is structured; nothing here is asked in words.

ROUTES.metrics = function pageMetrics() {
  const person = viewer();
  const all = metricsIn();
  const mine = all.filter((m) => scopesOf(person, m.id) !== undefined);
  // A restricted metric is not listed for those it is not granted to: its name alone would tell.
  const others = all.filter((m) => scopesOf(person, m.id) === undefined && !m.restricted);
  const dimsOf = (m) => [...new Set(implsOf(m.id).flatMap((i) => i.dims))].map((d) => DIMS[d].name).join('、');
  page('metrics', `${head({ title: '指标', sub: `版本 ${S.effective} 的业务指标。`, actions: '<a class="btn ghost" href="#/history">查询历史</a>' })}
    ${mine.length ? `<table id="granted"><tr><th>指标</th><th>定义</th><th>单位</th><th>负责人</th><th class="num">实现</th><th>可按维度</th><th>我的范围</th></tr>
      ${mine.map((m) => `<tr><td><a class="ref" href="#/metric/${m.id}/overview">${icon('book')}${m.name}</a><div class="mono muted">${m.id}</div></td><td class="wrap">${esc(m.definition)}</td><td>${m.unit}</td><td>${m.owner}</td><td class="num">${implsOf(m.id).length}</td><td>${dimsOf(m)}</td><td>${esc(scopeText(scopesOf(person, m.id)))}</td></tr>`).join('')}</table>` : empty('你在这条业务线上没有被授予任何指标。')}
    ${others.length ? `<h2>未授予</h2><table id="locked"><tr><th>指标</th><th>定义</th><th>负责人</th><th></th></tr>
      ${others.map((m) => { const asked = S.requests.find((r) => r.metric === m.id && PEOPLE[r.who] === person && r.state === 'open'); return `<tr><td>${m.name}<div class="mono muted">${m.id}</div></td><td class="wrap">${esc(m.definition)}</td><td>${m.owner}</td>
        <td class="num">${asked ? tag('已申请，等域负责人处理', 'amber') : S.viewAs ? '' : `<button class="btn ghost small" onclick="A.request('${m.id}')">申请访问</button>`}</td></tr>`; }).join('')}</table>
      <p class="hint">未授予的指标只显示名称和定义，不显示任何数据。</p>` : ''}`, '指标');
};

ROUTES.metric = function pageMetric(id, tab = 'overview') {
  const metric = METRICS[id];
  const person = viewer();
  const scopes = metric && scopesOf(person, id);
  if (!metric || scopes === undefined || !implsOf(id).length) return page('metrics', `${head({ title: '没有这个指标', sub: '它不存在，或者没有授予你。', actions: '<a class="btn ghost" href="#/metrics">回到指标</a>' })}`);
  const impls = implsOf(id);
  let body = '';
  if (tab === 'overview') {
    body = `<div class="split"><div>${kv([['定义', esc(metric.definition)], ['文字公式', esc(metric.formula)], ['单位', `${metric.unit}，保留 ${metric.precision} 位小数`], ['同义词', metric.synonyms.map((s) => tag(s)).join(' ')]])}
      <h2>实现 <small>${impls.length}</small></h2><table><tr><th>实现</th><th>角色</th><th>新鲜度</th><th>精确性</th><th>覆盖</th></tr>${impls.map((i) => `<tr><td class="mono">${i.id}</td><td>${ROLE[i.role]}</td><td>${FRESH[i.freshness]}</td><td>${i.exactness === 'exact' ? '精确' : `近似 ±${i.tolerance * 100}%`}</td><td>${i.from ? i.from + ' 起' : '全部时期'}${Object.keys(i.scope).length ? '；' + esc(scopeWords(i.scope)) : ''}</td></tr>`).join('')}</table></div>
      <aside>${panel('关于', kv([['负责人', metric.owner], ['版本', `v${metric.version}`], ['生效于', S.effective], ['我的范围', `<b id="my-scope">${esc(scopeText(scopes))}</b>`]]))}</aside></div>`;
  } else if (tab === 'impl') {
    body = `<div class="grid2">${impls.map((impl) => panel(`<span class="mono">${impl.id}</span>`, `${kv([['它计算', `<span class="mono">${esc(impl.definition)}</span>`], ['分析视图', `<span class="mono">${impl.view}</span>`], ['新鲜度', FRESH[impl.freshness]], ['精确性', impl.exactness === 'exact' ? '精确' : `近似，容差 ${impl.tolerance * 100}%`],
      ['覆盖时间', impl.from ? impl.from + ' 起' : '全部'], ['覆盖范围', Object.keys(impl.scope).length ? esc(scopeWords(impl.scope)) : '全部'], ['可按维度', impl.dims.map((d) => DIMS[d].name).join('、')], ['优先级', impl.priority]])}
      ${impl.differences ? `<h3>与主实现的差异</h3>${impl.differences.map((d) => `<p class="hint">${esc(d)}</p>`).join('')}<h3>作者的说明</h3><p>${esc(impl.deviation)}</p>` : ''}`, tag(ROLE[impl.role], impl.role === 'primary' ? 'blue' : ''))).join('')}</div>
      ${impls.length > 1 ? '<p class="hint">多个实现算的是同一个口径。询问时由服务按规则选择其一，并说明选了哪个。</p>' : ''}`;
  } else if (tab === 'dims') {
    const dims = [...new Set(impls.flatMap((i) => i.dims))];
    const mineOn = (dim) => (scopes === null ? '全部' : [...new Set(scopes.flatMap((s) => (s[dim] || Object.keys(DIMS[dim].values)).map((v) => label(dim, v))))].join('、'));
    body = `<table><tr><th>维度</th>${impls.map((i) => `<th class="mono">${i.id}</th>`).join('')}<th>我可见的取值</th></tr>
      ${dims.map((d) => `<tr><td>${DIMS[d].name} <span class="mono muted">${d}</span></td>${impls.map((i) => `<td>${i.dims.includes(d) ? '支持' : '<span class="muted">—</span>'}</td>`).join('')}<td>${mineOn(d)}</td></tr>`).join('')}
      <tr><td>${TIME.name} <span class="mono muted">${TIME.id}</span></td>${impls.map(() => '<td>时期与粒度</td>').join('')}<td>全部</td></tr></table>`;
  } else if (tab === 'baseline') {
    const base = Object.values(BASELINES).find((b) => b.metric === id);
    body = base ? `<table><tr><th>时期</th><th>切片</th><th class="num">期望值</th><th>最近一次检查</th></tr>
      ${base.rows.map((r) => `<tr><td class="mono">${r.from} – ${r.to}</td><td>${Object.keys(r.slice).length ? esc(scopeWords(Object.fromEntries(Object.entries(r.slice).map(([k, v]) => [k, [v]])))) : '全部'}</td><td class="num">${fmt(r.value)}</td><td>${tag('一致', 'green')}</td></tr>`).join('')}</table>
      <p class="hint">来源：${base.source}。最近一次检查 2026-12-05，容差 ${base.tolerance * 100}%。</p>` : empty('这个指标的实现没有指定对账基准。');
  } else if (tab === 'permissions') {
    const grants = S.grants.filter((g) => g.metrics === '*' || g.metrics.includes(id));
    body = has('domain') && !S.viewAs ? `<table><tr><th>对象</th><th>行范围</th><th>有效至</th><th>理由</th><th></th></tr>${grants.map((g) => `<tr><td>${g.to}</td><td>${Object.keys(g.scope).length ? esc(scopeWords(g.scope)) : '全部行'}</td><td class="mono">${g.until}</td><td class="muted">${esc(g.why)}</td><td class="num"><button class="btn link" onclick="A.revoke('${g.id}')">撤销</button></td></tr>`).join('')}</table>`
      : `${kv([['我的范围', `<b>${esc(scopeText(scopes))}</b>`], ['授予方式', '由域负责人按组授予，范围用维度取值表达']])}<p class="hint">范围在计算数字的地方强制执行。无法被限定在范围内的实现不会用来回答你。</p>`;
  } else {
    body = `<table><tr><th>版本</th><th>发布</th><th>变化</th><th>变更</th></tr>
      ${S.versions.slice().reverse().filter((v) => implsOf(id, v.v).length).map((v) => `<tr><td>${v.v} ${v.v === S.effective ? tag('生效中', 'green') : ''}</td><td>${v.at} · ${v.by}</td><td class="muted">${esc(v.note)}</td><td class="mono">${v.cu || '—'}</td></tr>`).join('')}</table>`;
  }
  page('metrics', `${head({ path: crumb(['指标', '#/metrics'], metric.name), title: `${icon('book')}${metric.name}`, tags: `${tag('v' + metric.version)}${metric.restricted ? tag('受限', 'amber') : ''}`, sub: `<span class="mono">${metric.id}</span> · ${metric.unit}`,
    actions: `${has('domain') && !S.viewAs && tab === 'permissions' ? `<button class="btn ghost" onclick="A.grantDialog('${id}')">授予</button>` : ''}${allowed('catalog') ? `<a class="btn ghost" href="${assetHref('metric', id)}">在目录里打开</a>` : ''}<a class="btn" href="#/explore/${id}">探索</a>` })}
    ${tabs('#/metric/' + id, tab, [['overview', '概览'], ['impl', `实现 ${impls.length}`], ['dims', '维度'], ['baseline', '对账基准'], ['permissions', '权限'], ['history', '历史']])}${body}`, metric.name);
};

function queryJson(id, q) {
  const out = { metric: id };
  if (q.dims.length) out.dimensions = q.dims;
  if (q.from) { out.time = { from: q.from + '-01', to: (q.to || q.from) + '-28' }; if (q.gran) out.time.granularity = q.gran; }
  const filters = Object.entries(q.filters).filter(([, v]) => v.length).map(([dimension, values]) => ({ dimension, operator: 'equals', values }));
  if (filters.length) out.filters = filters;
  if (q.fresh || q.exact) out.needs = Object.assign({}, q.fresh && { freshness: q.fresh }, q.exact && { exactness: 'exact' });
  return out;
}

ROUTES.explore = function pageExplore(id) {
  const metric = METRICS[id];
  const person = viewer();
  if (!metric || scopesOf(person, id) === undefined) return ROUTES.metric(id);
  if (!S.ex || S.ex.metric !== id) S.ex = { metric: id, q: { dims: [], from: '', to: '', gran: '', filters: {}, fresh: '', exact: false }, result: null };
  const { q } = S.ex;
  const scopes = scopesOf(person, id);
  const dims = [...new Set(implsOf(id).flatMap((i) => i.dims))];
  // A person chooses among the values of their own scope; what is outside it is not shown.
  const allowedOn = (dim) => (scopes === null ? Object.keys(DIMS[dim].values) : [...new Set(scopes.flatMap((s) => s[dim] || Object.keys(DIMS[dim].values)))]);
  const planned = plan(id, q, person);
  const months = (selected, blank) => `<option value="">${blank}</option>` + MONTHS.map((m) => `<option ${m === selected ? 'selected' : ''}>${m}</option>`).join('');
  const outcome = `<section class="panel plan"><div class="panel-h"><b id="plan-lead">${planned.chosen ? `将由 <span class="mono">${planned.chosen.id}</span> 回答` : esc(planned.refusal.text)}</b>${planned.chosen ? '' : tag('拒绝', 'red')}</div><div class="panel-b"><table id="plan-why">
    ${planned.considered.map((c) => `<tr><td class="mono">${c.impl.id}</td><td>${ROLE[c.impl.role]}</td><td>${c.outcome === 'chosen' ? tag('选中', 'green') : c.outcome === 'fits' ? tag('也合适') : tag('不合适', 'red')}</td><td class="wrap">${c.reasons.length ? c.reasons.map(esc).join('；') : c.outcome === 'fits' ? '排在后面' : ''}</td></tr>`).join('')}</table></div></section>`;
  let result = '';
  if (S.ex.result) {
    const { rows, impl, no } = S.ex.result;
    const headCells = [...(q.gran ? [TIME.name] : []), ...q.dims.map((d) => DIMS[d].name), `${metric.name}（${metric.unit}）`];
    const max = Math.max(1, ...rows.map((r) => r.value || 0));
    result = `<section class="panel" id="result"><div class="panel-h"><b>结果</b><span class="muted">执行 <span class="mono">${no}</span> · 范围：${esc(scopeText(scopes))} · <span class="mono">${impl.id}</span>${impl.exactness === 'approximate' ? ' ' + tag('近似值', 'amber') : ''}</span>
        <button class="btn ghost small" onclick="A.basis('${no}')">依据</button></div><div class="panel-b">
      ${rows.length ? `<div class="bars">${rows.map((r) => `<div title="${fmt(r.value, metric)}"><i style="height:${Math.max(2, Math.round(((r.value || 0) / max) * 100))}%"></i><span>${[r.time, ...r.dims.map((v, at) => label(q.dims[at], v))].filter(Boolean).join(' ') || '合计'}</span></div>`).join('')}</div>
        <table><tr>${headCells.map((h, at) => `<th class="${at === headCells.length - 1 ? 'num' : ''}">${h}</th>`).join('')}</tr>
        ${rows.map((r) => `<tr>${q.gran ? `<td class="mono">${r.time}</td>` : ''}${r.dims.map((v, at) => `<td>${label(q.dims[at], v)}</td>`).join('')}<td class="num val">${fmt(r.value, metric)}</td></tr>`).join('')}</table>` : empty('在你的范围和所选条件内没有数据。')}</div></section>`;
  }
  const json = JSON.stringify(queryJson(id, q));
  page('metrics', `${head({ path: crumb(['指标', '#/metrics'], [metric.name, `#/metric/${id}/overview`], '探索'), title: `探索：${metric.name}`, sub: `我的范围：${esc(scopeText(scopes))}`,
    actions: `<button class="btn" id="run" ${planned.chosen ? '' : 'disabled'} onclick="A.run()">运行</button>` })}
    <div class="explore"><div>${panel('查询', `
      <div class="field"><label>分组</label><div class="checks col">${dims.map((d) => `<label><input type="checkbox" ${q.dims.includes(d) ? 'checked' : ''} onchange="A.exDim('${d}', this.checked)">${DIMS[d].name}</label>`).join('')}</div></div>
      <div class="field"><label>时期（${TIME.name}）</label><div class="row"><select onchange="A.exSet('from', this.value)">${months(q.from, '不限')}</select><span class="muted">至</span><select onchange="A.exSet('to', this.value)">${months(q.to, '不限')}</select></div></div>
      <div class="field"><label>时间粒度</label><select onchange="A.exSet('gran', this.value)">${[['', '整个时期一个值'], ['month', '按月'], ['year', '按年']].map(([v, n]) => `<option value="${v}" ${q.gran === v ? 'selected' : ''}>${n}</option>`).join('')}</select></div>
      ${dims.map((d) => `<div class="field"><label>过滤：${DIMS[d].name}</label><div class="checks filter-${d}">${allowedOn(d).map((v) => `<label><input type="checkbox" ${(q.filters[d] || []).includes(v) ? 'checked' : ''} onchange="A.exFilter('${d}','${v}', this.checked)">${label(d, v)}</label>`).join('')}</div></div>`).join('')}
      <div class="field"><label>对实现的要求</label><select onchange="A.exSet('fresh', this.value)">${[['', '新鲜度不限'], ['intraday', '至少日内'], ['realtime', '实时']].map(([v, n]) => `<option value="${v}" ${q.fresh === v ? 'selected' : ''}>${n}</option>`).join('')}</select>
        <label class="inline"><input type="checkbox" ${q.exact ? 'checked' : ''} onchange="A.exSet('exact', this.checked)">必须精确</label></div>`)}</div>
    <div>${outcome}${result}
      <details class="fold"><summary>API：这条查询的 JSON 和客户端调用</summary>${code([json, `metrics.compute(MetricQuery.of("property/claims", "${S.effective}", ${JSON.stringify(json)}).build());`])}</details></div></div>`, `探索 ${metric.name}`);
};

ROUTES.history = function pageHistory() {
  const name = viewer().name;
  const rows = S.execs.filter((e) => e.who.includes(name)).slice().reverse();
  page('history', `${head({ title: '查询历史', sub: '每次询问都有一个执行编号，凭它可以回看当时的依据。' })}
    ${rows.length ? `<table id="execs"><tr><th>编号</th><th>时间</th><th>指标</th><th>实现</th><th>结果</th><th></th></tr>
      ${rows.map((e) => `<tr><td class="mono">${e.no}</td><td class="mono muted">${e.at}</td><td>${METRICS[e.metric].name}</td><td class="mono">${e.impl}</td><td>${e.outcome === 'ok' ? tag('成功', 'green') : tag(esc(e.outcome), 'red')}</td>
        <td class="num">${e.basis ? `<button class="btn link" onclick="A.basis('${e.no}')">依据</button>` : ''}</td></tr>`).join('')}</table>` : empty('还没有查询。')}`, '查询历史');
};

function drawerBasis(no) {
  const exec = S.execs.find((e) => e.no === no);
  const b = exec.basis;
  const metric = METRICS[exec.metric];
  document.getElementById('drawer').innerHTML = `<div class="veil" onclick="A.closeDrawer()"></div><div class="drawer" id="basis">
    <div class="drawer-h"><b>数字的依据</b>${tag(no)}<button class="x" onclick="A.closeDrawer()">${icon('x')}</button></div><div class="drawer-b">
    <h3>发布</h3>${kv([['业务线', 'property / claims'], ['版本', `${b.version} ${b.version === S.effective ? tag('生效中', 'green') : tag('当时生效')}`], ['模型摘要', `<span class="mono">sha256:${hash12(b.version + 'm')}…</span>`]])}
    <h3>指标</h3>${kv([['业务指标', `${metric.name} <span class="mono muted">${metric.id} v${metric.version}</span>`], ['实现', `<span class="mono">${b.impl.id}</span>`], ['它计算', `<span class="mono">${esc(b.impl.definition)}</span>`]])}
    <h3>为什么是它</h3><table>${b.considered.map((c) => `<tr><td class="mono">${c.impl.id}</td><td class="wrap">${c.outcome === 'chosen' ? tag('选中', 'green') : c.outcome === 'fits' ? '也合适，排在后面' : c.reasons.map(esc).join('；')}</td></tr>`).join('')}</table>
    <h3>谁在问，看到哪些行</h3>${kv([['询问人', esc(exec.who)], ['应用的范围', `<b>${esc(scopeText(b.scopes))}</b>`]])}
    <h3>查询与语句</h3>${code([b.json])}${kv([['语句指纹', `<span class="mono">${hash12(b.json + b.impl.id)}</span>`], ['运行于', exec.at]])}</div></div>`;
}

Object.assign(A, {
  exDim(dim, on) { const q = S.ex.q; q.dims = on ? [...q.dims, dim] : q.dims.filter((d) => d !== dim); S.ex.result = null; route(); },
  exSet(key, value) { const q = S.ex.q; q[key] = value; if (key === 'from' && value && (!q.to || q.to < value)) q.to = MONTHS[MONTHS.length - 1]; if (key === 'from' && !value) q.to = ''; if (key === 'to' && value && !q.from) q.from = MONTHS[0]; S.ex.result = null; route(); },
  exFilter(dim, value, on) { const f = S.ex.q.filters; f[dim] = on ? [...(f[dim] || []), value] : (f[dim] || []).filter((v) => v !== value); S.ex.result = null; route(); },
  run() {
    const planned = plan(S.ex.metric, S.ex.q, viewer());
    if (!planned.chosen) return;
    const no = 'E-' + S.nextExec++;
    const basis = { version: S.effective, impl: planned.chosen, considered: planned.considered, scopes: planned.scopes, json: JSON.stringify(queryJson(S.ex.metric, S.ex.q)) };
    S.execs.push({ no, at: now(), who: viewer().name + (S.viewAs ? `（由 ${me().name} 查看）` : ''), metric: S.ex.metric, impl: planned.chosen.id, outcome: 'ok', basis });
    S.ex.result = { rows: compute(planned.chosen, S.ex.q, planned.scopes), impl: planned.chosen, no };
    route();
  },
  basis(no) { drawerBasis(no); },
  request(metric) { S.requests.push({ id: 'R-' + (S.requests.length + 1), who: S.user, metric, why: '（申请时填写的理由）', state: 'open' }); toast('已向域负责人申请'); route(); },
});
