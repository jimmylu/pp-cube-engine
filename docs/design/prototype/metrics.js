'use strict';
// Metrics: finding a metric, understanding it, asking it, and what a number rests on.

ROUTES.metrics = function pageCatalogue() {
  const person = viewer();
  const all = metricsIn();
  const mine = all.filter((m) => scopesOf(person, m.id) !== undefined);
  const others = all.filter((m) => scopesOf(person, m.id) === undefined);
  const card = (m, at, granted) => {
    const impls = implsOf(m.id);
    const dims = [...new Set(impls.flatMap((i) => i.dims))];
    const asked = S.requests.find((r) => r.metric === m.id && PEOPLE[r.who] === person && r.state === 'open');
    return granted ? `<a class="card" style="animation-delay:${at * 60}ms" href="#/metric/${m.id}/definition">
      <div class="name">${m.name}</div><div class="id">${m.id} · v${m.version}</div>
      <p>${esc(m.definition)}</p>
      <div class="meta"><span>单位 ${m.unit}</span><span>负责人 ${m.owner}</span><span>${impls.length} 个实现</span></div>
      <div style="margin-top:10px">${dims.map((d) => `<span class="tag">${DIMS[d].name}</span>`).join('')}<span class="tag">${TIME.name}</span></div></a>`
      : `<div class="card locked" style="animation-delay:${at * 60}ms">
      <div class="name">${m.name}</div><div class="id">${m.id}</div>
      <p>${esc(m.definition)}</p>
      <div class="meta"><span>负责人 ${m.owner}</span><span>未授予你</span></div>
      <div style="margin-top:10px">${asked ? '<span class="tag amber">已申请，等域负责人处理</span>' : S.viewAs ? '' : `<button class="btn ghost" onclick="A.request('${m.id}')">申请访问</button>`}</div></div>`;
  };
  page('metrics', `
    <div class="spread"><div><h1>指标目录</h1>
    <p class="lede">版本 ${S.effective} 的业务指标。每个指标是一条字典条目：它是什么意思由业务负责人说了算，怎么算出来由它的实现负责。</p></div>
    <a class="btn ghost" href="#/mine">我的查询</a></div>
    ${mine.length ? `<div class="cards">${mine.map((m, at) => card(m, at, true)).join('')}</div>` : '<div class="note">你在这条业务线上没有被授予任何指标。</div>'}
    ${others.length ? `<h2>没有授予你的指标 <span class="proto">只显示名称和定义，不显示任何数据</span></h2><div class="cards">${others.map((m, at) => card(m, at, false)).join('')}</div>` : ''}`);
};

