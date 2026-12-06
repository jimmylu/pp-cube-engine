'use strict';
// The work in progress: what waits for me, change units and their review, what
// an agent drafts by itself, and releases.

/** Drafts the seeded change units hold, with who wrote what. */
(function seed() {
  const by = (who) => ({ by: who });
  const agent = (who) => ({ by: 'agent', confirmed: who });
  let d = draftOf('dataset', 'payment_stream');
  Object.assign(d.prov, { 粒度: agent('沈拓'), 时间字段: agent('沈拓'), '字段 line_of_business': agent('沈拓'), '度量 paid': agent('沈拓'), 强制过滤: agent('沈拓'), 查询限制: by('沈拓') });
  d = draftOf('view', 'paid_stream');
  Object.assign(d.prov, { 根数据集: agent('沈拓'), 取用: agent('沈拓') });
  d = draftOf('tech', 'm_paid_fast');
  Object.assign(d.prov, { 输入: by('沈拓'), 画像: agent('沈拓'), 覆盖范围: by('沈拓'), 偏差说明: by('沈拓') });
  d = draftOf('metric', 'indemnity_severity');
  d.data.definition = '平均每件有赔款支付的赔案所支付的赔款，不含理赔费用；只有费用支付的赔案不计入件数。';
  d.prov.定义 = by('周岚');
  // CU-14 is what the agent leaves behind when it is asked on the home page; see A.agentRun.
  S.changes = S.changes.filter((c) => c.id !== 'CU-14');
}());

const cuOf = (id) => S.changes.find((c) => c.id === id);
const STEPS = [['draft', '草稿'], ['validated', '已校验'], ['review', '评审中'], ['approved', '已批准'], ['released', '已发布']];
const ORIGIN = { person: '由人编写', agent: '由智能体起草，待人确认', together: '人与智能体一起' };
const draftsOf = (cu) => cu.assets.map((a) => S.drafts[a.kind + '/' + a.id]).filter(Boolean);
const needsData = (cu) => cu.assets.some((a) => a.kind !== 'metric' && a.kind !== 'dimension');
/** Why a change unit cannot be submitted yet; empty when it can. */
function blockers(cu) {
  const out = [];
  draftsOf(cu).forEach((d) => {
    const bad = ISSUES[d.kind](d.data, d).filter((i) => i.tier < 3 && !i.hint).length;
    if (bad) out.push(`${KINDS[d.kind].name} ${d.id} 有 ${bad} 处没通过校验`);
    const open = provSummary(d).unconfirmed;
    if (open) out.push(`${KINDS[d.kind].name} ${d.id} 有 ${open} 项智能体起草的内容还没有人确认`);
  });
  const unanswered = cu.questions.filter((q) => !q.answer).length;
  if (unanswered) out.push(`智能体留下的 ${unanswered} 个问题还没有回答`);
  return out;
}

// ---------------------------------------------------------------- home

