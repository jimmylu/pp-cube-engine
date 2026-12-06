'use strict';
// Made-up data of the prototype: an insurer's claims line. Nothing here is real,
// nothing is sent anywhere, and nothing is kept between reloads.

// ---------------------------------------------------------------- the engines and their tables

const SOURCES = {
  warehouse: { name: 'warehouse', engine: 'Presto 0.296', kind: '每日批量数仓', account: 'semantic-reader（只读）', state: '可达' },
  stream: { name: 'stream', engine: 'Druid 26.0', kind: '实时流', account: 'semantic-reader（只读）', state: '可达' },
};
// A column: name, type, distinct values and share of nulls as profiled, and what it looks like.
const TABLES = {
  'dw.ins_claim_payment': { source: 'warehouse', rows: 12480, note: '每笔赔付一行', cols: [
    { n: 'payment_id', t: 'varchar', distinct: 12480, nulls: 0, key: true },
    { n: 'claim_id', t: 'varchar', distinct: 7310, nulls: 0, ref: 'dw.ins_claim' },
    { n: 'paid_at', t: 'timestamp', distinct: 9120, nulls: 0 },
    { n: 'payment_type', t: 'varchar', distinct: 2, nulls: 0, sample: 'INDEMNITY, EXPENSE' },
    { n: 'paid_amount', t: 'decimal(18,2)', distinct: 8804, nulls: 0 },
    { n: 'payment_status', t: 'varchar', distinct: 3, nulls: 0, sample: 'CLEARED, PENDING, VOID' },
    { n: 'payee_account', t: 'varchar', distinct: 6900, nulls: 0.02, sensitive: true },
  ] },
  'dw.ins_claim': { source: 'warehouse', rows: 7310, note: '每件赔案一行', cols: [
    { n: 'claim_id', t: 'varchar', distinct: 7310, nulls: 0, key: true },
    { n: 'policy_id', t: 'varchar', distinct: 5120, nulls: 0, ref: 'dw.ins_policy' },
    { n: 'cause_cd', t: 'varchar', distinct: 6, nulls: 0.01, sample: 'COLLISION, FIRE, THEFT …' },
    { n: 'reported_at', t: 'timestamp', distinct: 7001, nulls: 0 },
  ] },
  'dw.ins_policy': { source: 'warehouse', rows: 5120, note: '每张保单一行', cols: [
    { n: 'policy_id', t: 'varchar', distinct: 5120, nulls: 0, key: true },
    { n: 'product_id', t: 'varchar', distinct: 14, nulls: 0, ref: 'dw.ins_product' },
    { n: 'region_cd', t: 'varchar', distinct: 2, nulls: 0, sample: 'East, North' },
    { n: 'holder_id', t: 'varchar', distinct: 4800, nulls: 0, sensitive: true },
  ] },
  'dw.ins_product': { source: 'warehouse', rows: 14, note: '每个产品一行', cols: [
    { n: 'product_id', t: 'varchar', distinct: 14, nulls: 0, key: true },
    { n: 'line_of_business', t: 'varchar', distinct: 3, nulls: 0, sample: 'MOTOR, PROPERTY, LIABILITY' },
  ] },
  'stream.payment_events': { source: 'stream', rows: 3920, note: '赔付事件流，含冲正', cols: [
    { n: 'event_id', t: 'varchar', distinct: 3920, nulls: 0, key: true },
    { n: '__time', t: 'timestamp', distinct: 3871, nulls: 0 },
    { n: 'event_type', t: 'varchar', distinct: 2, nulls: 0, sample: 'PAYMENT, REVERSAL' },
    { n: 'payment_type', t: 'varchar', distinct: 2, nulls: 0, sample: 'INDEMNITY, EXPENSE' },
    { n: 'line_cd', t: 'varchar', distinct: 2, nulls: 0, sample: 'MOTOR, PROPERTY' },
    { n: 'amount', t: 'double', distinct: 3105, nulls: 0 },
  ] },
};

// ---------------------------------------------------------------- dimensions