ROUTES.metric = function pageMetric(id, tab = 'definition') {
  const metric = METRICS[id];
  const person = viewer();
  const scopes = metric && scopesOf(person, id);
  if (!metric || scopes === undefined || !implsOf(id).length) return page('metrics', `<h1>没有这个指标</h1><p class="lede">它不存在，或者没有授予你。</p><a class="btn ghost" href="#/metrics">回到目录</a>`);
  const impls = implsOf(id);
  let body = '';
  if (tab === 'definition') {
    body = `<div class="cols"><div class="sheet"><dl>
      <dt>定义</dt><dd>${esc(metric.definition)}</dd><dt>文字公式</dt><dd>${esc(metric.formula)}</dd>
      <dt>单位</dt><dd>${metric.unit}，保留 ${metric.precision} 位小数</dd><dt>负责人</dt><dd>${metric.owner}</dd>
      <dt>同义词</dt><dd>${metric.synonyms.map((s) => `<span class="tag">${s}</span>`).join('')}</dd>
      <dt>版本</dt><dd>v${metric.version}，在 ${S.effective} 中生效</dd></dl></div>
      <div><div class="note">业务指标是字典里的一条：只有文字，没有表和 SQL。<br>它怎么算，看“实现”页签。</div>
      <p class="muted">你的范围：<b style="color:var(--ink)">${esc(scopeText(scopes))}</b></p></div></div>`;
  } else if (tab === 'impl') {
    body = `<p class="lede">${impls.length > 1 ? '这个指标有多个实现。它们算的是同一个口径，差别都列在这里；询问时由服务按规则选择其一，并告诉你选了哪个。' : '这个指标只有一个实现。'}</p>
      <div class="cols">${impls.map((impl) => `<div class="sheet ${impl.role === 'primary' ? 'primary' : 'alt'}">
        <div class="spread"><b style="font:700 17px var(--serif)">${impl.id}</b><span class="tag ${impl.role === 'primary' ? 'ink' : 'amber'}">${ROLE[impl.role]}</span></div>
        <h3>它计算什么</h3><div class="defn">${esc(impl.definition)}</div>
        <dl><dt>分析视图</dt><dd class="mono">${impl.view}</dd><dt>新鲜度</dt><dd>${FRESH[impl.freshness]}</dd>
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
    const base = Object.values(BASELINES).find((b) => b.metric === id);
    body = base ? `<p class="lede">对账基准是从可信来源抄录的期望值。技术指标必须在容差内算出同样的数，才算通过数据检查。</p>
      <table><tr><th>时期</th><th>切片</th><th class="num">期望值</th><th>最近一次检查</th></tr>
      ${base.rows.map((r) => `<tr><td>${r.from} 至 ${r.to}</td><td>${Object.keys(r.slice).length ? esc(scopeWords(Object.fromEntries(Object.entries(r.slice).map(([k, v]) => [k, [v]])))) : '（全部）'}</td><td class="num">${fmt(r.value)}</td><td><span class="tag green">一致</span></td></tr>`).join('')}</table>
      <p class="muted">来源：${base.source}。最近一次检查：2026-12-05，容差 ${base.tolerance * 100}%。</p>` : '<div class="note">这个指标的实现没有指定对账基准。</div>';
  } else {
    body = `<table><tr><th>版本</th><th>发布</th><th>变化</th><th>变更单元</th></tr>
      ${S.versions.slice().reverse().filter((v) => implsOf(id, v.v).length).map((v) => `<tr><td><b>${v.v}</b>${v.v === S.effective ? ' <span class="tag red">生效中</span>' : ''}</td><td>${v.at} · ${v.by}</td><td>${esc(v.note)}</td><td class="mono">${v.cu || '—'}</td></tr>`).join('')}</table>`;
  }
  page('metrics', `
    ${crumb(['指标目录', '#/metrics'], metric.name)}
    <div class="spread"><div><h1>${metric.name}</h1><div class="mono muted">${metric.id} · v${metric.version} · ${metric.unit}</div></div>
      <a class="btn" href="#/explore/${id}">询问这个指标</a></div>
    ${tabs('#/metric/' + id, tab, [['definition', '定义'], ['impl', `实现（${impls.length}）`], ['dims', '维度'], ['baseline', '对账基准'], ['history', '历史']])}
    ${body}`);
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
  const allowed = (dim) => (scopes === null ? Object.keys(DIMS[dim].values) : [...new Set(scopes.flatMap((s) => s[dim] || Object.keys(DIMS[dim].values)))]);
  const planned = plan(id, q, person);
  const monthOptions = (selected, blank) => `<option value="">${blank}</option>` + MONTHS.map((m) => `<option ${m === selected ? 'selected' : ''}>${m}</option>`).join('');
  const outcome = planned.chosen
    ? `<div class="plan"><div class="lead">将由 <span class="mono">${planned.chosen.id}</span> 回答</div><ul>
      ${planned.considered.map((c) => `<li class="${c.outcome === 'chosen' ? 'chosen' : c.outcome === 'no' ? 'no' : ''}"><i>${c.outcome === 'chosen' ? '选中' : c.outcome === 'fits' ? '也合适' : '不合适'}</i><span><span class="mono">${c.impl.id}</span>（${ROLE[c.impl.role]}，优先级 ${c.impl.priority}）${c.reasons.length ? '：' + c.reasons.map(esc).join('；') : c.outcome === 'fits' ? '：排在后面' : ''}</span></li>`).join('')}</ul></div>`
    : `<div class="note bad"><b>${esc(planned.refusal.text)}</b>
      ${planned.considered.map((c) => `<div style="margin-top:6px"><span class="mono">${c.impl.id}</span>：${c.reasons.map(esc).join('；')}</div>`).join('')}</div>`;
  let result = '';
  if (S.ex.result) {
    const { rows, impl, no } = S.ex.result;
    const head = [...(q.gran ? [TIME.name] : []), ...q.dims.map((d) => DIMS[d].name), metric.name];
    const max = Math.max(1, ...rows.map((r) => r.value || 0));
    result = `<h2>结果 <span class="proto">数字由页面里的几行虚构数据算出</span></h2>
      <div class="spread"><p class="muted" style="margin:0">执行 <span class="mono">${no}</span> · 范围：<b style="color:var(--ink)">${esc(scopeText(scopes))}</b> · 由 <span class="mono">${impl.id}</span> 回答${impl.exactness === 'approximate' ? ' · <span class="tag amber">近似值</span>' : ''}</p>
        <button class="btn ghost" onclick="A.basis('${no}')">这个数字的依据</button></div>
      ${rows.length ? `<table style="margin-top:10px"><tr>${head.map((h, at) => `<th class="${at === head.length - 1 ? 'num' : ''}">${h}</th>`).join('')}</tr>
        ${rows.map((r) => `<tr>${q.gran ? `<td class="mono">${r.time}</td>` : ''}${r.dims.map((v, at) => `<td>${label(q.dims[at], v)}</td>`).join('')}<td class="num">${fmt(r.value, metric)} ${metric.unit}</td></tr>`).join('')}</table>
        <div class="bars">${rows.map((r) => `<div style="height:${Math.round(((r.value || 0) / max) * 100)}%"><span>${fmt(r.value, metric)}</span></div>`).join('')}</div>
        <div class="bar-labels">${rows.map((r) => `<span>${[r.time, ...r.dims.map((v, at) => label(q.dims[at], v))].filter(Boolean).join(' ') || '合计'}</span>`).join('')}</div>` : '<div class="note">在你的范围和所选条件内没有数据。</div>'}`;
  }
  const json = JSON.stringify(queryJson(id, q));
  page('metrics', `
    ${crumb(['指标目录', '#/metrics'], [metric.name, `#/metric/${id}/definition`], '询问')}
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
      <details><summary class="muted" style="cursor:pointer">给程序用：这条查询的 JSON 和 Java 调用</summary>
        <div class="defn">${esc(json)}</div>
        <div class="defn">metrics.compute(MetricQuery.of("property/claims", "${S.effective}", ${esc(JSON.stringify(json))}).build());</div></details>
      ${result}
    </div></div>`);
};

ROUTES.mine = function pageMine() {
  const name = viewer().name;
  const rows = S.execs.filter((e) => e.who.includes(name)).slice().reverse();
  page('metrics', `${crumb(['指标目录', '#/metrics'], '我的查询')}<h1>我的查询</h1>
    <p class="lede">你问过的每个数字都有一个执行编号。凭编号可以随时回看它的依据：当时生效的版本、由哪个实现回答、应用了什么范围。</p>
    ${rows.length ? `<table><tr><th>编号</th><th>时间</th><th>指标</th><th>实现</th><th>结果</th><th></th></tr>
      ${rows.map((e) => `<tr><td class="mono">${e.no}</td><td class="mono">${e.at}</td><td>${METRICS[e.metric].name}</td><td class="mono">${e.impl}</td><td>${e.outcome === 'ok' ? '<span class="tag green">ok</span>' : `<span class="tag red">${esc(e.outcome)}</span>`}</td>
        <td>${e.basis ? `<button class="btn ghost" onclick="A.basis('${e.no}')">依据</button>` : '<span class="muted">本次会话之前</span>'}</td></tr>`).join('')}</table>` : '<p class="muted">还没有。</p>'}`);
};

function drawerBasis(no) {
  const exec = S.execs.find((e) => e.no === no);
  const b = exec.basis;
  const metric = METRICS[exec.metric];
  document.getElementById('drawer').innerHTML = `<div class="drawer-veil" onclick="A.closeDrawer()"></div><div class="drawer">
    <button class="close" onclick="A.closeDrawer()">×</button>
    <div class="muted" style="letter-spacing:.3em;font-size:11px">凭 证 · ${no}</div>
    <h1 style="font-size:24px">这个数字的依据</h1>
    <h2>发布</h2><dl><dt>业务线</dt><dd>property / claims</dd><dt>版本</dt><dd>${b.version}${b.version === S.effective ? ' <span class="tag red">生效中</span>' : ' <span class="tag">当时生效</span>'}</dd><dt>模型摘要</dt><dd class="mono">sha256:${hash12(b.version + 'm')}…</dd></dl>
    <h2>指标</h2><dl><dt>业务指标</dt><dd>${metric.name} <span class="mono muted">${metric.id} v${metric.version}</span></dd><dt>实现</dt><dd class="mono">${b.impl.id}</dd><dt>它计算</dt><dd><div class="defn">${esc(b.impl.definition)}</div></dd></dl>
    <h2>为什么是它</h2><table>${b.considered.map((c) => `<tr><td class="mono">${c.impl.id}</td><td>${c.outcome === 'chosen' ? '<span class="tag green">选中</span>' : c.outcome === 'fits' ? '也合适，排在后面' : c.reasons.map(esc).join('；')}</td></tr>`).join('')}</table>
    <h2>谁在问，看到哪些行</h2><dl><dt>询问人</dt><dd>${esc(exec.who)}</dd><dt>应用的范围</dt><dd><b>${esc(scopeText(b.scopes))}</b></dd></dl>
    <h2>查询与语句</h2><div class="defn">${esc(b.json)}</div><dl><dt>语句指纹</dt><dd class="mono">${hash12(b.json + b.impl.id)}</dd><dt>运行于</dt><dd>${exec.at}</dd></dl>
    <p class="muted" style="margin-top:20px">依据随每个数字记录，凭执行编号可以回看。</p></div>`;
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
