'use strict';
// Home, and what governs a definition on its way into effect: change units and
// their review, releases, data checks, access. Then operations.

const cuRow = (c) => `<tr><td><a href="#/change/${c.id}/overview">${c.id}</a></td><td>${esc(c.title)}</td><td class="muted">${PEOPLE[c.by].name} · ${ORIGIN[c.origin]}</td><td>${stateTag(c.state)}</td></tr>`;

// ---------------------------------------------------------------- home, recents

ROUTES.home = function pageHome() {
  const p = me(); const blocks = [];
  if (canAssist() && has('owner', 'engineer')) {
    blocks.push(`<section class="ask-box"><label>交给助手起草</label><div class="row"><input type="text" id="brief" value="${has('owner') ? '根据《理赔经营分析口径手册》第 3 章，起草业务指标「结案周期」' : '根据 stream.payment_events 起草一个数据集，给实时已付赔款用'}" onkeydown="if(event.key==='Enter')A.asstAsk(this.value)">
      <button class="btn" onclick="A.asstAsk(document.getElementById('brief').value)">开始</button></div><small>它起草、校验并提出变更；提交、批准和发布由人来做。</small></section>`);
  }
  if (has('owner', 'engineer')) {
    const mine = S.changes.filter((c) => c.by === S.user && c.state !== 'released');
    blocks.push(`<h2>我的变更</h2>${mine.length ? `<table id="my-changes">${mine.map(cuRow).join('')}</table>` : empty('没有进行中的变更。')}`);
  }
  if (has('approver')) {
    const waiting = S.changes.filter((c) => c.state === 'review'); const ready = S.changes.filter((c) => c.state === 'approved');
    blocks.push(`<h2>等我评审</h2>${waiting.length ? `<table>${waiting.map(cuRow).join('')}</table>` : empty('没有。')}
      <h2>可以发布</h2>${ready.length ? `<table>${ready.map(cuRow).join('')}</table><p><a class="btn ghost" href="#/releases">去发布</a></p>` : empty('没有已批准、等待发布的变更。')}`);
  }
  if (has('domain')) {
    const open = S.requests.filter((r) => r.state === 'open');
    blocks.push(`<h2>访问申请</h2>${open.length ? `<table>${open.map((r) => `<tr><td>${PEOPLE[r.who].name} <span class="muted">${PEOPLE[r.who].group}</span></td><td>${METRICS[r.metric].name}</td><td class="muted">${esc(r.why)}</td><td class="num"><a class="btn ghost small" href="#/access/requests">处理</a></td></tr>`).join('')}</table>` : empty('没有待处理的申请。')}
      <h2>即将到期的授权</h2><table>${S.grants.filter((g) => g.until < '2027-07').map((g) => `<tr><td>${g.to}</td><td>${g.metrics === '*' ? '全部指标' : g.metrics.map((m) => METRICS[m].name).join('、')}</td><td class="mono">${g.until}</td></tr>`).join('')}</table>`);
  }
  if (has('analyst')) {
    const mine = metricsIn().filter((m) => scopesOf(p, m.id) !== undefined);
    blocks.push(`<h2>我能问的指标</h2><table>${mine.map((m) => `<tr><td><a class="ref" href="#/metric/${m.id}/overview">${icon('book')}${m.name}</a></td><td class="wrap muted">${esc(m.definition)}</td><td>${esc(scopeText(scopesOf(p, m.id)))}</td><td class="num"><a class="btn ghost small" href="#/explore/${m.id}">探索</a></td></tr>`).join('')}</table>
      <h2>我的申请</h2>${S.requests.filter((r) => r.who === S.user).map((r) => `<div class="req">${METRICS[r.metric].name} ${r.state === 'open' ? tag('等域负责人处理', 'amber') : r.state === 'granted' ? tag('已授予', 'green') : tag('未通过')}</div>`).join('') || empty('没有。')}`);
  }
  if (has('operator')) blocks.push(`<h2>服务</h2><div class="stats"><div><b>3 / 3</b><span>指标服务副本</span></div><div><b>3 / 3</b><span>编译服务副本</span></div><div><b>0</b><span>今日失败</span></div><div><b>2 / 2</b><span>数据源可达</span></div></div>`);
  if (has('agent')) blocks.push(`<h2>工具</h2><table><tr><td>了解</td><td>搜索已发布资产；描述数据源；读取某种资产的契约</td></tr><tr><td>起草</td><td>起草一个资产；给字段附上依据；向评审人提问</td></tr><tr><td>检查</td><td>校验；试运行；与基准对账</td></tr><tr><td>提交</td><td>差异和影响；提出变更</td></tr><tr><td>不在清单上</td><td>批准、发布、使生效、授权</td></tr></table>`);
  const recent = S.recents.filter((r) => r.hash !== '#/home').slice(0, 5);
  if (recent.length) blocks.push(`<h2>最近</h2><table>${recent.map((r) => `<tr><td><a href="${r.hash}">${esc(r.title)}</a></td><td class="num mono muted">${r.at}</td></tr>`).join('')}</table>`);
  page('home', `${head({ title: `${p.name}`, sub: `${p.title} · ${esc(p.group)} · property / claims` })}${blocks.join('')}`);
};
ROUTES.recents = function pageRecents() {
  page('recents', `${head({ title: '最近' })}${S.recents.length ? `<table>${S.recents.map((r) => `<tr><td><a href="${r.hash}">${esc(r.title)}</a></td><td class="num mono muted">${r.at}</td></tr>`).join('')}</table>` : empty('这次会话里还没有打开过什么。')}`);
};
ROUTES.settings = function pageSettings() {
  page('catalog', `${head({ title: '助手的说明', sub: '起草时助手会遵守的约定。业务线的说明对所有人生效，个人的只对自己。' })}
    <div class="grid2">${panel('业务线：property / claims', '<textarea rows="7" disabled>金额类度量命名为 paid、incurred、reserved，不带单位后缀。\n字段名与已发布数据集里代表同一维度的字段保持一致。\n流式数据集必须有强制过滤排除冲正事件，除非业务负责人另有说明。\n备选实现必须写偏差说明。</textarea><p class="hint">由业务负责人和数据工程师维护，经变更单元修改。</p>')}
      ${panel('个人', '<textarea rows="7" placeholder="例如：描述用一句话，不超过 40 字。"></textarea><p class="hint">只影响你自己的会话。</p>')}</div>
    <h2>模型</h2>${kv([['端点', '由部署方配置'], ['模型', `<span class="mono" id="model">${S.model.name} ${S.model.version}</span>`], ['发给模型的', '表的结构和画像、已发布的定义、你附上的文档'], ['不发给模型的', '任何一行数据'], ['记录', '每次起草所用的模型和版本，写进“谁写的”']])}
    <p class="hint">助手是编写侧的一个独立服务，不持有引擎的查询凭据。没有配置模型时助手不可用，其余照常。</p>`, '助手的说明');
};

