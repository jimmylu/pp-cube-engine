'use strict';
// Access: who may ask which metrics and see which rows. And operations: how the services fare.

ROUTES.access = function pageAccess(tab = 'grants') {
  const groups = [...new Set(Object.values(PEOPLE).filter((p) => !p.agent).map((p) => p.group))];
  let body = '';
  if (tab === 'grants') {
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
  } else if (tab === 'requests') {
    body = `<p class="lede">没有被授予的指标，人们在目录里看得到名称和定义，可以申请。批准一份申请就是给出一项授权，你来决定范围。</p>
      <table><tr><th>谁</th><th>要什么</th><th>为什么</th><th></th></tr>${S.requests.map((r) => `<tr><td><b>${PEOPLE[r.who].name}</b><br><span class="muted">${PEOPLE[r.who].group}</span></td><td>${METRICS[r.metric].name}</td><td>${esc(r.why)}</td>
        <td>${r.state === 'open' ? `<button class="btn" onclick="A.decide('${r.id}',true)">按该组现有范围授予</button> <button class="btn ghost" onclick="A.decide('${r.id}',false)">不通过</button>` : r.state === 'granted' ? '<span class="tag green">已授予</span>' : '<span class="tag">未通过</span>'}</td></tr>`).join('')}</table>`;
  } else if (tab === 'roles') {
    const roles = [['analyst', '分析师', '阅读并询问被授予的指标'], ['owner', '业务负责人', '起草和校验；批准自己域的定义'], ['engineer', '数据工程师', '起草和校验；运行数据检查'], ['approver', '发布审批人', '批准变更；发布、使生效、回滚'], ['domain', '域负责人', '授权和撤销；以他人身份查看'], ['operator', '运维人员', '查看服务、执行和失败'], ['agent', '编写智能体', '读、起草、校验、提出变更；不能批准、发布、授权']];
    body = `<p class="lede">角色决定一个人能做什么动作，按业务线持有；授权决定他能看到什么数据。两者是分开的：能定义指标，不等于能看它的数。</p>
      <table><tr><th>角色</th><th>可以</th><th>谁</th></tr>${roles.map(([id, name, can]) => `<tr><td><b>${name}</b></td><td>${can}</td><td>${Object.values(PEOPLE).filter((p) => p.roles.includes(id)).map((p) => `<span class="tag">${p.name}</span>`).join('') || '—'}</td></tr>`).join('')}</table>
      <p class="muted">人和组来自身份提供方；角色在这里指派。<span class="proto">原型里不能改</span></p>`;
  } else if (tab === 'accounts') {
    body = `<p class="lede">BI 工具或后端用它自己的凭据调用指标服务，并指明它在替谁问。数字按那个人的范围限定，依据里同时写着两者。服务账号本身看不到任何数据。</p>
      <table><tr><th>账号</th><th>是什么</th><th>可以代表哪些组的人</th><th>授予人</th><th>最近使用</th></tr>${S.accounts.map((a) => `<tr><td class="mono"><b>${a.id}</b></td><td>${a.name}</td><td>${a.actsFor.map((g) => `<span class="tag">${g}</span>`).join('')}</td><td>${a.by}</td><td>${a.last}</td></tr>`).join('')}</table>`;
  } else if (tab === 'viewas') {
    body = `<p class="lede">以某个人的身份打开“指标”。一切按他的授权计算；每个页面都有横幅说明，每次查看都记入审计。</p>
      <table><tr><th>人</th><th>组</th><th>可见指标与范围</th><th></th></tr>${Object.entries(PEOPLE).filter(([id, p]) => id !== S.user && !p.agent).map(([id, p]) => {
        const lines = metricsIn().map((m) => [m, scopesOf(p, m.id)]).filter(([, s]) => s !== undefined).map(([m, s]) => `${m.name}：${esc(scopeText(s))}`);
        return `<tr><td><b>${p.name}</b><br><span class="muted">${p.title}</span></td><td>${p.group}</td><td>${lines.join('<br>') || '<span class="muted">无</span>'}</td><td><button class="btn ghost" onclick="A.viewAs('${id}')">以此身份查看</button></td></tr>`;
      }).join('')}</table>`;
  } else {
    body = `<table><tr><th>时间</th><th>谁</th><th>做了什么</th><th>理由</th></tr>${S.audit.slice().reverse().map((a) => `<tr><td class="mono">${a.at}</td><td>${a.who}</td><td>${esc(a.what)}</td><td>${esc(a.why || '')}</td></tr>`).join('')}</table>`;
  }
  const open = S.requests.filter((r) => r.state === 'open').length;
  page('access', `<h1>访问</h1><p class="lede">人从组织的身份提供方登录；在这里决定的是：谁可以询问哪些指标、看到哪些行。</p>
    ${tabs('#/access', tab, [['grants', '授权'], ['requests', `申请${open ? `（${open}）` : ''}`], ['roles', '角色'], ['accounts', '服务账号'], ['viewas', '以他人身份查看'], ['audit', '审计']])}${body}`);
};

