'use strict';
// The assistant: a panel docked beside any authoring page. It knows the object
// on the page, calls tools, and proposes changes as hunks a person accepts or
// rejects. It asks no numbers: asking metrics stays a structured query.
// No model is behind the prototype; what it says is put together from the
// assets and from the scripts in data.js.

/** The object the page is about, which the assistant works on. */
function asstContext() {
  const p = (location.hash || '').replace(/^#\//, '').split('/');
  if ((p[0] === 'edit' || p[0] === 'catalog') && KINDS[p[1]] && p[2] && assetNow(p[1], p[2])) return { kind: p[1], id: p[2], editing: p[0] === 'edit', name: `${KINDS[p[1]].name} ${p[2]}` };
  if (p[0] === 'catalog' && p[1] === 'table' && TABLES[decodeURIComponent(p[2] || '')]) return { table: decodeURIComponent(p[2]), name: '表 ' + decodeURIComponent(p[2]) };
  if (p[0] === 'change' && cuOf(p[1])) return { change: p[1], name: '变更 ' + p[1] };
  return null;
}
/** Whether the scripted draft of a kind is about this asset. */
const SCRIPTED = {
  dataset: (d) => d.table === 'stream.payment_events',
  view: (d) => d.root === 'payment_stream' || !d.paths.length,
  tech: (d) => d.view === 'paid_stream',
  metric: (d, draft) => draft.isNew,
  dimension: (d) => d.id === 'loss_cause',
  baseline: (d) => d.metric === 'indemnity_severity',
};
const hunkOf = (h) => (h.fix ? h.fix : AGENT[h.key.split('/')[0]].suggestions.find((s) => s.id === h.sid));

function drawAsst() {
  const el = document.getElementById('asst');
  if (!S.asst.open || !canAssist()) { el.innerHTML = ''; return; }
  const ctx = asstContext();
  const cmds = ['/解释', ...(ctx && ctx.kind ? ['/起草', '/修复'] : []), ...(ctx && ctx.kind === 'tech' ? ['/对账'] : []), ...(ctx && (ctx.change || ctx.table) ? ['/起草'] : [])];
  const msgs = S.asst.thread.map((m, mi) => {
    if (m.who === 'me') return `<div class="msg me">${esc(m.text)}</div>`;
    const steps = m.steps ? (m.done
      ? `<details class="steps"><summary>调用了 ${m.steps.length} 个工具</summary><ol>${m.steps.map((s) => `<li>${esc(s.tool)}${s.result ? `<span>${esc(s.result)}</span>` : ''}</li>`).join('')}</ol></details>`
      : `<ol class="steps live">${m.steps.slice(0, m.at + 1).map((s, i) => `<li class="${i === m.at ? 'now' : ''}">${esc(s.tool)}</li>`).join('')}</ol>`) : '';
    const hunks = (m.hunks || []).map((h, hi) => {
      const s = hunkOf(h); const draft = S.drafts[h.key]; const decided = h.fix ? h.decided : draft && draft.agent.decided[h.sid];
      return `<div class="hunk ${decided || ''}"><div class="hunk-h"><span class="mono">${h.key.split('/')[1]}</span><b>${esc(s.field)}</b>${s.conf ? `<i>把握${s.conf}</i>` : ''}</div>
        <div class="diff"><div class="add">+ ${esc(s.value)}</div></div><p>${esc(s.why)}</p>
        ${decided ? `<span class="muted">${decided === 'yes' ? '已采纳' : '已拒绝'}</span>` : `<button class="btn small" onclick="A.asstTake(${mi},${hi},true)">采纳</button> <button class="btn ghost small" onclick="A.asstTake(${mi},${hi},false)">拒绝</button>`}</div>`;
    }).join('');
    const open = (m.hunks || []).filter((h) => !(h.fix ? h.decided : S.drafts[h.key] && S.drafts[h.key].agent.decided[h.sid])).length;
    return `<div class="msg bot">${steps}${m.text ? `<p>${m.text}</p>` : ''}${m.html || ''}${hunks}
      ${open > 1 ? `<button class="btn ghost small" onclick="A.asstTakeAll(${mi})">全部采纳（${open}）</button>` : ''}
      ${m.questions && m.questions.length ? `<div class="ask"><b>需要你决定</b>${m.questions.map((q) => `<div>${esc(q)}</div>`).join('')}</div>` : ''}
      ${m.link ? `<a class="btn ghost small" href="${m.link[1]}">${m.link[0]}</a>` : ''}</div>`;
  }).join('');
  el.innerHTML = `<div class="asst-h"><b>助手</b>
      <div class="seg"><button class="${S.asst.mode === 'agent' ? 'on' : ''}" onclick="A.asstMode('agent')" title="可以调用工具并提出修改">智能体</button><button class="${S.asst.mode === 'chat' ? 'on' : ''}" onclick="A.asstMode('chat')" title="只回答，不改任何东西">对话</button></div>
      <a class="btn ghost small" href="#/settings" title="自定义说明">说明</a><button class="x" onclick="A.asstToggle()" title="关闭">${icon('x')}</button></div>
    <div class="asst-b" id="asst-b">${msgs || `<div class="asst-0"><p>在这里起草、解释和修复资产。修改以差异提出，由你逐项采纳；提交、批准和发布仍然是人的事。</p><p>它不回答指标的数字。</p></div>`}</div>
    <div class="asst-f">${ctx ? `<div class="ctx">${icon(ctx.kind ? KIND_ICON[ctx.kind] : ctx.table ? 'table' : 'branch')}${esc(ctx.name)}</div>` : '<div class="ctx none">没有选中的对象</div>'}
      <textarea id="asst-in" rows="2" placeholder="${S.asst.mode === 'agent' ? '说明要做什么，或输入 / 命令' : '问一个关于当前对象的问题'}" onkeydown="if(event.key==='Enter'&&!event.shiftKey){event.preventDefault();A.asstSend()}"></textarea>
      <div class="asst-a"><div>${cmds.map((c) => `<button class="chip" onclick="A.asstSend('${c}')">${c}</button>`).join('')}</div><button class="btn small" onclick="A.asstSend()">发送</button></div>
      <small>原型没有接入模型，助手的内容是预先写好的。</small></div>`;
  const body = document.getElementById('asst-b'); body.scrollTop = body.scrollHeight;
}

/** Shows the tools being called one by one, then what came of them. */
function runSteps(msg, steps, done) {
  Object.assign(msg, { steps, at: 0, done: false });
  drawAsst();
  const tick = () => {
    msg.at += 1;
    if (msg.at >= steps.length) { msg.done = true; done(); route(); return; }
    drawAsst(); setTimeout(tick, 380);
  };
  setTimeout(tick, 380);
}
const record = (brief, tools, cu) => S.runs.push({ id: 'RUN-' + (S.runs.length + 1), brief, who: me().name, tools, cu: cu || '', at: now() });

function asstDraft(ctx, msg, brief) {
  const key = ctx.kind + '/' + ctx.id; const data = assetNow(ctx.kind, ctx.id);
  if (!SCRIPTED[ctx.kind](data, S.drafts[key] || { isNew: false })) {
    // Nothing is drafted for this asset: a draft is made only when a person accepts something.
    const bad = blocking(ctx.kind, data);
    if (bad.length) msg.text = `${ctx.id} 有 ${bad.length} 处没通过校验。用 /修复 让我逐项处理。`;
    else if (!data.desc && describe(ctx.kind, data)) {
      const text = describe(ctx.kind, data);
      msg.text = `${ctx.id} 通过了校验，结构上我没有要改的。它还没有描述：`;
      msg.hunks = [{ key, fix: { field: '描述', value: text, why: '根据它的来源、粒度、度量和关联写成。', apply: (x) => { x.desc = text; } } }];
    } else msg.text = `${ctx.id} 通过了校验，我没有要改的。告诉我想改什么，或用 /解释。`;
    return route();
  }
  const draft = draftOf(ctx.kind, ctx.id); const script = AGENT[ctx.kind];
  runSteps(msg, script.tools.map((tool) => ({ tool })), () => {
    draft.agent.asked = true;
    msg.text = `对 <span class="mono">${ctx.id}</span> 提出 ${script.suggestions.length} 处修改。`;
    msg.hunks = script.suggestions.map((s) => ({ key, sid: s.id }));
    msg.questions = script.questions;
    record(brief, script.tools.length);
    if (!ctx.editing) location.hash = `#/edit/${ctx.kind}/${ctx.id}`;
  });
}
/** The assistant drafts a whole change from a task in words: here, a business metric from a document. */
function asstChange(msg, brief) {
  const steps = [
    { tool: '搜索已发布资产', result: '没有名称或同义词相近的业务指标。' },
    { tool: '读取业务指标的契约', result: '必填：名称、定义、文字公式、单位、负责人。' },
    { tool: '读取附上的文档', result: '《理赔经营分析口径手册》3.2 结案周期。' },
    { tool: '起草业务指标 claim_cycle_days', result: '定义、文字公式取自手册 3.2。' },
    { tool: '校验：第 1、2 层', result: '1 处未通过：缺少单位。' },
    { tool: '修复（第 1 轮，最多 3 轮）', result: '手册的示例报表以“天”为单位。' },
    { tool: '校验：第 1、2 层', result: '通过。' },
    { tool: '向评审人提问', result: '手册没有说重开的赔案怎么算。' },
    { tool: '提出变更', result: '放入草稿。' }];
  runSteps(msg, steps, () => {
    const d = draftOf('metric', 'claim_cycle_days', { id: 'claim_cycle_days', version: 1, name: '结案周期', definition: '', formula: '', unit: '', precision: 0, owner: me().name, synonyms: [] });
    AGENT.metric.suggestions.forEach((s) => { s.apply(d.data); d.prov[s.field] = byAssistant({ conf: s.conf }); });
    d.prov.名称 = byAssistant({ conf: '高' }); d.agent.asked = true; AGENT.metric.suggestions.forEach((s) => { d.agent.decided[s.id] = 'yes'; });
    const cu = { id: 'CU-' + S.nextCu++, title: '新增业务指标「结案周期」', by: S.user, state: 'draft', origin: 'agent', why: brief, assets: [{ kind: 'metric', id: 'claim_cycle_days', op: 'new' }], checks: null, questions: [{ text: AGENT.metric.questions[0], answer: '', by: '' }], talk: [{ by: '助手', text: '依据见“谁写的”页签。单位是从示例报表推断的，把握不高。' }] };
    S.changes.push(cu); record(brief, steps.length, cu.id);
    msg.text = `起草了业务指标 <span class="mono">claim_cycle_days</span>，放进 ${cu.id} 的草稿。4 项内容待你确认，1 个问题待你回答；之后才能提交评审。`;
    msg.link = ['打开 ' + cu.id, `#/change/${cu.id}/overview`];
  });
}
function asstFix(ctx, msg) {
  const items = ctx.change ? draftsOf(cuOf(ctx.change)).map((d) => ({ kind: d.kind, id: d.id, data: d.data })) : [{ kind: ctx.kind, id: ctx.id, data: assetNow(ctx.kind, ctx.id) }];
  const found = items.map((d) => [d, blocking(d.kind, d.data)[0]]).find(([, issue]) => issue);
  if (!found) { msg.text = '第 1、2 层校验都通过了，没有要修的。'; return; }
  const [draft, issue] = found; const fix = fixFor(draft.kind, draft.data, issue);
  if (!fix) { msg.text = `「${esc(issue.field)}：${esc(issue.text)}」需要你来决定，我没有足够的依据替你填。`; return; }
  msg.text = `第 ${issue.tier} 层 · ${esc(issue.field)}：${esc(issue.text)}`;
  msg.hunks = [{ key: draft.kind + '/' + draft.id, fix }];
}
function asstReconcile(ctx, msg) {
  const t = assetNow('tech', ctx.id); const primary = techFacts(t).primary;
  if (!primary) { msg.text = `${ctx.id} 是主实现，没有可以对账的对象；它与对账基准的比较在数据检查里。`; return; }
  const q = { dims: [], from: t.from || '2026-01', to: MONTHS[MONTHS.length - 1], gran: 'month', filters: clone(t.scope || {}) };
  const rows = compute(primary, q, null); const k = t.exactness === 'approximate' ? 1.012 : 1;
  msg.text = `与主实现 <span class="mono">${primary.id}</span> 在重叠的时期和范围内逐月比较，${rows.length} 个月，最大偏差 ${((k - 1) * 100).toFixed(1)}%${t.tolerance ? `，在容差 ${Number(t.tolerance) * 100}% 之内` : ''}。`;
  msg.html = `<table><tr><th>月</th><th class="num">${primary.id}</th><th class="num">${ctx.id}</th></tr>${rows.map((r) => `<tr><td class="mono">${r.time}</td><td class="num">${fmt(r.value)}</td><td class="num">${fmt(Math.round(r.value * k))}</td></tr>`).join('')}</table>`;
}
function asstExplain(ctx, msg) {
  if (!ctx) { msg.text = '打开一个资产、一张表或一个变更，我可以解释它、起草修改或修复校验问题。'; return; }
  if (ctx.kind) { msg.text = esc(explain(ctx.kind, assetNow(ctx.kind, ctx.id))); return; }
  if (ctx.table) { const t = TABLES[ctx.table]; const key = t.cols.find((c) => c.key); const s = t.cols.filter((c) => c.sensitive).map((c) => c.n); msg.text = `${ctx.table}：${t.note}，${t.rows.toLocaleString()} 行。${key ? `画像里 ${key.n} 看起来是唯一键。` : ''}${s.length ? `${s.join('、')} 被归为敏感，不能成为字段。` : ''}这些是从画像得出的提示，数据集声明的粒度和关联由数据检查证明。`; return; }
  const cu = cuOf(ctx.change); const b = blockers(cu);
  msg.text = `${cu.id}「${esc(cu.title)}」涉及 ${cu.assets.map((a) => KINDS[a.kind].name + ' ' + a.id).join('、')}，它们一起生效。${b.length ? '还不能提交：' + b.map(esc).join('；') + '。' : '没有挡着提交的问题。'}`;
}

Object.assign(A, {
  asstToggle() { S.asst.open = !S.asst.open; route(); },
  asstMode(mode) { S.asst.mode = mode; drawAsst(); },
  /** Opens the panel and sends a message, for the buttons on pages that hand the assistant a task. */
  asstAsk(text) { S.asst.open = true; route(); A.asstSend(text); },
  asstSend(given) {
    const el = document.getElementById('asst-in');
    const text = (given || (el ? el.value : '')).trim();
    if (!text) return;
    const ctx = asstContext(); const msg = { who: 'bot' };
    S.asst.thread.push({ who: 'me', text }, msg);
    if (text.startsWith('/解释') || (S.asst.mode === 'chat' && !text.startsWith('/'))) asstExplain(ctx, msg);
    else if (S.asst.mode === 'chat') msg.text = '对话方式下我只回答，不改任何东西。切换到“智能体”再用这个命令。';
    else if (text.startsWith('/修复')) { if (ctx && (ctx.kind || ctx.change)) asstFix(ctx, msg); else msg.text = '先打开要修复的资产或变更。'; }
    else if (text.startsWith('/对账')) { if (ctx && ctx.kind === 'tech') asstReconcile(ctx, msg); else msg.text = '对账是技术指标的事：先打开一个技术指标。'; }
    else if (ctx && ctx.kind) return asstDraft(ctx, msg, text);
    else if (ctx && ctx.table) return asstDraft(asstContextOf('dataset', A.newDataset(ctx.table, true, false)), msg, text);
    else if (/表|数据集|stream/.test(text) && has('engineer')) return asstDraft(asstContextOf('dataset', A.newDataset('stream.payment_events', true, false)), msg, text);
    else if (ctx && ctx.change) asstExplain(ctx, msg);
    else return asstChange(msg, text);
    route();
  },
  asstTake(mi, hi, yes) {
    const h = S.asst.thread[mi].hunks[hi]; const draft = draftOf(...h.key.split('/')); const s = hunkOf(h);
    if (h.fix) h.decided = yes ? 'yes' : 'no'; else draft.agent.decided[h.sid] = yes ? 'yes' : 'no';
    // What a person accepts here they have read: it is the assistant's, confirmed by them.
    if (yes) { s.apply(draft.data); draft.prov[s.field] = byAssistant({ conf: s.conf, confirmed: me().name }); }
    route();
  },
  asstTakeAll(mi) { S.asst.thread[mi].hunks.forEach((h, hi) => { if (!(h.fix ? h.decided : (S.drafts[h.key] || { agent: { decided: {} } }).agent.decided[h.sid])) A.asstTake(mi, hi, true); }); },
  /** In place: a description the assistant suggests for an asset, to accept, edit or dismiss. */
  gen(key) { const [kind, id] = key.split('/'); S.gen[key] = describe(kind, assetNow(kind, id)); route(); },
  genDrop(key) { delete S.gen[key]; route(); },
  genTake(key) {
    const [kind, id] = key.split('/'); const el = document.getElementById('gen-text'); const draft = draftOf(kind, id);
    draft.data.desc = (el ? el.value : S.gen[key]).trim(); draft.prov.描述 = byAssistant({ confirmed: me().name });
    delete S.gen[key]; toast('已写入草稿'); route();
  },
});
const asstContextOf = (kind, id) => ({ kind, id, editing: true, name: `${KINDS[kind].name} ${id}` });

/** The description of an asset, with the assistant's suggestion in place when there is none. */
function descBlock(kind, id) {
  const key = kind + '/' + id; const d = assetNow(kind, id);
  if (S.gen[key]) return `<div class="gen"><div class="gen-h">建议的描述</div><textarea id="gen-text" rows="3">${esc(S.gen[key])}</textarea>
    <div><button class="btn small" onclick="A.genTake('${key}')">采纳</button> <button class="btn ghost small" onclick="A.genDrop('${key}')">关闭</button></div></div>`;
  if (d.desc) return `<p class="desc">${esc(d.desc)}${S.drafts[key] && S.drafts[key].prov.描述 ? ' ' + tag('草稿', 'amber') : ''}</p>`;
  return `<p class="desc none">没有描述。${canAssist() && has('owner', 'engineer') ? ` <button class="btn link" onclick="A.gen('${key}')">生成</button>` : ''}</p>`;
}