// ---------------------------------------------------------------- change units

ROUTES.changes = function pageChanges() {
  page('changes', `${head({ title: '变更', sub: '定义的每一处改动都经过变更单元：一次修改涉及的资产放在一起，一起评审，一起生效。' })}
    <table><tr><th>编号</th><th>标题</th><th>资产</th><th>作者</th><th>状态</th><th>数据检查</th></tr>${S.changes.map((c) => `<tr><td><a href="#/change/${c.id}/overview">${c.id}</a></td><td>${esc(c.title)}</td><td class="muted">${c.assets.map((a) => a.id).join('、')}</td><td>${PEOPLE[c.by].name}<div class="muted">${ORIGIN[c.origin]}</div></td><td>${stateTag(c.state)}</td>
      <td>${c.checks ? tag(`${c.checks.passed} 项通过`, 'green') : needsData(c) ? tag('未运行', 'amber') : '<span class="muted">不涉及数据</span>'}</td></tr>`).join('')}</table>`, '变更');
};

ROUTES.change = function pageChange(id, tab = 'overview') {
  const cu = cuOf(id);
  if (!cu) return ROUTES.changes();
  const mine = cu.by === S.user || (me().agent && cu.origin !== 'person');
  const drafts = draftsOf(cu);
  const block = blockers(cu);
  const actions = [`<button class="btn ghost" onclick="A.exportChange('${id}')">导出为文件</button>`];
  if ((has('engineer') || has('agent')) && needsData(cu) && !cu.checks && cu.state !== 'released') actions.push(`<button class="btn ghost" onclick="A.runChecks('${id}')">运行数据检查</button>`);
  if (mine && cu.state === 'draft') actions.push(`<button class="btn" id="validate" ${block.length ? 'disabled' : ''} onclick="A.validate('${id}')">校验</button>`);
  if (mine && cu.state === 'validated') actions.push(`<button class="btn" onclick="A.move('${id}','review','${me().agent ? '提出变更' : '提交评审'}')">${me().agent ? '提出变更' : '提交评审'}</button>`);
  if (has('approver') && cu.by !== S.user && cu.state === 'review') actions.push(`<button class="btn ghost" onclick="A.move('${id}','draft','要求修改')">要求修改</button><button class="btn" onclick="A.move('${id}','approved','批准')">批准</button>`);
  let body = '';
  if (tab === 'overview') {
    const sum = drafts.reduce((acc, d) => { const p = provSummary(d); return { people: acc.people + p.people, agent: acc.agent + p.agent, open: acc.open + p.unconfirmed }; }, { people: 0, agent: 0, open: 0 });
    const hint = cu.state === 'review' ? (mine ? '已提交。作者不能批准自己的变更。' : has('approver') ? '' : '评审中。只有发布审批人可以批准。') : cu.state === 'approved' ? '已批准，进入下一次发布。' : '';
    body = `<div class="split"><div>
      ${block.length && cu.state === 'draft' ? note(`<b>还不能提交</b><ul id="blockers">${block.map((b) => `<li>${esc(b)}</li>`).join('')}</ul>`, 'bad') : ''}${hint ? note(hint) : ''}
      <h2>资产 <small>${cu.assets.length}</small></h2><table><tr><th>资产</th><th>种类</th><th></th><th>校验</th><th>待确认</th></tr>${cu.assets.map((a) => { const d = S.drafts[a.kind + '/' + a.id]; const bad = d ? blocking(a.kind, d.data).length : 0; const open = d ? provSummary(d).unconfirmed : 0; return `<tr><td>${assetLink(a.kind, a.id)}</td><td>${KINDS[a.kind].name}</td><td>${a.op === 'new' ? '新增' : '修改'}</td><td>${cu.state === 'released' ? tag('已发布', 'green') : bad ? tag(bad + ' 处未通过', 'red') : tag('通过', 'green')}</td><td>${open ? tag(open + ' 项', 'amber') : '—'}</td></tr>`; }).join('')}</table>
      ${cu.questions.length ? `<h2>助手留下的问题 <small>${cu.questions.length}</small></h2>${cu.questions.map((q, i) => `<div class="qa"><b>${esc(q.text)}</b>${q.answer ? `<p>${esc(q.answer)} <span class="muted">— ${q.by}</span></p>` : mine && !me().agent ? `<div class="row"><input type="text" id="q${i}" placeholder="你的回答"><button class="btn ghost small" onclick="A.answer('${id}',${i})">回答</button></div>` : '<p class="muted">等作者回答。</p>'}</div>`).join('')}` : ''}</div>
      <aside>${panel('关于', kv([['为了什么', esc(cu.why)], ['作者', `${PEOPLE[cu.by].name} · ${PEOPLE[cu.by].title}`], ['怎么写的', `<span id="origin">${ORIGIN[cu.origin]}</span>`], sum.agent && ['助手起草', `${sum.agent} 项${sum.open ? `，<b>${sum.open} 项待确认</b>` : '，均已确认'}`], ['人填写', `${sum.people} 项`],
        ['数据检查', cu.checks ? `${cu.checks.passed} 项通过 · ${cu.checks.at}` : needsData(cu) ? '未运行' : '不涉及数据']]))}</aside></div>`;
  } else if (tab === 'diff') {
    body = cu.assets.map((a) => {
      const d = S.drafts[a.kind + '/' + a.id]; const was = KINDS[a.kind].all()[a.id];
      const file = `<h2><span class="mono">${KINDS[a.kind].dir}/${a.id}.yaml</span> <small>${a.op === 'new' ? '新增' : '修改'}</small></h2>`;
      if (!d) return `${file}${empty('已发布。')}`;
      const after = TEXT[a.kind](d.data); const before = a.op === 'edit' && was ? TEXT[a.kind](was) : [];
      const lines = a.op === 'new' ? after.map((l) => `<div class="add">+ ${esc(l)}</div>`) : after.map((l, i) => (before[i] === l ? `<div>  ${esc(l)}</div>` : `${before[i] ? `<div class="del">- ${esc(before[i])}</div>` : ''}<div class="add">+ ${esc(l)}</div>`));
      return `${file}<div class="diff">${lines.join('')}</div>`;
    }).join('');
  } else if (tab === 'who') {
    const who = (p) => (p.model ? `助手 <span class="muted">${p.model}</span>` : '外部智能体');
    const cell = (d, field, p) => (p.by !== 'agent' ? esc(p.by) : p.confirmed ? `${who(p)} 起草 · ${p.confirmed} 已确认` : `${who(p)} ${tag('待确认', 'amber')}${me().agent ? '' : ` <button class="btn link" onclick="A.confirm('${d.kind}/${d.id}','${field}')">确认</button>`}`);
    body = drafts.map((d) => { const easy = Object.values(d.prov).filter((p) => p.by === 'agent' && !p.confirmed && sure(p)).length; return `<h2>${assetLink(d.kind, d.id)}${easy && !me().agent ? ` <button class="btn ghost small" onclick="A.confirmAll('${d.kind}/${d.id}')">确认把握高的（${easy}）</button>` : ''}</h2><table class="written"><tr><th>内容</th><th>谁写的</th><th>把握</th><th>依据</th></tr>
      ${Object.entries(d.prov).map(([field, p]) => { const sg = (AGENT[d.kind].suggestions.find((x) => x.field === field) || {}); return `<tr><td>${esc(field)}</td><td class="by">${cell(d, field, p)}</td><td class="conf">${p.by === 'agent' ? (p.conf ? (sure(p) ? p.conf : tag(p.conf, 'amber')) : '—') : ''}</td><td class="muted wrap">${p.by === 'agent' ? esc(sg.why || (p.model ? '见助手的运行记录' : '经编写接口写入')) : ''}</td></tr>`; }).join('') || '<tr><td colspan="4" class="muted">没有改动的内容。</td></tr>'}</table>`; }).join('') + '<p class="hint">把握高的可以一起确认；把握不高的要逐个确认。评审人看到的是同一份。</p>';
  } else if (tab === 'impact') {
    const metrics = [...new Set(cu.assets.flatMap((a) => (a.kind === 'metric' ? [a.id] : a.kind === 'tech' ? [assetNow('tech', a.id).metric] : a.kind === 'view' ? Object.values(IMPLS).filter((i) => i.view === a.id).map((i) => i.metric) : a.kind === 'dataset' ? Object.values(IMPLS).filter((i) => (viewNow(i.view) || { paths: [] }).paths.some((p) => p.path.includes(a.id))).map((i) => i.metric) : [])))];
    const groups = [...new Set(S.grants.filter((g) => metrics.some((m) => g.metrics === '*' || g.metrics.includes(m))).map((g) => g.to))];
    const noRegion = cu.assets.some((a) => a.kind === 'view' && !viewMembers(assetNow('view', a.id)).fields.some((f) => f.dim === 'region'));
    body = `<table><tr><th>受影响的</th><th></th><th>会怎样</th></tr>
      <tr><td>业务指标</td><td>${metrics.map((m) => (METRICS[m] || { name: m }).name).join('、') || '—'}</td><td>${cu.assets.some((a) => a.kind === 'tech' && a.op === 'new') ? '多一个实现；要求“实时”的查询从此有了回答者。主实现不变' : cu.assets.some((a) => a.kind === 'metric') ? '字典条目改变，版本加一；它的技术指标需要复审' : '定义不变，所依赖的数据集或视图变了'}</td></tr>
      <tr><td>数据检查</td><td>${needsData(cu) ? '粒度、关联键、对账基准、与主实现对账' : '—'}</td><td>${needsData(cu) ? '对当前这批资产重跑；资产一改，旧报告失效' : '只涉及文字，不需要'}</td></tr>
      <tr><td>被授予的组</td><td>${groups.join('、') || '—'}</td><td>${noRegion ? '<b>范围按区域限定的人用不了新视图上的实现</b>：它没有区域字段' : '照常'}</td></tr>
      <tr><td>生成的模型</td><td>${cu.assets.filter((a) => a.kind === 'dataset').map((a) => `cube ${a.id}`).concat(cu.assets.filter((a) => a.kind === 'view').map((a) => `view ${a.id}`)).join('、') || '—'}</td><td>发布时重新生成，模型摘要改变</td></tr></table>
      <p><a class="btn ghost" href="#/catalog/lineage/${cu.assets[0].kind}/${cu.assets[0].id}">在血缘里看</a></p>`;
  } else if (tab === 'checks') {
    body = !needsData(cu) ? empty('这个变更只涉及文字，不需要在引擎上检查数据。')
      : cu.checks ? `<div class="stats"><div><b>${cu.checks.passed}</b><span>通过</span></div><div><b>${cu.checks.failed}</b><span>失败</span></div><div><b>${cu.checks.notRun}</b><span>未运行</span></div><div><b class="mono">${cu.checks.at}</b><span>针对当前这批资产</span></div></div>
        <table><tr><th>检查</th><th>对象</th><th>结果</th></tr>
        ${cu.assets.filter((a) => a.kind === 'dataset').map((a) => `<tr><td>粒度</td><td class="mono">${a.id}</td><td>${tag('通过', 'green')}</td></tr>`).join('')}
        ${cu.assets.filter((a) => a.kind === 'tech').map((a) => `<tr><td>试运行</td><td class="mono">${a.id}</td><td>${tag('通过', 'green')}</td></tr><tr><td>与主实现对账</td><td class="mono">${a.id}</td><td>${tag('通过', 'green')} 重叠时期内每月一致</td></tr>`).join('')}</table>
        <p class="hint">未运行不算通过。报告用摘要绑定资产：资产一改，报告失效。</p>`
        : note('还没有针对这批资产的数据检查报告。没有它不能发布。', 'bad') + (has('engineer') || has('agent') ? '' : '<p class="hint">数据工程师可以运行。</p>');
  } else {
    body = (cu.talk.length ? cu.talk.map((t) => `<div class="qa"><b>${t.by}</b><p>${esc(t.text)}</p></div>`).join('') : empty('还没有讨论。'))
      + `<div class="field"><textarea id="say" rows="2" placeholder="写一条意见"></textarea></div><button class="btn ghost" onclick="A.say('${id}')">发表</button>`;
  }
  page('changes', `${head({ path: crumb(['变更', '#/changes'], cu.id), title: esc(cu.title), tags: stateTag(cu.state), sub: `<span class="mono">${cu.id}</span> · ${PEOPLE[cu.by].name} · ${ORIGIN[cu.origin]}`, actions: actions.join('') })}
    ${tabs('#/change/' + id, tab, [['overview', '概览'], ['diff', '差异'], ['who', '谁写的'], ['impact', '影响'], ['checks', '数据检查'], ['talk', `讨论 ${cu.talk.length}`]])}${body}`, `${cu.id} ${cu.title}`);
};