const DIMS = {
  loss_line: { id: 'loss_line', name: '险种', type: 'categorical', owner: '周岚', since: '2026-11', values: { MOTOR: '车险', PROPERTY: '财产险', LIABILITY: '责任险' } },
  region: { id: 'region', name: '区域', type: 'categorical', owner: '周岚', since: '2026-11', values: { East: '华东', North: '华北' } },
  payment_kind: { id: 'payment_kind', name: '赔付类型', type: 'categorical', owner: '周岚', since: '2026-11', values: { INDEMNITY: '赔款', EXPENSE: '费用' } },
  loss_cause: { id: 'loss_cause', name: '出险原因', type: 'categorical', owner: '周岚', since: '2026-11', master: '主数据：出险原因代码表', values: {} },
};
const TIME = { id: 'payment_date', name: '支付日期' };

// ---------------------------------------------------------------- datasets and views
// `since` is the release an asset first appears in; null is not released yet.

const DATASETS = {
  payment_rows: {
    id: 'payment_rows', name: '赔付明细', table: 'dw.ins_claim_payment', source: 'warehouse', since: '2026-11', version: 1,
    grain: ['payment_id'], timeField: 'paid_at',
    fields: [
      { name: 'paid_at', col: 'paid_at', type: 'time', dim: 'payment_date' },
      { name: 'payment_type', col: 'payment_type', type: 'string', dim: 'payment_kind' },
      { name: 'claim_id', col: 'claim_id', type: 'string', dim: '' },
    ],
    measures: [{ name: 'paid', agg: 'sum', col: 'paid_amount', additive: true }],
    joins: [{ to: 'claim_rows', key: 'claim_id', card: 'many_to_one' }],
    mandatory: [{ col: 'payment_status', op: 'equals', value: 'CLEARED' }], timeRequired: false,
  },
  claim_rows: {
    id: 'claim_rows', name: '赔案', table: 'dw.ins_claim', source: 'warehouse', since: '2026-11', version: 1,
    grain: ['claim_id'], timeField: 'reported_at',
    fields: [{ name: 'cause_cd', col: 'cause_cd', type: 'string', dim: 'loss_cause' }, { name: 'policy_id', col: 'policy_id', type: 'string', dim: '' }],
    measures: [{ name: 'claim_count', agg: 'count', col: '', additive: true }],
    joins: [{ to: 'policy_rows', key: 'policy_id', card: 'many_to_one' }], mandatory: [], timeRequired: false,
  },
  policy_rows: {
    id: 'policy_rows', name: '保单', table: 'dw.ins_policy', source: 'warehouse', since: '2026-11', version: 1,
    grain: ['policy_id'], timeField: '',
    fields: [{ name: 'region', col: 'region_cd', type: 'string', dim: 'region' }, { name: 'product_id', col: 'product_id', type: 'string', dim: '' }],
    measures: [], joins: [{ to: 'product_rows', key: 'product_id', card: 'many_to_one' }], mandatory: [], timeRequired: false,
  },
  product_rows: {
    id: 'product_rows', name: '产品', table: 'dw.ins_product', source: 'warehouse', since: '2026-11', version: 1,
    grain: ['product_id'], timeField: '',
    fields: [{ name: 'line_of_business', col: 'line_of_business', type: 'string', dim: 'loss_line' }],
    measures: [], joins: [], mandatory: [], timeRequired: false,
  },
  payment_stream: {
    id: 'payment_stream', name: '赔付事件流', table: 'stream.payment_events', source: 'stream', since: null, version: 1,
    grain: ['event_id'], timeField: 'paid_at',
    fields: [
      { name: 'paid_at', col: '__time', type: 'time', dim: 'payment_date' },
      { name: 'payment_type', col: 'payment_type', type: 'string', dim: 'payment_kind' },
      { name: 'line_of_business', col: 'line_cd', type: 'string', dim: 'loss_line' },
    ],
    measures: [{ name: 'paid', agg: 'sum', col: 'amount', additive: true }],
    joins: [], mandatory: [{ col: 'event_type', op: 'equals', value: 'PAYMENT' }], timeRequired: true,
  },
};
const VIEWS = {
  paid_claims: {
    id: 'paid_claims', name: '已付赔案', root: 'payment_rows', since: '2026-11', version: 1,
    paths: [
      { path: ['payment_rows'], measures: ['paid'], fields: ['paid_at', 'payment_type'] },
      { path: ['payment_rows', 'claim_rows'], measures: ['claim_count'], fields: ['cause_cd'] },
      { path: ['payment_rows', 'claim_rows', 'policy_rows'], measures: [], fields: ['region'] },
      { path: ['payment_rows', 'claim_rows', 'policy_rows', 'product_rows'], measures: [], fields: ['line_of_business'] },
    ],
  },
  paid_stream: {
    id: 'paid_stream', name: '实时已付', root: 'payment_stream', since: null, version: 1,
    paths: [{ path: ['payment_stream'], measures: ['paid'], fields: ['paid_at', 'payment_type', 'line_of_business'] }],
  },
};