ROUTES.home = function pageHome() {
  const p = me(); const blocks = [];
  const mineCu = S.changes.filter((c) => c.by === S.user && c.state !== 'released');
  const row = (c) => `<tr class="link" onclick="location.hash='#/change/${c.id}/overview'"><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b><br><span class="muted">${ORIGIN[c.origin]}</span></td><td>${seal(c.state)}</td></tr>`;
  if (has('owner') || has('engineer')) {
    blocks.push(`<h2>让智能体先起草</h2><div class="sheet"><p class="muted" style="margin-top:0">说清楚要什么、依据在哪里。它会读契约和已发布的资产，起草、校验、修到通过为止（最多三轮），把拿不准的留成问题，然后交给你。它不能提交发布，也不能批准。</p>
      <div class="field"><textarea id="brief" rows="2">${has('owner') ? '根据《理赔经营分析口径手册》第 3 章，起草业务指标「结案周期」。' : '根据 stream.payment_events 起草一个数据集和分析视图，给实时已付赔款用。'}</textarea></div>
      <button class="btn" onclick="A.agentRun()">交给智能体</button> <span class="proto">原型里没有模型，过程和结果是写好的</span></div>`);
    blocks.push(`<h2>我的变更</h2>${mineCu.length ? `<table>${mineCu.map(row).join('')}</table>` : '<p class="muted">没有进行中的变更。</p>'}`);
  }
  if (has('approver')) {
    const waiting = S.changes.filter((c) => c.state === 'review');
    const ready = S.changes.filter((c) => c.state === 'approved');
    blocks.push(`<h2>等我评审</h2>${waiting.length ? `<table>${waiting.map(row).join('')}</table>` : '<p class="muted">没有。</p>'}`);
    blocks.push(`<h2>可以发布</h2>${ready.length ? `<table>${ready.map(row).join('')}</table><a class="btn" style="margin-top:10px" href="#/releases">去发布</a>` : '<p class="muted">没有已批准、等待发布的变更。</p>'}`);
  }
  if (has('owner') || has('engineer') || has('approver')) {
    blocks.push(`<h2>智能体的提议 <span class="proto">运维智能体根据运行数据提出，只能提议</span></h2><table>
      <tr><td><b>基准漂移</b><br><span class="muted">案均赔款 2026-06 与财务月报相差 3.1%，超过 0.1% 的容差。</span></td><td><a class="btn ghost" href="#/edit/baseline/severity_2026">打开对账基准</a></td></tr>
      <tr><td><b>常见的拒绝</b><br><span class="muted">过去 7 天，「年累计已付赔款」有 14 次查询因为没给时期被拒绝。建议在指标页写明它需要时期。</span></td><td><a class="btn ghost" href="#/edit/metric/paid_year_to_date">打开业务指标</a></td></tr>
      <tr><td><b>看起来重复</b><br><span class="muted">「已决赔付」作为同义词出现在两个草稿里。</span></td><td><a class="btn ghost" href="#/model/list/metric">看业务指标</a></td></tr></table>`);
  }
  if (has('domain')) {
    const open = S.requests.filter((r) => r.state === 'open');
    blocks.push(`<h2>访问申请</h2>${open.length ? `<table>${open.map((r) => `<tr><td><b>${PEOPLE[r.who].name}</b>（${PEOPLE[r.who].group}）申请「${METRICS[r.metric].name}」<br><span class="muted">${esc(r.why)}</span></td><td><a class="btn ghost" href="#/access/requests">处理</a></td></tr>`).join('')}</table>` : '<p class="muted">没有待处理的申请。</p>'}
      <h2>快到期的授权</h2><table>${S.grants.filter((g) => g.until < '2027-07').map((g) => `<tr><td><b>${g.to}</b></td><td>${g.metrics === '*' ? '全部指标' : g.metrics.map((m) => METRICS[m].name).join('、')}</td><td class="mono">${g.until}</td></tr>`).join('')}</table>`);
  }
  if (has('analyst')) {
    const mine = metricsIn().filter((m) => scopesOf(p, m.id) !== undefined);
    blocks.push(`<h2>我能问的指标</h2><div class="cards">${mine.map((m) => `<a class="card" href="#/explore/${m.id}"><div class="name">${m.name}</div><p>${esc(m.definition)}</p><div class="meta"><span>范围：${esc(scopeText(scopesOf(p, m.id)))}</span></div></a>`).join('')}</div>
      <h2>我的申请</h2>${S.requests.filter((r) => r.who === S.user).map((r) => `<div class="note ${r.state === 'granted' ? 'good' : ''}">「${METRICS[r.metric].name}」：${r.state === 'open' ? '等域负责人处理' : r.state === 'granted' ? '已授予' : '未通过'}</div>`).join('') || '<p class="muted">没有。</p>'}`);
  }
  if (has('operator')) blocks.push('<h2>服务</h2><div class="kpi"><div><b>3 / 3</b><span>指标服务副本</span></div><div><b>3 / 3</b><span>编译服务副本</span></div><div><b>0</b><span>今日失败</span></div><div><b>2</b><span>数据源可达</span></div></div><a class="btn ghost" style="margin-top:12px" href="#/ops">去运维</a>');
  if (has('agent')) blocks.push(`<h2>它做过什么</h2>${S.runs.length ? `<table>${S.runs.map((r) => `<tr class="link" onclick="location.hash='#/run/${r.id}'"><td class="mono">${r.id}</td><td>${esc(r.brief)}</td><td>${r.done ? '完成' : '进行中'}</td></tr>`).join('')}</table>` : '<p class="muted">这次会话里还没有人交给它任务。以业务负责人或数据工程师登录，在首页交给它一件。</p>'}
    <h2>它的工具清单</h2><table><tr><th>学</th><td>搜索已发布资产；描述数据源；读取某种资产的契约</td></tr><tr><th>写</th><td>起草一个资产；给字段附上依据；向评审人提问</td></tr><tr><th>查</th><td>校验；试运行；与基准对账</td></tr><tr><th>交</th><td>差异和影响；提出变更</td></tr><tr><th>没有</th><td><b>批准、发布、使生效、授权。</b>不是被拒绝，是清单里没有。</td></tr></table>`);
  page('home', `<h1>${p.name}，${p.title}</h1><p class="lede">${esc(p.group)} · 业务线 property / claims · 生效版本 ${S.effective}</p>${blocks.join('')}`);
};