// ---------------------------------------------------------------- releases, data checks

ROUTES.releases = function pageReleases() {
  const waiting = S.changes.filter((c) => c.state === 'review');
  const ready = S.changes.filter((c) => c.state === 'approved');
  const checks = admission(ready);
  const ok = checks.every(([, items]) => items.every((i) => i.ok));
  const can = has('approver');
  page('releases', `${head({ title: '发布', sub: '发布生成一个版本，不改变生效的内容；让一个版本生效是单独的一步，回滚就是让更早的版本生效。',
    actions: ready.length ? `<button class="btn" id="release" ${can && ok ? '' : 'disabled'} onclick="A.release()">发布为新版本</button>` : '' })}
    <h2>下一次发布 <small>${ready.length} 个已批准的变更</small></h2>${ready.length ? `<table>${ready.map(cuRow).join('')}</table>
      <h3>准入检查</h3><table id="admission">${checks.map(([name, items]) => items.map((i, n) => `<tr>${n ? '' : `<td rowspan="${items.length}" class="grp">${name}</td>`}<td>${i.text}${i.ok || !i.detail ? '' : `<div class="muted">${esc(i.detail)}</div>`}</td><td class="num">${i.ok ? tag('通过', 'green') : tag('未通过', 'red')}</td></tr>`).join('')).join('')}</table>
      ${can ? '' : '<p class="hint">只有发布审批人可以发布。</p>'}` : empty('没有已批准、等待发布的变更。')}
    <h2>评审中 <small>${waiting.length}</small></h2>${waiting.length ? `<table>${waiting.map(cuRow).join('')}</table>` : empty('没有等待评审的变更。')}
    <h2>版本</h2><table id="versions"><tr><th>版本</th><th>发布</th><th>内容</th><th>数据检查</th><th></th></tr>
      ${S.versions.slice().reverse().map((v) => `<tr><td><a href="#/release/${v.v}" class="ver">${v.v}</a> ${v.v === S.effective ? tag('生效中', 'green') : ''}</td><td>${v.at} · ${v.by}</td><td class="muted wrap">${esc(v.note)}</td><td>${v.checks}</td>
        <td class="num">${v.v !== S.effective && can ? `<button class="btn ghost small" onclick="A.effect('${v.v}')">${v.v < S.effective ? '回滚到此版本' : '使生效'}</button>` : ''}</td></tr>`).join('')}</table>`, '发布');
};
ROUTES.release = function pageRelease(v) {
  const version = S.versions.find((x) => x.v === v);
  if (!version) return ROUTES.releases();
  const at = S.versions.indexOf(version); const prev = at ? S.versions[at - 1].v : null;
  const assets = Object.entries(KINDS).flatMap(([kind, k]) => Object.values(k.all()).filter((a) => (kind === 'metric' ? implsOf(a.id, v).length : released(a, v))).map((a) => ({ kind, a, isNew: kind === 'metric' ? !prev || !implsOf(a.id, prev).length : !prev || !released(a, prev) })));
  page('releases', `${head({ path: crumb(['发布', '#/releases'], v), title: `版本 ${v}`, tags: v === S.effective ? tag('生效中', 'green') : '', sub: '发布记录', actions: '<a class="btn ghost" href="#/catalog/model">生成的模型</a>' })}
    <div class="split"><div><h2>资产 <small>${assets.length}，其中 <span id="new-assets">${assets.filter((x) => x.isNew).length}</span> 个在这个版本新增</small></h2>
      <table><tr><th>资产</th><th>种类</th><th>摘要</th><th></th></tr>${assets.map(({ kind, a, isNew }) => `<tr><td>${assetLink(kind, a.id)}</td><td>${KINDS[kind].name}</td><td class="mono muted">sha256:${hash12(v + kind + a.id)}…</td><td>${isNew ? tag('新增', 'blue') : ''}</td></tr>`).join('')}</table></div>
      <aside>${panel('关于', kv([['发布', `${version.at} · ${version.by}`], ['变更', `<span class="mono">${version.cu || '—'}</span>`], ['批准', `<span id="approved">${esc(version.approved || '—')}</span>`], ['数据检查', version.checks], ['模型摘要', `<span class="mono">sha256:${hash12(v + 'm')}…</span>`], ['绑定文件', `<span class="mono">sha256:${hash12(v + 'b')}…</span>`], ['上一个版本', prev || '—']]))}</aside></div>`, `版本 ${v}`);
};
ROUTES.quality = function pageQuality() {
  const open = S.changes.filter((c) => needsData(c) && c.state !== 'released');
  page('quality', `${head({ title: '数据检查', sub: '第 3 层校验：在引擎上证明数据集声明的粒度和关联、技术指标与基准和主实现一致。' })}
    <h2>变更</h2>${open.length ? `<table><tr><th>变更</th><th>标题</th><th>报告</th><th></th></tr>${open.map((c) => `<tr><td><a href="#/change/${c.id}/checks">${c.id}</a></td><td>${esc(c.title)}</td><td>${c.checks ? `${tag(c.checks.passed + ' 通过', 'green')} ${c.checks.failed} 失败 · ${c.checks.notRun} 未运行 <span class="mono muted">${c.checks.at}</span>` : tag('未运行', 'amber')}</td>
      <td class="num">${!c.checks && has('engineer') ? `<button class="btn ghost small" onclick="A.runChecks('${c.id}')">运行</button>` : ''}</td></tr>`).join('')}</table>` : empty('没有需要数据检查的变更。')}
    <h2>版本</h2><table><tr><th>版本</th><th>报告</th><th>结果</th></tr>${S.versions.slice().reverse().map((v) => `<tr><td><a href="#/release/${v.v}">${v.v}</a></td><td class="mono muted">${v.at}</td><td>${v.checks}</td></tr>`).join('')}</table>
    <p class="hint">未运行不算通过：没有连接、引擎还不能执行、或与主实现没有重叠的时期，都记为未运行并写明原因。</p>`, '数据检查');
};