// ---------------------------------------------------------------- metrics

const METRICS = {
  paid_losses: {
    id: 'paid_losses', name: '已付赔款', version: 1, unit: '元', precision: 0, owner: '周岚',
    definition: '在一段时期内实际支付出去的赔款与理赔费用之和，按支付日期计。',
    formula: '已付赔款 = 赔款支付 + 理赔费用支付', synonyms: ['已决赔付', '赔付支出'],
  },
  indemnity_severity: {
    id: 'indemnity_severity', name: '案均赔款', version: 1, unit: '元/件', precision: 0, owner: '周岚',
    definition: '平均每件赔案支付的赔款，不含理赔费用。',
    formula: '案均赔款 = 赔款支付 ÷ 有赔款支付的赔案件数', synonyms: ['案均'],
  },
  paid_year_to_date: {
    id: 'paid_year_to_date', name: '年累计已付赔款', version: 1, unit: '元', precision: 0, owner: '周岚',
    definition: '从当年 1 月 1 日起累计到所问时点的已付赔款。',
    formula: '年累计 = 当年年初至今各月已付赔款之和', synonyms: ['YTD 已付'],
  },
};
const IMPLS = {
  m_paid: {
    id: 'm_paid', metric: 'paid_losses', view: 'paid_claims', role: 'primary', priority: 0, freshness: 'daily',
    exactness: 'exact', from: null, scope: {}, dims: ['loss_line', 'region', 'payment_kind'], kind: 'sum', since: '2026-11',
    definition: 'sum(payment_rows.paid_amount) by payment_date',
  },
  m_paid_fast: {
    id: 'm_paid_fast', metric: 'paid_losses', view: 'paid_stream', role: 'alternative', priority: -5, freshness: 'realtime',
    exactness: 'approximate', tolerance: 0.02, from: '2026-01', scope: { loss_line: ['MOTOR', 'PROPERTY'] },
    dims: ['loss_line', 'payment_kind'], kind: 'sum', since: null,
    definition: 'sum(payment_stream.amount) by payment_date',
    differences: ['数据集不同：payment_stream，而不是 payment_rows。这是位置上的差异，由“与主实现对账”的数据检查来验证。'],
    deviation: '取自实时流，延迟约一分钟；日终对账之前，金额与主实现可能有 2% 以内的出入。',
  },
  m_indemnity_severity: {
    id: 'm_indemnity_severity', metric: 'indemnity_severity', view: 'paid_claims', role: 'primary', priority: 0,
    freshness: 'daily', exactness: 'exact', from: '2025-01', scope: {}, dims: ['loss_line', 'region'], kind: 'ratio', since: '2026-11',
    definition: 'sum(payment_rows.paid_amount)[payment_kind equals INDEMNITY] / count(claim_rows) by payment_date',
    baseline: 'severity_2026',
  },
  m_paid_ytd: {
    id: 'm_paid_ytd', metric: 'paid_year_to_date', view: 'paid_claims', role: 'primary', priority: 0, freshness: 'daily',
    exactness: 'exact', from: null, scope: {}, dims: ['loss_line', 'region'], kind: 'ytd', needsPeriod: true, since: '2026-12',
    definition: 'sum(payment_rows.paid_amount) by payment_date, accumulated from the start of the year',
  },
};
const BASELINES = {
  severity_2026: {
    id: 'severity_2026', metric: 'indemnity_severity', source: '财务月报（手工抄录）', since: '2026-11', tolerance: 0.001,
    rows: [
      { from: '2026-01', to: '2026-08', slice: { loss_line: 'MOTOR' }, value: 2700 },
      { from: '2026-01', to: '2026-08', slice: { loss_line: 'LIABILITY' }, value: 3000 },
      { from: '2026-01', to: '2026-08', slice: {}, value: 1980 },
    ],
  },
};