// ---------------------------------------------------------------- an agent working by itself

ROUTES.run = function pageRun(id) {
  const run = S.runs.find((r) => r.id === id);
  if (!run) return ROUTES.home();
  page('changes', `${crumb(['变更', '#/changes'], run.id)}<h1>智能体在起草</h1><p class="lede">${esc(run.brief)}</p>
    <div class="sheet"><ol class="runsteps">${run.steps.map((s, at) => `<li class="${at < run.at ? 'done' : at === run.at && !run.done ? 'now' : run.done ? 'done' : ''}"><b>${s.tool}</b><span>${at < run.at || run.done ? esc(s.result) : at === run.at ? '…' : ''}</span></li>`).join('')}</ol></div>
    ${run.done ? `<div class="note good" style="margin-top:14px">起草完成，放进了 <b>${run.cu}</b> 的草稿。它留下了 ${cuOf(run.cu).questions.length} 个问题；每一项内容都标着“智能体起草 · 待确认”，要由人逐项确认才能提交。</div>
      <a class="btn" href="#/change/${run.cu}/overview">打开 ${run.cu}</a>` : '<p class="muted" style="margin-top:12px">它在调用工具。校验没通过时它读错误、修改、再校验，最多三轮；仍然不过的，变成留给人的问题。</p>'}`);
  if (!run.done) { clearTimeout(pageRun.t); pageRun.t = setTimeout(() => { run.at += 1; if (run.at >= run.steps.length) A.runDone(run); if (location.hash === '#/run/' + run.id) route(); }, 650); }
};

// ---------------------------------------------------------------- change units

ROUTES.changes = function pageChanges() {
  const list = S.changes.map((c) => `<tr class="link" onclick="location.hash='#/change/${c.id}/overview'"><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b><br><span class="muted">${c.assets.map((a) => KINDS[a.kind].name + ' ' + a.id).join('、')}</span></td><td>${PEOPLE[c.by].name}<br><span class="muted">${ORIGIN[c.origin]}</span></td><td>${seal(c.state)}</td>
    <td>${c.checks ? `<span class="tag green">数据检查 ${c.checks.passed} 项通过</span>` : needsData(c) ? '<span class="tag amber">未运行数据检查</span>' : '<span class="muted">不涉及数据</span>'}</td></tr>`).join('');
  page('changes', `
    <h1>变更</h1><p class="lede">所有定义的改动都从变更单元开始：一次修改涉及的全部资产放在一起，草稿只有作者看得到，校验通过后提交，另一个人批准，才会进入发布。人和智能体走的是同一条路。</p>
    <table><tr><th>编号</th><th>做什么</th><th>作者</th><th>状态</th><th>数据检查</th></tr>${list}</table>`);
};