// ---------------------------------------------------------------- access

ROUTES.access = function pageAccess(tab = 'grants') {
  let body = '';
  if (tab === 'grants') {
    body = `<table id="grants"><tr><th>对象</th><th>指标</th><th>行范围</th><th>有效至</th><th>理由</th><th>授予人</th><th></th></tr>
      ${S.grants.map((g) => `<tr><td>${g.to}</td><td>${g.metrics === '*' ? '业务线的全部指标' : g.metrics.map((m) => METRICS[m].name).join('、')}</td><td>${Object.keys(g.scope).length ? esc(scopeWords(g.scope)) : '<span class="muted">全部行</span>'}</td><td class="mono">${g.until}</td><td class="muted">${esc(g.why)}</td><td>${g.pending ? tag('待第二人批准', 'amber') : g.second ? `<span class="muted">${g.by}、${g.second}</span>` : `<span class="muted">${g.by}</span>`}</td>
        <td class="num">${g.pending && g.by !== me().name ? `<button class="btn small" onclick="A.grantApprove('${g.id}')">批准</button> ` : ''}<button class="btn link" onclick="A.revoke('${g.id}')">撤销</button></td></tr>`).join('')}</table>
      <p class="hint">范围用维度和取值表达，不用表和列，所以对每个实现、每个引擎都成立。没有范围所用维度的实现不会用来回答这个人；没有实现可用时查询被拒绝。范围不能按时间来说。</p>`;
  } else if (tab === 'requests') {
    body = `<table id="requests"><tr><th>谁</th><th>指标</th><th>理由</th><th></th></tr>${S.requests.map((r) => `<tr><td>${PEOPLE[r.who].name}<div class="muted">${PEOPLE[r.who].group}</div></td><td>${METRICS[r.metric].name}</td><td class="muted">${esc(r.why)}</td>
      <td class="num">${r.state === 'open' ? `<button class="btn ghost small" onclick="A.decide('${r.id}',false)">不通过</button> <button class="btn small" onclick="A.decide('${r.id}',true)">按该组现有范围授予</button>` : r.state === 'granted' ? tag('已授予', 'green') : tag('未通过')}</td></tr>`).join('')}</table>`;
  } else if (tab === 'roles') {
    const roles = [['analyst', '分析师', '阅读并询问被授予的指标'], ['owner', '业务负责人', '起草和校验；批准自己域的定义'], ['engineer', '数据工程师', '起草和校验；运行数据检查'], ['approver', '发布审批人', '批准变更；发布、使生效、回滚'], ['domain', '域负责人', '授权和撤销；以他人身份查看'], ['operator', '运维人员', '查看服务、执行和失败'], ['agent', '外部智能体', '读、起草、校验、提出变更']];
    body = `<table><tr><th>角色</th><th>可以</th><th>成员</th></tr>${roles.map(([id, name, can]) => `<tr><td>${name}</td><td>${can}</td><td>${Object.values(PEOPLE).filter((p) => p.roles.includes(id)).map((p) => tag(p.name)).join(' ') || '—'}</td></tr>`).join('')}</table>
      <p class="hint">角色决定能做什么，授权决定能看到什么数据，两者分开。人和组来自身份提供方。</p>`;
  } else if (tab === 'accounts') {
    body = `<table><tr><th>账号</th><th>说明</th><th>可以代表的组</th><th>授予人</th><th>最近使用</th></tr>${S.accounts.map((a) => `<tr><td class="mono">${a.id}</td><td>${a.name}</td><td>${a.actsFor.map((g) => tag(g)).join(' ')}</td><td>${a.by}</td><td class="muted">${a.last}</td></tr>`).join('')}</table>
      <p class="hint">服务账号替它指名的人询问：数字按那个人的范围限定，依据里同时写着两者。账号本身不被授予数据。</p>`;
  } else if (tab === 'viewas') {
    body = `<table><tr><th>人</th><th>组</th><th>可见指标与范围</th><th></th></tr>${Object.entries(PEOPLE).filter(([id, p]) => id !== S.user && !p.agent).map(([id, p]) => {
      const lines = metricsIn().map((m) => [m, scopesOf(p, m.id)]).filter(([, s]) => s !== undefined).map(([m, s]) => `${m.name}：${esc(scopeText(s))}`);
      return `<tr><td>${p.name}<div class="muted">${p.title}</div></td><td>${p.group}</td><td>${lines.join('<br>') || '<span class="muted">无</span>'}</td><td class="num"><button class="btn ghost small" onclick="A.viewAs('${id}')">以此身份查看</button></td></tr>`;
    }).join('')}</table>`;
  } else {
    body = `<table id="audit"><tr><th>时间</th><th>谁</th><th>做了什么</th><th>理由</th></tr>${S.audit.slice().reverse().map((a) => `<tr><td class="mono muted">${a.at}</td><td>${a.who}</td><td>${esc(a.what)}</td><td class="muted">${esc(a.why || '')}</td></tr>`).join('')}</table>`;
  }
  const open = S.requests.filter((r) => r.state === 'open').length;
  page('access', `${head({ title: '访问', sub: '人从组织的身份提供方登录；这里决定谁可以询问哪些指标、看到哪些行。', actions: tab === 'grants' ? `<button class="btn" onclick="A.grantDialog()">授予</button>` : '' })}
    ${tabs('#/access', tab, [['grants', '授权'], ['requests', `申请${open ? ' ' + open : ''}`], ['roles', '角色'], ['accounts', '服务账号'], ['viewas', '以他人身份查看'], ['audit', '审计']])}${body}`, '访问');
};