ROUTES.ops = function pageOps(tab = 'services') {
  let body = '';
  if (tab === 'services') {
    body = `<div class="kpi"><div><b>3 / 3</b><span>指标服务副本</span></div><div><b>3 / 3</b><span>编译服务副本</span></div><div><b>0 / 8</b><span>正在计算 / 上限</span></div><div><b>${S.effective}</b><span>生效版本</span></div></div>
      <h2>数据源</h2><table><tr><th>数据源</th><th>引擎</th><th>状态</th><th>最近一次失败</th></tr>${Object.values(SOURCES).map((s) => `<tr><td class="mono"><b>${s.name}</b></td><td>${s.engine}</td><td><span class="tag green">${s.state}</span></td><td class="muted">无</td></tr>`).join('')}</table>
      <p class="muted">指标服务和编译服务是两个进程。只有指标服务持有引擎连接。</p>`;
  } else if (tab === 'executions') {
    const counts = {};
    S.execs.filter((e) => e.outcome !== 'ok').forEach((e) => { counts[e.outcome] = (counts[e.outcome] || 0) + 1; });
    body = `<table><tr><th>编号</th><th>时间</th><th>谁</th><th>指标</th><th>实现</th><th>结果</th></tr>
      ${S.execs.slice().reverse().map((e) => `<tr><td class="mono">${e.no}</td><td class="mono">${e.at}</td><td>${e.who}</td><td>${METRICS[e.metric].name}</td><td class="mono">${e.impl}</td><td>${e.outcome === 'ok' ? '<span class="tag green">ok</span>' : `<span class="tag red">${esc(e.outcome)}</span>`}</td></tr>`).join('')}</table>
      <h2>拒绝，按原因</h2>${Object.keys(counts).length ? `<table>${Object.entries(counts).map(([k, n]) => `<tr><td>${esc(k)}</td><td class="num">${n}</td></tr>`).join('')}</table>` : '<p class="muted">没有。</p>'}
      <p class="muted">运维人员看得到调用如何结束，看不到任何指标的数字。最常见的拒绝，就是产品该改进的地方。</p>`;
  } else if (tab === 'checks') {
    body = `<table><tr><th>业务线</th><th>报告</th><th>结果</th><th>针对的资产</th></tr>
      <tr><td>property / claims</td><td class="mono">2026-12-05 16:20</td><td><span class="tag green">19 通过</span> 0 失败 0 未运行</td><td>CU-12 的草稿</td></tr>
      <tr><td>property / claims</td><td class="mono">2026-12-01 08:30</td><td><span class="tag green">17 通过</span> 0 失败 0 未运行</td><td>版本 2026-12</td></tr></table>
      <p class="muted">“未运行”从不算作通过：没有连接、引擎还不能执行（Doris）、或者与主实现没有重叠的时期，都记为未运行并写明原因。</p>`;
  } else {
    body = `<table><tr><th>运行</th><th>任务</th><th>结果</th></tr>${S.runs.map((r) => `<tr><td class="mono">${r.id}</td><td>${esc(r.brief)}</td><td>${r.done ? `完成，放入 ${r.cu}` : '进行中'}</td></tr>`).join('') || '<tr><td colspan="3" class="muted">这次会话里智能体还没有运行过。</td></tr>'}</table>
      <p class="muted">智能体的每次运行都留下记录：调用了哪些工具、修了几轮、留下什么问题。指标服务的链路里没有生成式模型；智能体只出现在编写这一侧。</p>`;
  }
  page('ops', `<h1>运维</h1><p class="lede">服务是否健康，调用怎么结束的，数据检查和智能体做了什么。</p>
    ${tabs('#/ops', tab, [['services', '服务'], ['executions', '执行'], ['checks', '数据检查'], ['agents', '智能体运行']])}${body}`);
};

Object.assign(A, {
  grant() {
    const metrics = [...document.querySelectorAll('.g-metric:checked')].map((el) => el.value);
    const why = document.getElementById('g-why').value.trim();
    if (!metrics.length || !why) return toast('至少选一个指标，并写明理由');
    const scope = {};
    document.querySelectorAll('.g-scope:checked').forEach((el) => { (scope[el.dataset.dim] = scope[el.dataset.dim] || []).push(el.value); });
    const to = document.getElementById('g-to').value;
    S.grants.push({ id: 'G-' + (S.grants.length + 5), to, metrics, scope, until: '2027-12-31', by: me().name, why });
    log(`授予「${to}」${metrics.map((m) => METRICS[m].name).join('、')}，范围：${Object.keys(scope).length ? scopeWords(scope) : '全部行'}`, why);
    toast('已授予，已记入审计'); route();
  },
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
});

window.addEventListener('hashchange', route);
if (!PEOPLE[S.user]) S.user = 'lin';
route();