// The few rows every number of the prototype is computed from.
const MONTHS = ['2025-11', '2025-12', '2026-01', '2026-02', '2026-03', '2026-04', '2026-05', '2026-06', '2026-07', '2026-08'];
const ROWS = [
  { m: '2025-11', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 700, claim: 'C1' },
  { m: '2026-01', loss_line: 'LIABILITY', region: 'North', payment_kind: 'INDEMNITY', paid: 3000, claim: 'C2' },
  { m: '2026-02', loss_line: 'LIABILITY', region: 'North', payment_kind: 'EXPENSE', paid: 400, claim: 'C2' },
  { m: '2026-03', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 500, claim: 'C3' },
  { m: '2026-04', loss_line: 'PROPERTY', region: 'East', payment_kind: 'INDEMNITY', paid: 300, claim: 'C4' },
  { m: '2026-05', loss_line: 'MOTOR', region: 'North', payment_kind: 'INDEMNITY', paid: 4000, claim: 'C5' },
  { m: '2026-06', loss_line: 'MOTOR', region: 'East', payment_kind: 'EXPENSE', paid: 250, claim: 'C3' },
  { m: '2026-07', loss_line: 'PROPERTY', region: 'North', payment_kind: 'INDEMNITY', paid: 1200, claim: 'C6' },
  { m: '2026-08', loss_line: 'MOTOR', region: 'East', payment_kind: 'INDEMNITY', paid: 900, claim: 'C7' },
];

const FRESH = { realtime: '实时', intraday: '日内', daily: '每日' };
const STALE = { realtime: 0, intraday: 1, daily: 2 };
const ROLE = { primary: '主实现', alternative: '备选实现', deprecated: '已弃用' };
const CARD = { many_to_one: '多对一', one_to_one: '一对一' };
const KINDS = {
  dimension: { name: '维度', dir: 'dimensions', all: () => DIMS },
  dataset: { name: '数据集', dir: 'datasets', all: () => DATASETS },
  view: { name: '分析视图', dir: 'views', all: () => VIEWS },
  metric: { name: '业务指标', dir: 'metrics', all: () => METRICS },
  tech: { name: '技术指标', dir: 'technical-metrics', all: () => IMPLS },
  baseline: { name: '对账基准', dir: 'baselines', all: () => BASELINES },
};

// ---------------------------------------------------------------- people, and one who is not a person

const PEOPLE = {
  lin: { name: '林珂', title: '分析师', group: '理赔分析-华东', roles: ['analyst'] },
  zhoulan: { name: '周岚', title: '业务负责人', group: '理赔业务', roles: ['owner'] },
  shentuo: { name: '沈拓', title: '数据工程师', group: '数据平台', roles: ['engineer'] },
  guheng: { name: '顾衡', title: '发布审批人', group: '数据治理', roles: ['approver'] },
  bailu: { name: '白露', title: '域负责人', group: '理赔业务', roles: ['domain'] },
  weichuan: { name: '魏川', title: '运维人员', group: '平台运维', roles: ['operator'] },
  // An agent is an actor with a list of tools. Approving, releasing and granting are not on it.
  agent: { name: '编写智能体', title: '智能体，代沈拓起草', group: '数据平台', roles: ['agent'], agent: true },
};
const WORKSPACES = [
  { id: 'home', name: '首页', sub: '待办 · 提议', roles: ['analyst', 'owner', 'engineer', 'approver', 'domain', 'operator', 'agent'], home: '#/home' },
  { id: 'metrics', name: '指标', sub: '查找 · 询问', roles: ['analyst', 'owner', 'engineer', 'approver', 'domain'], home: '#/metrics' },
  { id: 'model', name: '建模', sub: '表 · 数据集 · 视图 · 指标', roles: ['owner', 'engineer', 'approver', 'agent'], home: '#/model' },
  { id: 'changes', name: '变更', sub: '草稿 · 评审', roles: ['owner', 'engineer', 'approver', 'agent'], home: '#/changes' },
  { id: 'releases', name: '发布', sub: '准入 · 生效', roles: ['owner', 'engineer', 'approver'], home: '#/releases' },
  { id: 'access', name: '访问', sub: '授权 · 范围', roles: ['domain'], home: '#/access/grants' },
  { id: 'ops', name: '运维', sub: '服务 · 执行', roles: ['operator'], home: '#/ops' },
];