// ---------------------------------------------------------------- operations

ROUTES.ops = function pageOps(tab = 'services') {
  let body = ''; let title = '服务';
  if (tab === 'executions') {
    title = '执行';
    const counts = {};
    S.execs.filter((e) => e.outcome !== 'ok').forEach((e) => { counts[e.outcome] = (counts[e.outcome] || 0) + 1; });
    body = `<table><tr><th>编号</th><th>时间</th><th>谁</th><th>指标</th><th>实现</th><th>结果</th></tr>
      ${S.execs.slice().reverse().map((e) => `<tr><td class="mono">${e.no}</td><td class="mono muted">${e.at}</td><td>${e.who}</td><td>${METRICS[e.metric].name}</td><td class="mono">${e.impl}</td><td>${e.outcome === 'ok' ? tag('成功', 'green') : tag(esc(e.outcome), 'red')}</td></tr>`).join('')}</table>
      <h2>拒绝，按原因</h2>${Object.keys(counts).length ? `<table>${Object.entries(counts).map(([k, n]) => `<tr><td>${esc(k)}</td><td class="num">${n}</td></tr>`).join('')}</table>` : empty('没有。')}
      <p class="hint">这里看得到调用如何结束，看不到任何指标的数字。</p>`;
  } else if (tab === 'runs') {
    title = '助手运行';
    body = `${S.runs.length ? `<table id="runs"><tr><th>运行</th><th>时间</th><th>谁</th><th>任务</th><th class="num">工具调用</th><th>变更</th></tr>${S.runs.map((r) => `<tr><td class="mono">${r.id}</td><td class="mono muted">${r.at}</td><td>${r.who}</td><td class="wrap">${esc(r.brief)}</td><td class="num">${r.tools}</td><td>${r.cu || '—'}</td></tr>`).join('')}</table>` : empty('这次会话里助手还没有运行过。')}
      <p class="hint">助手只出现在编写这一侧。指标服务的链路里没有生成式模型。</p>`;
  } else if (tab === 'findings') {
    title = '发现';
    const fix = canAssist() && has('owner', 'engineer');
    body = `<table><tr><th>发现</th><th>对象</th><th></th></tr>
      <tr><td>基准漂移<div class="muted">案均赔款 2026-06 与财务月报相差 3.1%，超过 0.1% 的容差。</div></td><td>${allowed('catalog') ? assetLink('baseline', 'severity_2026') : 'severity_2026'}</td><td class="num muted">需要人核对来源</td></tr>
      <tr><td>常见的拒绝<div class="muted">过去 7 天，「年累计已付赔款」有 14 次查询因为没给时期被拒绝。</div></td><td>${allowed('catalog') ? assetLink('metric', 'paid_year_to_date') : 'paid_year_to_date'}</td><td class="num">${fix ? `<button class="btn ghost small" onclick="A.findingFix()">让助手起草修改</button>` : ''}</td></tr>
      <tr><td>看起来重复<div class="muted">「已决赔付」作为同义词出现在两个草稿里。</div></td><td>${allowed('catalog') ? `<a href="#/catalog/metric">业务指标</a>` : '业务指标'}</td><td class="num muted">需要人判断</td></tr></table>
      <p class="hint">由运行数据得出，只是提议，不改变任何东西。</p>`;
  } else {
    body = `<div class="stats"><div><b>3 / 3</b><span>指标服务副本</span></div><div><b>3 / 3</b><span>编译服务副本</span></div><div><b>0 / 8</b><span>正在计算 / 上限</span></div><div><b>${S.effective}</b><span>生效版本</span></div></div>
      <h2>数据源</h2><table><tr><th>数据源</th><th>引擎</th><th>状态</th><th>最近一次失败</th></tr>${Object.values(SOURCES).map((s) => `<tr><td class="mono">${s.name}</td><td>${s.engine}</td><td>${tag(s.state, 'green')}</td><td class="muted">无</td></tr>`).join('')}</table>
      <p class="hint">指标服务和编译服务是两个进程。只有指标服务持有引擎连接。</p>`;
  }
  page('ops/' + tab, `${head({ title })}${body}`, title);
};