ROUTES.change = function pageChange(id, tab = 'overview') {
  const cu = cuOf(id);
  if (!cu) return ROUTES.changes();
  const mine = cu.by === S.user || (me().agent && cu.origin !== 'person');
  const at = STEPS.findIndex(([state]) => state === cu.state);
  const drafts = draftsOf(cu);
  const block = blockers(cu);
  const actions = [];
  if (mine && cu.state === 'draft') actions.push(`<button class="btn" ${block.length ? 'disabled' : ''} onclick="A.validate('${id}')">校验</button>`);
  if (mine && cu.state === 'validated') actions.push(`<button class="btn" onclick="A.move('${id}','review','${me().agent ? '提出变更' : '提交评审'}')">${me().agent ? '提出变更' : '提交评审'}</button>`);
  if ((has('engineer') || has('agent')) && needsData(cu) && !cu.checks && cu.state !== 'released') actions.push(`<button class="btn ghost" onclick="A.runChecks('${id}')">运行数据检查</button>`);
  if (has('approver') && cu.by !== S.user && cu.state === 'review') actions.push(`<button class="btn" onclick="A.move('${id}','approved','批准')">批准</button><button class="btn ghost" onclick="A.move('${id}','draft','要求修改')">要求修改</button>`);
  let body = '';
  if (tab === 'overview') {
    const sum = drafts.reduce((acc, d) => { const p = provSummary(d); return { people: acc.people + p.people, agent: acc.agent + p.agent, open: acc.open + p.unconfirmed }; }, { people: 0, agent: 0, open: 0 });
    body = `<div class="cols"><div><div class="sheet"><dl><dt>为了什么</dt><dd>${esc(cu.why)}</dd><dt>作者</dt><dd>${PEOPLE[cu.by].name}（${PEOPLE[cu.by].title}）</dd>
      <dt>怎么写的</dt><dd>${ORIGIN[cu.origin]}${sum.agent ? `：智能体起草 ${sum.agent} 项${sum.open ? `，<b>${sum.open} 项待确认</b>` : '，均已由人确认'}；人填写 ${sum.people} 项` : ''}</dd></dl></div>
      <h3>涉及的资产 <span class="proto">一次发布它们整体生效</span></h3><table>${cu.assets.map((a) => { const d = S.drafts[a.kind + '/' + a.id]; const bad = d ? ISSUES[a.kind](d.data, d).filter((i) => i.tier < 3 && !i.hint).length : 0; return `<tr class="link" onclick="location.hash='#/edit/${a.kind}/${a.id}'"><td>${KINDS[a.kind].name}</td><td class="mono"><b>${a.id}</b></td><td>${a.op === 'new' ? '新增' : '修改'}</td><td>${cu.state === 'released' ? '已发布' : bad ? `<span class="tag red">${bad} 处未通过</span>` : '<span class="tag green">校验通过</span>'}</td></tr>`; }).join('')}</table></div>
      <div>${cu.questions.length ? `<h3 style="margin-top:0">智能体留给人的问题</h3>${cu.questions.map((q, i) => `<div class="sheet" style="margin-bottom:8px"><b>${esc(q.text)}</b>${q.answer ? `<p style="margin:6px 0 0">${esc(q.answer)} <span class="muted">— ${q.by}</span></p>` : mine && !me().agent ? `<div class="field" style="margin:8px 0 6px"><input type="text" id="q${i}" placeholder="你的回答"></div><button class="btn ghost small" onclick="A.answer('${id}',${i})">回答</button>` : '<p class="muted" style="margin:6px 0 0">等作者回答。</p>'}</div>`).join('')}` : ''}
      ${block.length && cu.state === 'draft' ? `<div class="note bad"><b>还不能提交：</b>${block.map((b) => `<div>· ${esc(b)}</div>`).join('')}</div>` : ''}
      ${cu.state === 'review' && mine ? '<div class="note">已提交。作者不能批准自己的变更，等发布审批人处理。</div>' : ''}
      ${cu.state === 'review' && !has('approver') && !mine ? '<div class="note">评审中。只有发布审批人可以批准。</div>' : ''}
      ${cu.state === 'approved' ? '<div class="note good">已批准。它会进入下一次发布；发布在“发布”工作区进行。</div>' : ''}
      ${cu.state === 'released' ? '<div class="note good">已发布。</div>' : ''}
      <div class="row">${actions.join('')}</div></div></div>`;
  } else if (tab === 'diff') {
    body = cu.assets.map((a) => {
      const d = S.drafts[a.kind + '/' + a.id]; const was = KINDS[a.kind].all()[a.id];
      if (!d) return `<h3>${KINDS[a.kind].name} <span class="mono">${a.id}</span></h3><p class="muted">已发布。</p>`;
      const after = TEXT[a.kind](d.data); const before = a.op === 'edit' && was ? TEXT[a.kind](was) : [];
      const lines = a.op === 'new' ? after.map((l) => `<div class="add">+ ${esc(l)}</div>`) : after.map((l, i) => (before[i] === l ? `<div>  ${esc(l)}</div>` : `${before[i] ? `<div class="del">- ${esc(before[i])}</div>` : ''}<div class="add">+ ${esc(l)}</div>`));
      return `<h3>${KINDS[a.kind].name} <span class="mono">${KINDS[a.kind].dir}/${a.id}.yaml</span> · ${a.op === 'new' ? '新增' : '修改'}</h3><div class="diff">${lines.join('')}</div>`;
    }).join('');
  } else if (tab === 'who') {
    body = `<p class="lede">每一项内容是谁写的。智能体起草的，旁边是它的依据；由谁确认，也记在这里。评审人看的是同一份。</p>` + drafts.map((d) => `<h3>${KINDS[d.kind].name} <span class="mono">${d.id}</span></h3><table><tr><th>内容</th><th>谁写的</th><th>依据</th></tr>
      ${Object.entries(d.prov).map(([field, p]) => { const s = (AGENT[d.kind].suggestions.find((x) => x.field === field) || {}); return `<tr><td><b>${esc(field)}</b></td><td>${provBadge(d, field)}</td><td class="muted">${p.by === 'agent' ? esc(s.why || '见智能体的运行记录') : '—'}</td></tr>`; }).join('') || '<tr><td colspan="3" class="muted">没有改动的内容。</td></tr>'}</table>`).join('');
  } else if (tab === 'impact') {
    const metrics = [...new Set(cu.assets.flatMap((a) => (a.kind === 'metric' ? [a.id] : a.kind === 'tech' ? [(S.drafts['tech/' + a.id] || { data: IMPLS[a.id] }).data.metric] : a.kind === 'view' ? Object.values(IMPLS).filter((i) => i.view === a.id).map((i) => i.metric) : a.kind === 'dataset' ? Object.values(IMPLS).filter((i) => (viewNow(i.view) || { paths: [] }).paths.some((p) => p.path.includes(a.id))).map((i) => i.metric) : [])))];
    const groups = [...new Set(S.grants.filter((g) => metrics.some((m) => g.metrics === '*' || g.metrics.includes(m))).map((g) => g.to))];
    const noRegion = cu.assets.some((a) => a.kind === 'view' && !viewMembers((S.drafts['view/' + a.id] || { data: VIEWS[a.id] }).data).fields.some((f) => f.dim === 'region'));
    body = `<table><tr><th>受影响的</th><th>哪些</th><th>会怎样</th></tr>
      <tr><td>业务指标</td><td>${metrics.map((m) => (METRICS[m] || { name: m }).name).join('、') || '—'}</td><td>${cu.assets.some((a) => a.kind === 'tech' && a.op === 'new') ? '多一个实现；要求“实时”的查询从此有了回答者。主实现不变' : cu.assets.some((a) => a.kind === 'metric') ? '字典条目改变，版本加一；它的技术指标被标记为需要复审' : '定义不变，算法所依赖的数据集或视图变了'}</td></tr>
      <tr><td>数据检查</td><td>${needsData(cu) ? '粒度、关联键、对账基准、与主实现对账' : '—'}</td><td>${needsData(cu) ? '要对当前这批资产重跑；资产一改，旧报告失效' : '只涉及文字，不需要'}</td></tr>
      <tr><td>被授予的人</td><td>${groups.join('、') || '—'}</td><td>${noRegion ? '<b>范围按区域限定的人用不了新视图上的实现</b>：它没有区域字段' : '照常'}</td></tr>
      <tr><td>投影</td><td>${cu.assets.filter((a) => a.kind === 'dataset').map((a) => `cube ${a.id}`).concat(cu.assets.filter((a) => a.kind === 'view').map((a) => `view ${a.id}`)).join('、') || '—'}</td><td>发布时重新生成，模型摘要改变</td></tr></table>
      <a class="btn ghost" style="margin-top:12px" href="#/model/lineage/${cu.assets[0].kind === 'metric' ? 'metric' : cu.assets[0].kind}/${cu.assets[0].id}">在血缘图里看</a>`;
  } else if (tab === 'checks') {
    body = !needsData(cu) ? '<div class="note">这个变更只涉及文字，不需要在引擎上检查数据。</div>'
      : cu.checks ? `<div class="kpi"><div><b>${cu.checks.passed}</b><span>通过</span></div><div><b>${cu.checks.failed}</b><span>失败</span></div><div><b>${cu.checks.notRun}</b><span>未运行</span></div><div><b style="font-size:15px;line-height:34px">${cu.checks.at}</b><span>针对当前这批资产</span></div></div>
        <table style="margin-top:14px"><tr><th>检查</th><th>问什么</th><th>结果</th></tr>
        ${cu.assets.filter((a) => a.kind === 'dataset').map((a) => `<tr><td>粒度</td><td>${a.id} 的粒度键是否唯一</td><td><span class="tag green">通过</span></td></tr>`).join('')}
        ${cu.assets.filter((a) => a.kind === 'tech').map((a) => `<tr><td>试运行</td><td>${a.id} 按月取一行</td><td><span class="tag green">通过</span></td></tr><tr><td>与主实现对账</td><td>${a.id} 与主实现逐月比较</td><td><span class="tag green">通过</span>：重叠时期内每月一致</td></tr>`).join('')}</table>
        <p class="muted">“未运行”从不算作通过。报告用摘要绑定资产：资产一改，这份报告就失效。</p>`
        : '<div class="note bad">还没有针对这批资产的数据检查报告。在要求检查的业务线上，没有它就不能发布。</div>' + (has('engineer') || has('agent') ? `<button class="btn" onclick="A.runChecks('${id}')">运行数据检查</button>` : '<p class="muted">数据工程师可以运行。</p>');
  } else {
    body = (cu.talk.length ? cu.talk.map((t) => `<div class="sheet" style="margin-bottom:10px"><b>${t.by}</b><p style="margin:4px 0 0">${esc(t.text)}</p></div>`).join('') : '<p class="muted">还没有讨论。</p>')
      + `<div class="field"><textarea id="say" rows="2" placeholder="写一条意见"></textarea></div><button class="btn ghost" onclick="A.say('${id}')">发表</button>`;
  }
  page('changes', `
    ${crumb(['变更', '#/changes'], cu.id)}
    <div class="spread"><div><h1>${esc(cu.title)}</h1><div class="mono muted">${cu.id} · ${ORIGIN[cu.origin]}</div></div>${seal(cu.state)}</div>
    <div class="steps">${STEPS.map(([state, name], i) => `<span class="${i < at ? 'done' : i === at ? 'now' : ''}">${name}</span>`).join('')}</div>
    ${tabs('#/change/' + id, tab, [['overview', '概览'], ['diff', '差异'], ['who', '谁写的'], ['impact', '影响'], ['checks', '数据检查'], ['talk', `讨论（${cu.talk.length}）`]])}
    ${body}`);
};