// ---------------------------------------------------------------- what an agent says
// There is no model behind the prototype. These are what an authoring agent
// would hand back: a value for a field, where it got it from, and how sure it is.

const AGENT = {
  dataset: {
    brief: '根据表结构和画像起草数据集',
    tools: ['描述数据源：stream.payment_events 的列、类型和画像', '读取数据集的契约（JSON Schema）', '搜索已发布资产：赔付类型、险种两个维度', '起草：粒度、字段、度量', '校验：第 1、2 层', '试运行：按月取一行'],
    suggestions: [
      { id: 's1', field: '粒度', value: 'event_id', why: '画像：event_id 在 3,920 行中有 3,920 个不同取值，没有空值。', conf: '高', apply: (d) => { d.grain = ['event_id']; } },
      { id: 's2', field: '时间字段', value: 'paid_at ← __time', why: 'Druid 的数据源都以 __time 为时间列；与已发布数据集 payment_rows 的时间字段同名，映射到同一个维度「支付日期」。', conf: '高', apply: (d) => { d.timeField = 'paid_at'; } },
      { id: 's3', field: '字段 line_of_business', value: '代表维度「险种」', why: 'line_cd 的取值 MOTOR、PROPERTY 都在维度「险种」列出的取值里；责任险在流里没有出现。', conf: '中', apply: (d) => { const f = d.fields.find((x) => x.col === 'line_cd'); if (f) f.dim = 'loss_line'; } },
      { id: 's4', field: '度量 paid', value: 'sum(amount)，可加', why: '与 payment_rows 的度量 paid 同名同聚合，方便技术指标在两个视图上写同样的配置。', conf: '高', apply: (d) => { if (!d.measures.length) d.measures.push({ name: 'paid', agg: 'sum', col: 'amount', additive: true }); } },
      { id: 's5', field: '强制过滤', value: 'event_type equals PAYMENT', why: '流里有 REVERSAL（冲正）事件，金额为负。不过滤的话，已付会被冲减两次——数仓明细里冲正是改状态，不是加一行。', conf: '中', apply: (d) => { d.mandatory = [{ col: 'event_type', op: 'equals', value: 'PAYMENT' }]; } },
    ],
    questions: ['流里的冲正事件要不要计入？我按“不计入”起草了强制过滤，与数仓明细的口径一致，但这需要业务负责人确认。', '流只有车险和财产险。责任险是没有接入，还是确实没有实时赔付？这决定备选实现的覆盖范围怎么写。'],
  },
  view: {
    brief: '根据数据集和关联起草分析视图',
    tools: ['读取数据集 payment_stream 及其关联', '读取分析视图的契约', '起草：根数据集、路径、取用的度量和字段', '校验：每个维度只经一条路径到达'],
    suggestions: [
      { id: 'v1', field: '根数据集', value: 'payment_stream', why: '度量 paid 在它上面；它没有向外的关联，所以视图只有一条路径。', conf: '高', apply: (d) => { d.root = 'payment_stream'; } },
      { id: 'v2', field: '取用', value: 'paid；paid_at、payment_type、line_of_business', why: '与已发布视图 paid_claims 对齐可用的维度。这个视图到不了「区域」：流里没有保单号，接不到保单。', conf: '高', apply: (d) => { d.paths = [{ path: ['payment_stream'], measures: ['paid'], fields: ['paid_at', 'payment_type', 'line_of_business'] }]; } },
    ],
    questions: ['这个视图没有「区域」。按区域授权的人将用不了建在它上面的指标——这是可以接受的限制，还是应该先给流补上保单号？'],
  },
  metric: {
    brief: '根据文档起草业务指标，并找相似条目',
    tools: ['搜索已发布资产：名称和同义词相近的业务指标', '读取业务指标的契约', '读取附上的文档：《理赔经营分析口径手册》第 3 章', '起草：定义、文字公式、单位'],
    suggestions: [
      { id: 'm1', field: '定义', value: '在一段时期内结案的赔案，从报案到结案平均经过的天数。', why: '《理赔经营分析口径手册》3.2：“结案周期指赔案自报案日至结案日的自然日天数，按结案日所在期间统计。”', conf: '高', apply: (d) => { d.definition = '在一段时期内结案的赔案，从报案到结案平均经过的天数，按结案日所在时期统计。'; } },
      { id: 'm2', field: '文字公式', value: '结案周期 = 各赔案（结案日 − 报案日）之和 ÷ 结案件数', why: '同上，3.2 的计算说明。', conf: '高', apply: (d) => { d.formula = '结案周期 = 各赔案（结案日 − 报案日）之和 ÷ 结案件数'; } },
      { id: 'm3', field: '单位', value: '天', why: '手册的示例报表以“天”为单位，保留一位小数。', conf: '中', apply: (d) => { d.unit = '天'; d.precision = 1; } },
    ],
    questions: ['手册没有说重开的赔案怎么算：按第一次结案，还是最后一次？', '字典里没有找到相近的条目。'],
  },
  tech: {
    brief: '根据业务指标的定义和视图的度量起草技术指标',
    tools: ['读取业务指标 paid_losses v1 的定义', '读取视图 paid_stream 提供的度量和字段', '读取主实现 m_paid 的有效定义', '起草：输入、画像、覆盖范围', '校验：第 1、2 层', '对账：与主实现按月比较'],
    suggestions: [
      { id: 't1', field: '输入', value: 'paid，不加过滤', why: '业务指标的定义是赔款与费用之和；主实现 m_paid 也不过滤赔付类型。加了过滤就成了逻辑差异。', conf: '高', apply: (d) => { d.filterValue = ''; d.type = 'simple'; } },
      { id: 't2', field: '画像', value: '备选实现，实时，近似，容差 2%', why: '流在日终对账前可能缺少或多出少量事件。过去 8 个月按月与主实现比较，最大偏差 1.2%。', conf: '中', apply: (d) => { d.role = 'alternative'; d.freshness = 'realtime'; d.exactness = 'approximate'; d.tolerance = '0.02'; } },
      { id: 't3', field: '偏差说明', value: '取自实时流，延迟约一分钟…', why: '与主实现的差异只在数据集（位置差异），但近似需要向使用者说明。', conf: '高', apply: (d) => { d.deviation = '取自实时流，延迟约一分钟；日终对账之前，金额与主实现可能有 2% 以内的出入。'; } },
    ],
    questions: ['覆盖范围我写成“车险、财产险，2026-01 起”，因为流只有这两个险种、从那时开始有数据。请确认。'],
  },
  dimension: {
    brief: '对照数据，检查取值是否列全',
    tools: ['读取维度「出险原因」及其主数据来源', '描述数据源：dw.ins_claim.cause_cd 的取值分布'],
    suggestions: [{ id: 'd1', field: '取值', value: '数据里有 6 个取值，主数据列了 6 个，一致', why: 'cause_cd 的 6 个取值都在出险原因代码表里；另有 1% 的行为空。', conf: '高', apply: () => {} }],
    questions: ['有 1% 的赔案没有出险原因。按这个维度分组时，它们会成为“（空）”一组——需要在维度说明里写明吗？'],
  },
  baseline: {
    brief: '从粘贴的报表里读出期望值',
    tools: ['读取对账基准的契约', '读取粘贴的表格', '校验：切片所用的维度和取值都存在'],
    suggestions: [{ id: 'b1', field: '新增一行', value: '2026-01 至 2026-08，险种为财产险：750', why: '粘贴的表格第 4 行。', conf: '高', apply: (d) => { d.rows.push({ from: '2026-01', to: '2026-08', slice: { loss_line: 'PROPERTY' }, value: 750 }); } }],
    questions: [],
  },
};