// ---------------------------------------------------------------- actions

Object.assign(A, {
  answer(id, i) { const el = document.getElementById('q' + i); if (!el.value.trim()) return; Object.assign(cuOf(id).questions[i], { answer: el.value.trim(), by: me().name }); route(); },
  validate(id) { const cu = cuOf(id); if (blockers(cu).length) return toast('还有没解决的问题'); cu.state = 'validated'; delete cu.fresh; toast('第 1、2 层校验通过'); route(); },
  move(id, state, verb) { const cu = cuOf(id); cu.state = state; if (state === 'approved') cu.approvedBy = me().name; cu.talk.push({ by: me().name, text: verb + '。' }); toast(verb); route(); },
  say(id) { const el = document.getElementById('say'); if (el.value.trim()) { cuOf(id).talk.push({ by: me().name, text: el.value.trim() }); route(); } },
  runChecks(id) { toast('正在引擎上运行数据检查'); setTimeout(() => { cuOf(id).checks = { at: today(), passed: 19, failed: 0, notRun: 0 }; toast('19 项通过，0 项失败，0 项未运行'); route(); }, 700); },
  release() {
    const ready = S.changes.filter((c) => c.state === 'approved');
    const [year, month] = S.versions[S.versions.length - 1].v.split('-').map(Number);
    const v = month === 12 ? `${year + 1}-01` : `${year}-${String(month + 1).padStart(2, '0')}`;
    ready.forEach((c) => {
      c.state = 'released';
      c.assets.forEach((a) => {
        const key = a.kind + '/' + a.id; const d = S.drafts[key]; const store = KINDS[a.kind].all();
        if (d) { store[d.data.id] = Object.assign(d.data, { since: store[a.id] && store[a.id].since ? store[a.id].since : v, version: (store[a.id] ? store[a.id].version || 1 : 0) + (a.op === 'edit' ? 1 : store[a.id] ? 0 : 1) }); delete S.drafts[key]; }
        if (a.kind === 'tech') { const t = store[a.id]; const f = techFacts(t); t.kind = f.type === 'ratio' ? 'ratio' : t.kind || 'sum'; t.tolerance = Number(t.tolerance) || undefined; t.dims = f.dims; t.definition = f.definition; }
      });
    });
    S.versions.push({ v, at: '今天', by: me().name, note: ready.map((c) => c.title).join('；'), checks: ready.some((c) => c.checks) ? '19 项通过' : '不涉及数据', cu: ready.map((c) => c.id).join(' '), approved: ready.map((c) => `${c.id}：${c.approvedBy}`).join('；') });
    log(`发布版本 ${v}`, ready.map((c) => c.id).join('、'));
    toast(`已发布版本 ${v}。它还没有生效。`); route();
  },
  effect(v) { const back = v < S.effective; S.effective = v; S.ex = null; log(`${back ? '回滚：' : ''}使版本 ${v} 生效`, back ? '回滚' : '发布'); toast(`版本 ${v} 现在生效`); route(); },
  /** A change unit as the asset files it would write: what a command line, a script or an agent can take away and bring back. */
  exportChange(id) {
    const cu = cuOf(id);
    const files = cu.assets.map((a) => { const d = S.drafts[a.kind + '/' + a.id]; return [`assets/${KINDS[a.kind].dir}/${a.id}.yaml`, TEXT[a.kind](d ? d.data : KINDS[a.kind].all()[a.id])]; });
    document.getElementById('drawer').innerHTML = `<div class="veil" onclick="A.closeDrawer()"></div><div class="drawer" id="export"><div class="drawer-h"><b>导出 ${cu.id}</b>${tag(files.length + ' 个文件')}<button class="x" onclick="A.closeDrawer()">${icon('x')}</button></div><div class="drawer-b">
      <p class="hint">变更单元保存在数据库里；导出的是它的资产文件，可以用命令行校验，也可以改完再导入。谁写的、问题和讨论留在变更单元里。</p>
      ${files.map(([name, lines]) => `<h3 class="mono">${name}</h3>${code(lines)}`).join('')}</div></div>`;
  },
  /** A grant: who, which metrics, which rows, until when, and why. */
  grantDialog(metric) {
    const groups = [...new Set(Object.values(PEOPLE).filter((p) => !p.agent).map((p) => p.group))];
    document.getElementById('drawer').innerHTML = `<div class="veil" onclick="A.closeDrawer()"></div><div class="drawer"><div class="drawer-h"><b>授予</b><button class="x" onclick="A.closeDrawer()">${icon('x')}</button></div><div class="drawer-b">
      <div class="field"><label>对象（组来自身份提供方）</label><select id="g-to">${groups.map((g) => `<option>${g}</option>`).join('')}</select></div>
      <div class="field"><label>指标</label><div class="checks col">${Object.values(METRICS).map((m) => `<label><input type="checkbox" class="g-metric" value="${m.id}" ${m.id === metric ? 'checked' : ''}>${m.name}</label>`).join('')}</div></div>
      ${['region', 'loss_line'].map((d) => `<div class="field"><label>行范围：${DIMS[d].name}（不选即不限）</label><div class="checks">${Object.entries(DIMS[d].values).map(([v, n]) => `<label><input type="checkbox" class="g-scope" data-dim="${d}" value="${v}">${n}</label>`).join('')}</div></div>`).join('')}
      <div class="field"><label>有效至</label><input type="text" id="g-until" value="2027-12-31"></div>
      <div class="field"><label>理由（记入审计）</label><input type="text" id="g-why"></div>
      <p class="hint">授予之前可以先“以他人身份查看”，确认对方会看到什么。给自己所在的组（${me().group}）授权，要第二位域负责人批准后才生效。</p>
      <button class="btn" onclick="A.grant()">授予</button></div></div>`;
  },
  grant() {
    const metrics = [...document.querySelectorAll('.g-metric:checked')].map((el) => el.value);
    const why = document.getElementById('g-why').value.trim();
    if (!metrics.length || !why) return toast('至少选一个指标，并写明理由');
    const scope = {};
    document.querySelectorAll('.g-scope:checked').forEach((el) => { (scope[el.dataset.dim] = scope[el.dataset.dim] || []).push(el.value); });
    const to = document.getElementById('g-to').value;
    // Granting to one's own group needs a second domain owner; until then the grant is not in effect.
    const pending = to === me().group;
    S.grants.push({ id: 'G-' + (S.grants.length + 5), to, metrics, scope, until: document.getElementById('g-until').value || '2027-12-31', by: me().name, why, pending });
    log(`${pending ? '提出' : '授予'}「${to}」${metrics.map((m) => METRICS[m].name).join('、')}，范围：${Object.keys(scope).length ? scopeWords(scope) : '全部行'}`, why);
    toast(pending ? '已提出。给自己所在的组授权，要第二位域负责人批准后才生效' : '已授予，已记入审计'); route();
  },
  grantApprove(id) { const g = S.grants.find((x) => x.id === id); g.pending = false; g.second = me().name; log(`批准 ${g.by} 对「${g.to}」的授权 ${id}`, '第二位域负责人'); toast('已批准，授权生效'); route(); },
  revoke(id) { const g = S.grants.find((x) => x.id === id); S.grants = S.grants.filter((x) => x.id !== id); log(`撤销对「${g.to}」的授权 ${id}`, '撤销立即生效'); toast('已撤销'); route(); },
  decide(id, yes) {
    const r = S.requests.find((x) => x.id === id); const person = PEOPLE[r.who];
    r.state = yes ? 'granted' : 'declined';
    if (yes) {
      const like = S.grants.find((g) => g.to === person.group);
      S.grants.push({ id: 'G-' + (S.grants.length + 5), to: person.group, metrics: [r.metric], scope: like ? clone(like.scope) : {}, until: '2027-12-31', by: me().name, why: r.why });
      log(`批准 ${person.name} 的申请：授予「${person.group}」${METRICS[r.metric].name}，范围：${like && Object.keys(like.scope).length ? scopeWords(like.scope) : '全部行'}`, r.why);
    } else log(`未通过 ${person.name} 对「${METRICS[r.metric].name}」的申请`, '');
    toast(yes ? '已授予' : '已处理'); route();
  },
  /** From a finding of operation: the assistant proposes the change, in the editor, as a hunk to accept. */
  findingFix() {
    const text = METRICS.paid_year_to_date.definition + '询问时需要给出时期。';
    location.hash = '#/edit/metric/paid_year_to_date'; S.asst.open = true;
    S.asst.thread.push({ who: 'me', text: '「年累计已付赔款」常因没给时期被拒绝，起草一处修改' }, { who: 'bot', text: '在定义里写明它需要时期，读的人在指标页就能看到：', hunks: [{ key: 'metric/paid_year_to_date', fix: { field: '定义', value: text, why: '过去 7 天有 14 次查询因为没给时期被拒绝。', apply: (x) => { x.definition = text; } } }] });
    route();
  },
});

window.addEventListener('hashchange', route);
if (!PEOPLE[S.user]) S.user = 'lin';
route();