// ---------------------------------------------------------------- releases

/** The admission checks of the next release: each says whether it holds and why. */
function admission(ready) {
  const drafts = ready.flatMap(draftsOf);
  const metrics = drafts.filter((d) => d.kind === 'metric');
  const noOwner = metrics.filter((d) => !(d.data.owner || '').trim());
  const invalid = drafts.filter((d) => ISSUES[d.kind](d.data, d).some((i) => i.tier < 3 && !i.hint));
  const unchecked = ready.filter((c) => needsData(c) && !c.checks);
  const open = drafts.filter((d) => provSummary(d).unconfirmed);
  const item = (ok, text, detail) => ({ ok, text, detail });
  return [
    ['含义与责任', [item(!noOwner.length, '每个业务指标都有负责人', noOwner.map((d) => d.id).join('、')), item(true, '每个变更都由作者之外的人批准', ''), item(!open.length, '智能体起草的内容都已有人确认', open.map((d) => d.id).join('、'))]],
    ['实现与安全', [item(!invalid.length, '第 1、2 层校验通过', invalid.map((d) => d.id).join('、')), item(!unchecked.length, '数据检查报告针对当前资产，且每项都通过', unchecked.map((c) => c.id + ' 没有报告').join('、')), item(true, '没有字段取自敏感列', '')]],
    ['交付与运行', [item(true, '投影成功：生成的 Cube 模型内核可以编译', ''), item(true, '绑定文件已生成', ''), item(true, '发布是资产文件的函数：同样的文件给出同样的版本', '')]],
  ];
}
ROUTES.releases = function pageReleases() {
  const waiting = S.changes.filter((c) => c.state === 'review');
  const ready = S.changes.filter((c) => c.state === 'approved');
  const checks = admission(ready);
  const ok = checks.every(([, items]) => items.every((i) => i.ok));
  const can = has('approver');
  page('releases', `
    <h1>发布</h1>
    <p class="lede">发布把已批准的变更做成一个版本。发布不等于生效：让一个版本生效是单独的一步，回滚就是让更早的版本生效。什么都不会被删除。</p>
    <h2>待评审</h2>${waiting.length ? `<table>${waiting.map((c) => `<tr class="link" onclick="location.hash='#/change/${c.id}/diff'"><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b></td><td>${PEOPLE[c.by].name} · ${ORIGIN[c.origin]}</td><td>${seal(c.state)}</td></tr>`).join('')}</table>` : '<p class="muted">没有等待评审的变更。</p>'}
    <h2>下一次发布</h2>${ready.length ? `<table>${ready.map((c) => `<tr><td class="mono">${c.id}</td><td><b>${esc(c.title)}</b></td><td>${c.assets.map((a) => KINDS[a.kind].name + ' ' + a.id).join('、')}</td></tr>`).join('')}</table>
      <h3>准入检查</h3><div class="cols three">${checks.map(([name, items]) => `<div class="sheet"><b>${name}</b>${items.map((i) => `<div class="adm ${i.ok ? 'ok' : 'no'}">${i.ok ? '✓' : '✗'} ${i.text}${i.ok || !i.detail ? '' : `<br><span class="muted">${esc(i.detail)}</span>`}</div>`).join('')}</div>`).join('')}</div>
      <button class="btn" style="margin-top:14px" ${can && ok ? '' : 'disabled'} onclick="A.release()">发布为新版本</button>${can ? (ok ? '' : ' <span class="muted">有准入检查没有通过。</span>') : ' <span class="muted">只有发布审批人可以发布。</span>'}` : '<p class="muted">没有已批准、等待发布的变更。</p>'}
    <h2>版本</h2><table><tr><th>版本</th><th>发布</th><th>内容</th><th>数据检查</th><th></th></tr>
      ${S.versions.slice().reverse().map((v) => `<tr><td><a href="#/release/${v.v}"><b style="font:700 17px var(--serif);text-decoration:underline">${v.v}</b></a></td><td>${v.at}<br><span class="muted">${v.by}</span></td><td>${esc(v.note)}</td><td>${v.checks}</td>
        <td>${v.v === S.effective ? '<span class="seal">生效中</span>' : can ? `<button class="btn ghost" onclick="A.effect('${v.v}')">${v.v < S.effective ? '回滚到此版本' : '使生效'}</button>` : ''}</td></tr>`).join('')}</table>`);
};
ROUTES.release = function pageRelease(v) {
  const version = S.versions.find((x) => x.v === v);
  if (!version) return ROUTES.releases();
  const at = S.versions.indexOf(version); const prev = at ? S.versions[at - 1].v : null;
  const assets = Object.entries(KINDS).flatMap(([kind, k]) => Object.values(k.all()).filter((a) => (kind === 'metric' ? implsOf(a.id, v).length : released(a, v))).map((a) => ({ kind, a, isNew: kind === 'metric' ? !prev || !implsOf(a.id, prev).length : !prev || !released(a, prev) })));
  page('releases', `${crumb(['发布', '#/releases'], v)}<div class="spread"><h1>版本 ${v}</h1>${v === S.effective ? '<span class="seal">生效中</span>' : ''}</div>
    <p class="lede">发布记录：这个版本里有什么、凭什么发布的。每个资产按摘要记录，所以事后能说清一个数字当时依据的是哪份定义。</p>
    <div class="cols"><div class="sheet"><dl><dt>发布</dt><dd>${version.at}，${version.by}</dd><dt>变更单元</dt><dd class="mono">${version.cu || '—'}</dd><dt>数据检查</dt><dd>${version.checks}（报告随发布保存）</dd>
      <dt>模型摘要</dt><dd class="mono">sha256:${hash12(v + 'm')}…</dd><dt>绑定文件</dt><dd class="mono">sha256:${hash12(v + 'b')}…</dd></dl></div>
      <div><div class="note">${prev ? `与上一个版本 ${prev} 相比：新增 ${assets.filter((x) => x.isNew).length} 个资产。` : '这是第一个版本。'}</div><a class="btn ghost" href="#/model/projection">看它生成的 Cube 模型</a></div></div>
    <h2>资产</h2><table><tr><th>种类</th><th>id</th><th>摘要</th><th></th></tr>${assets.map(({ kind, a, isNew }) => `<tr><td>${KINDS[kind].name}</td><td class="mono"><b>${a.id}</b></td><td class="mono muted">sha256:${hash12(v + kind + a.id)}…</td><td>${isNew ? '<span class="tag green">这个版本新增</span>' : ''}</td></tr>`).join('')}</table>`);
};

// ---------------------------------------------------------------- actions

Object.assign(A, {
  agentRun() {
    const brief = document.getElementById('brief').value.trim();
    if (!brief) return toast('先说清楚要它做什么');
    const run = { id: 'RUN-' + (S.runs.length + 1), brief, at: 0, done: false, cu: null, owner: S.user, steps: [
      { tool: '搜索已发布资产', result: '没有名称或同义词相近的业务指标。' },
      { tool: '读取业务指标的契约', result: '必填：名称、定义、文字公式、单位、负责人。' },
      { tool: '读取附上的文档', result: '《理赔经营分析口径手册》3.2 结案周期。' },
      { tool: '起草业务指标 claim_cycle_days', result: '定义、文字公式取自手册 3.2，逐项附了出处。' },
      { tool: '校验：第 1、2 层', result: '1 处未通过：缺少单位。' },
      { tool: '修复（第 1 轮，最多 3 轮）', result: '手册的示例报表以“天”为单位：补上单位，把握“中”。' },
      { tool: '校验：第 1、2 层', result: '通过。' },
      { tool: '向评审人提问', result: '手册没有说重开的赔案怎么算。' },
      { tool: '提出变更', result: '放入草稿。提交评审是人的事。' }] };
    S.runs.push(run); location.hash = '#/run/' + run.id;
  },
  runDone(run) {
    run.done = true;
    const d = draftOf('metric', 'claim_cycle_days', { id: 'claim_cycle_days', version: 1, name: '结案周期', definition: '', formula: '', unit: '', precision: 0, owner: PEOPLE[run.owner].name, synonyms: [] });
    AGENT.metric.suggestions.forEach((s) => { s.apply(d.data); d.prov[s.field] = { by: 'agent' }; });
    d.prov.名称 = { by: 'agent' };
    const cu = { id: 'CU-' + S.nextCu++, title: '新增业务指标「结案周期」', by: run.owner, state: 'draft', origin: 'agent', why: run.brief, assets: [{ kind: 'metric', id: 'claim_cycle_days', op: 'new' }], checks: null, questions: [{ text: AGENT.metric.questions[0], answer: '', by: '' }], talk: [{ by: '编写智能体', text: '依据见“谁写的”页签。单位是我从示例报表推断的，把握不高。' }] };
    S.changes.push(cu); run.cu = cu.id;
  },
  confirm(key, field) { S.drafts[key].prov[field].confirmed = me().name; route(); },
  confirmAll(key) { Object.values(S.drafts[key].prov).forEach((p) => { if (p.by === 'agent' && !p.confirmed) p.confirmed = me().name; }); route(); },
  answer(id, i) { const el = document.getElementById('q' + i); if (!el.value.trim()) return; Object.assign(cuOf(id).questions[i], { answer: el.value.trim(), by: me().name }); route(); },
  validate(id) { const cu = cuOf(id); if (blockers(cu).length) return toast('还有没解决的问题'); cu.state = 'validated'; delete cu.fresh; toast('第 1、2 层校验通过'); route(); },
  move(id, state, verb) { const cu = cuOf(id); cu.state = state; cu.talk.push({ by: me().name, text: verb + '。' }); toast(verb); route(); },
  say(id) { const el = document.getElementById('say'); if (el.value.trim()) { cuOf(id).talk.push({ by: me().name, text: el.value.trim() }); route(); } },
  runChecks(id) { toast('正在引擎上运行数据检查…'); setTimeout(() => { cuOf(id).checks = { at: today(), passed: 19, failed: 0, notRun: 0 }; toast('19 项通过，0 项失败，0 项未运行'); route(); }, 900); },
  release() {
    const ready = S.changes.filter((c) => c.state === 'approved');
    const [year, month] = S.versions[S.versions.length - 1].v.split('-').map(Number);
    const v = month === 12 ? `${year + 1}-01` : `${year}-${String(month + 1).padStart(2, '0')}`;
    ready.forEach((c) => {
      c.state = 'released';
      c.assets.forEach((a) => {
        const key = a.kind + '/' + a.id; const d = S.drafts[key]; const store = KINDS[a.kind].all();
        if (d) { store[d.data.id] = Object.assign(d.data, { since: store[a.id] && store[a.id].since ? store[a.id].since : v, version: (store[a.id] ? store[a.id].version || 1 : 0) + (a.op === 'edit' ? 1 : store[a.id] ? 0 : 1) }); delete S.drafts[key]; }
        if (a.kind === 'tech') { const t = store[a.id]; t.kind = t.type === 'ratio' ? 'ratio' : t.kind || 'sum'; t.tolerance = Number(t.tolerance) || undefined; t.dims = techFacts(t).dims; t.definition = techFacts(t).definition; }
      });
    });
    S.versions.push({ v, at: '今天', by: me().name, note: ready.map((c) => c.title).join('；'), checks: ready.some((c) => c.checks) ? '19 项通过' : '不涉及数据', cu: ready.map((c) => c.id).join(' ') });
    log(`发布版本 ${v}`, ready.map((c) => c.id).join('、'));
    toast(`已发布版本 ${v}。它还没有生效。`); route();
  },
  effect(v) { const back = v < S.effective; S.effective = v; S.ex = null; log(`${back ? '回滚：' : ''}使版本 ${v} 生效`, back ? '回滚' : '发布'); toast(`版本 ${v} 现在生效`); route(); },
});
