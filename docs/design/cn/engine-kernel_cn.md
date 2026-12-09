# 引擎内核设计

| 项目 | 值 |
| --- | --- |
| 版本 | 0.18，公开版 |
| 日期 | 2026-12-09 |
| 状态 | 按已建成的样子描述内核。讲到语义层其余部分的地方，会说明哪些是设计、哪些已经存在 |

> 本文为英文原文 [Engine kernel design](../engine-kernel.md) 的中文翻译。

本文是[引擎设计](engine-design_cn.md)的延续，该文的第 0 至 4 章在前；小于 5 的章节号都在那份文档里。内核周围的那一层在[语义层设计](semantic-layer_cn.md)中描述。

**0.18 中的变化**：又多了一个 crate。`pp-semantic-gateway` 是浏览器网关，第四个进程：它让人登录，以 cookie 保存会话，并用读令牌通过 gRPC 调用指标服务和目录服务，以 JSON 应答。它不依赖其他任何 crate：它的客户端由两个服务契约的副本生成（5.1、5.3）。

**0.17 中的变化**：又多了两个 crate。`pp-semantic-catalogue` 打开一次发布，按其记录校验，并从中推导出读者要问的东西；`pp-semantic-catalogue-service` 以第三个进程的身份通过 gRPC 提供这些，只读仓库，不被授予任何引擎连接（5.1、5.3）。

**0.12 中的变化**：第十四个 crate，`pp-semantic-service`，即指标服务：第二个进程，把内核作为库嵌入。编译服务没有变化，仍然不持有任何引擎凭据（5.1、5.3）。

**0.11 中的变化**：第十三个 crate，`pp-semantic-compute`，它在某次发布上计算按业务指标写的查询：做计划、用内核编译并执行（5.1、5.3）。

**0.10 中的变化**：第十二个 crate，`pp-semantic-metric`，它为按业务指标写的查询做计划，既不接触内核也不接触引擎（5.1、5.3）。

**0.9 中的变化**：第十一个 crate，`pp-semantic-check`，它是第一个使用 `pp-semantic-execute` 的（5.1、5.3）。

**0.8 中的变化**：第十个 crate，`pp-semantic-execute`，项目中第一段与引擎对话的代码（5.1、5.3、第 7 章）。

**0.7 中的变化**：第九个 crate，`pp-semantic-release`（5.1、5.3）。

**0.6 中的变化**：文档被拉回到与代码一致。门面的代码清单（6.4）就是代码里的；线程模型（6.5）不再描述一个曾经计划、但从未建成的按线程缓存；结构（5.1、5.3）展示八个 crate 及其真实的依赖；服务（6.8）按它的各个部分来描述；凡是把指标服务或执行组件写得好像已经存在的地方，现在都写明是设计。

## 5 内核的总体设计

### 5.1 结构

```mermaid
flowchart TB
  CL["今天的调用方<br/>Java 和 Python 客户端 · 示例 · 集成测试工具包"]
  SL["指标服务与执行（已设计，未建成）"]

  subgraph H["服务宿主"]
    S["pp-cube-service<br/>gRPC：Compile · ValidateModel · GetMeta · 模型版本<br/>模型存储 · 工作线程池 · 遥测"]
  end

  subgraph K["编译内核：一个纯函数"]
    C["pp-cube-compile<br/>门面：compile(model, query, context)"]
    A["pp-cube-adapter<br/>通过规划器的桥接接口驱动它"]
    M["pp-cube-model<br/>契约类型 · 加载 · 校验"]
    D["pp-cube-dialect<br/>方言模板与函数"]
    U["cubesqlplanner（上游，未改动）<br/>语义规划 · SQL 生成"]
  end

  subgraph L["语义层，就已建成的部分而言"]
    SM["pp-semantic-model<br/>元模型 · 第 1、2 层校验"]
    SP["pp-semantic-projection<br/>资产到 Cube 模型和绑定文件"]
    SR["pp-semantic-release<br/>资产文件到存储中的一个模型版本"]
    SX["pp-semantic-execute<br/>在引擎上执行一条已编译的语句"]
    SK["pp-semantic-check<br/>在引擎上对资产做数据检查"]
    SQ["pp-semantic-metric<br/>为按业务指标写的查询做计划"]
    SC["pp-semantic-compute<br/>在某次发布上计算这样的查询"]
    SS["pp-semantic-service<br/>指标服务，一个独立的进程"]
    SG["pp-semantic-catalogue<br/>打开一次发布，并按其记录校验"]
    SH["pp-semantic-catalogue-service<br/>目录服务，一个独立的进程"]
    SW["pp-semantic-gateway<br/>浏览器网关，一个独立的进程"]
  end

  V["pp-cube-conformance<br/>执行用例与清单（manifest）"]
  CC["Cube Core（仅用于测试环境，供对比）"]
  OLAP[("Presto · Druid · Doris")]

  CL -->|"模型版本 · 查询 · 上下文"| S
  SL -.->|"已设计"| S
  S --> C
  S --> M
  C --> A
  C --> D
  C --> M
  A --> M
  A --> D
  A -->|"实现并调用"| U
  SM --> M
  SP --> SM
  SP --> M
  SR --> SP
  SR -->|"写入服务所读取的模型版本"| S
  SX --> C
  SK --> SX
  SQ --> SP
  SC --> SQ
  SC --> SX
  SC --> C
  SS --> SC
  SK --> SP
  SK --> C
  SX -->|"一条已编译的语句 · 返回行"| OLAP
  V --> C
  V --> SP
  CL -->|"自己执行 SQL"| OLAP
  V -.->|"同一个模型和查询，由引擎检查交给它"| CC
```

请求指定一个模型版本；模型本身则从存储、启动时给定的文件或 `PublishModel` 到达服务。只有 `pp-cube-adapter` 接触规划器。内核的任何 crate 以及服务，都不依赖语义 crate。

### 5.2 三条原则

- **上游代码不改动。** `cubesqlplanner` 以 git submodule 的形式引入，固定在某个 commit 上；本项目的代码位于适配器层及其之上。需要的改动先在适配器里尝试；只有当上游确实必须改动时，才把改动提交到上游，本地不保留补丁。
- **内核是一个纯函数。** 没有 IO，没有凭据，没有会话状态。同样的模型、查询和上下文给出同样的结果。这说的是 `pp-cube-compile` 以及它所依赖的东西。承载它的服务会读取模型版本、持有 token 和一份证书，并保留已加载的版本；它是宿主，不是这个函数的一部分。执行归语义层：它的指标服务会执行内核为按业务指标写的查询编译出的语句。编译服务的调用方仍然自己执行 SQL。
- **依赖只有一个方向。** 语义层的其余部分依赖内核；内核不依赖其中任何部分。移动上游固定点或改变方言，都不应要求改动编写、发布或执行。

### 5.3 工作区

```text
pp-cube-engine/
├── vendor/cube/                 upstream repository (git submodule, pinned, read-only)
├── crates/
│   ├── pp-cube-model            contract types, YAML/JSON loading, validation, model versions as bundles
│   ├── pp-cube-dialect          templates and functions for presto · doris · druid; knows nothing of the planner
│   ├── pp-cube-adapter          implements cubesqlplanner's bridge interfaces and drives it
│   ├── pp-cube-compile          the facade: compile, a prepared model, the fingerprint
│   ├── pp-cube-service          the gRPC service and process entry point; model store, worker pool, telemetry
│   ├── pp-cube-conformance      shared execution cases and their manifests, a domain scenario, cases on a projected model
│   ├── pp-semantic-model        the semantic layer's meta-model and the first two tiers of its validation
│   ├── pp-semantic-projection   semantic assets to a Cube model and a binding file
│   ├── pp-semantic-release      asset files to a model version the service loads; the tool ppcube-release
│   ├── pp-semantic-execute      one compiled statement on an engine, and its rows: Presto and Druid
│   ├── pp-semantic-check        data checks of assets on an engine; the tool ppcube-check
│   ├── pp-semantic-metric       a query by business metric: checked, with its implementation chosen and its Cube query written
│   ├── pp-semantic-compute      such a query computed on a release, answered with its basis; the tool ppcube-metric
│   ├── pp-semantic-service      the metric service over gRPC, a process of its own; ppcube-metric-service
│   ├── pp-semantic-catalogue    a release held to its record: its assets, what is derived from them, the generated model, lineage
│   ├── pp-semantic-catalogue-service the catalogue over gRPC, read-only, a process of its own; ppcube-catalogue-service
│   └── pp-semantic-gateway      the browser gateway: sign-in, the session, the two services as JSON; ppcube-gateway
├── templates/                   dialect templates (data files): presto · doris · druid
├── clients/                     Java and Python clients, stubs generated from the service contract
├── examples/                    an insurance portal with a Java and a Python back end, and a model store
├── tools/integration-kit/       a kit for testing by hand against real engines
├── deploy/                      a three-replica deployment
├── scripts/                     the check script, the engine tiers, the comparison with Cube Core
├── openspec/                    implemented behaviour as specs, and the record of every change
└── Cargo.toml                   carries the same [patch] section as upstream
```

上游工作区使用自己的 `chrono-tz` 分支。本工作区的 `Cargo.toml` 带有相同的 `[patch]` 段，工具链通道也以上游为准；检查脚本会拿两者与固定的 commit 比较。

各 crate 之间的依赖，全部单向：

| Crate | 依赖 |
| --- | --- |
| `pp-cube-model`、`pp-cube-dialect` | 不依赖工作区内的任何 crate |
| `pp-cube-adapter` | `pp-cube-model`、`pp-cube-dialect`，以及随仓库引入（vendored）的规划器 |
| `pp-cube-compile` | `pp-cube-adapter`、`pp-cube-dialect`、`pp-cube-model` |
| `pp-cube-service` | `pp-cube-compile`、`pp-cube-model` |
| `pp-semantic-model` | `pp-cube-model`，为了过滤运算符 |
| `pp-semantic-projection` | `pp-semantic-model`、`pp-cube-model`；门面仅在它的测试中 |
| `pp-semantic-release` | `pp-semantic-projection`、`pp-semantic-model`、`pp-cube-model`，以及用于计算模型摘要的 `pp-cube-compile`；服务仅在它的测试中 |
| `pp-semantic-execute` | `pp-cube-compile`，因为它接收编译结果 |
| `pp-semantic-check` | `pp-semantic-execute`、`pp-semantic-projection`、`pp-semantic-model`，用于读取资产文件的 `pp-semantic-release`，以及用来编译其问题的 `pp-cube-compile` 和 `pp-cube-model` |
| `pp-semantic-metric` | `pp-semantic-projection`，因为它读取绑定文件；以及 `pp-semantic-model`，因为要用到画像的取值。不依赖内核：它写出 Cube 查询，不编译任何东西 |
| `pp-semantic-compute` | 用于计划的 `pp-semantic-metric`，用于在发布的模型上编译计划的 `pp-cube-compile` 和 `pp-cube-model`，用于执行的 `pp-semantic-execute`，用于读取发布的 `pp-semantic-release`，以及用于绑定文件的 `pp-semantic-projection` |
| `pp-semantic-service` | `pp-semantic-compute`，它把后者的结果作为消息返回；用于查询和计划的 `pp-semantic-metric`；用于连接文件的 `pp-semantic-execute`；以及用于仓库的 `pp-semantic-release`。不依赖 `pp-cube-service`：两个服务不共用代码 |
| `pp-semantic-catalogue` | 用于仓库和摘要的 `pp-semantic-release`，用于资产和目录的 `pp-semantic-model`，用于绑定文件的 `pp-semantic-projection`，以及用于生成模型及其摘要的 `pp-cube-compile` 和 `pp-cube-model`。它不编译也不执行任何东西 |
| `pp-semantic-catalogue-service` | `pp-semantic-catalogue`，它把后者的结果作为消息返回；以及用于仓库的 `pp-semantic-release`。不依赖 `pp-cube-service` 和 `pp-semantic-service`：与两者都不共用代码 |
| `pp-semantic-gateway` | 不依赖任何语义层 crate，也不依赖内核：它的指标服务和目录服务客户端由两份契约的副本生成，有测试保证副本与服务的文件一致 |
| `pp-cube-conformance` | `pp-cube-compile`、`pp-cube-model`，以及 `pp-semantic-model` 和 `pp-semantic-projection`，用于投影模型上的用例 |

`pp-semantic-model` 和 `pp-semantic-projection` 是不读任何文件的库。`pp-semantic-release` 读取一个业务线的资产文件，并把一个模型版本写到服务的存储能找到的地方；它与服务共享那个目录，不共享代码。`pp-semantic-execute` 接收一个编译结果和一个连接，返回行，支持 Presto 和 Druid；`pp-semantic-check` 调用它，用于资产的数据检查；内核仍然不与任何引擎对话。语义层的其余部分（编写、发布、规划、权限执行、执行、执行依据）在[语义层设计](semantic-layer_cn.md)中设计，并将加入同一个工作区。

## 6 各 crate 的设计

### 6.1 `pp-cube-model`：契约与校验

- 契约类型是纯数据结构，可跨线程共享，可序列化。
- 加载：YAML 或 JSON → 契约类型。加载器是本项目自己的，建立在一个 YAML 解析器和一个 JSON 解析器之上；其中没有任何东西来自上游 fixtures。一个版本的模型文件被组装成一个模型，一个 cube 或视图一个文件。
- 一个经过校验的模型，连同它的版本名和内容摘要，就是一个模型包；服务保存着一份它们的目录（catalogue）。
- 校验有两层：
  - **Cube 合法性**：必填字段、允许的类型取值、成员引用可解析、join（关联）目标存在、参与 join 的 cube（数据立方体）有主键、一对 cube 只有一个 join。
  - **基线约束**：[引擎设计](engine-design_cn.md) 3.5 中的每一项；基线之外的字段是错误，错误信息会指明该字段。
- 校验结果是一个结构化的问题列表，每项包含对象路径、规则 id 和消息，适合在建模界面中展示。

`sql` 是否为单表的行级查询，需要解析 SQL 文本。`sqlparser` 用于语法检查：恰好一个 `SELECT`、一张表、没有 `GROUP BY`、`DISTINCT`、窗口函数或 join。它只做判断，不改写文本。

### 6.2 `pp-cube-adapter`：实现桥接接口

规划器通过一组 trait 访问模型。适配器在契约类型之上实现这些 trait。B0 需要的是：

| 接口组 | 职责 | B0 实现 |
| --- | --- | --- |
| 模型访问 | 按路径给出 cube、维度、度量和 segment（分段）的定义；成员的种类 | 直接读取契约类型 |
| 成员表达式 | 把 `{CUBE}.x` 和 `{member}` 编译成规划器所需的模板和依赖列表 | 解析花括号引用，产出形如 `{arg:N}` 的模板 |
| join 图 | 对一组 cube，返回 join 树以及每个 cube 是否发生行放大 | 返回唯一路径，路径不唯一则是错误。一个 cube 是否被重复，沿树双向跟随，与固定版本规划器自己的 `join_multiplication.rs` 相同：多对一 join 重复它通向的 cube 以及其后的所有 cube，一对多 join 重复它出发的 cube 以及其前的所有 cube |
| 方言工具 | 时间截断、时区转换、时间戳转换、间隔运算等 | 调用 `pp-cube-dialect` |
| 模板渲染 | 按名称渲染模板 | 调用 `pp-cube-dialect` |
| 查询选项 | 把 Cube 查询 JSON 转换为规划器的查询选项 | 逐字段转换 |
| 其余部分 | 预聚合、`case`、地理、安全上下文等 | 返回空；模型校验保证它们不会被使用 |

**已完成的内容，与 0.4 计划不同**：没有复制上游 fixtures。适配器是本项目自己的实现，约 3,500 行；fixtures 只作为接口用法的参考。非法输入返回错误，绝不 panic。因此仓库里没有任何从上游复制来的文件。

除了桥接，适配器还做两件事，都是为了让上游保持不变：

- **规划前的检查。** 规划器会接受一些结果含糊或目标引擎无法执行的查询。适配器先按方言的声明检查它们，然后回答「不支持」或给出指明成员的查询错误：路径含糊的 join、对重复行计数的过滤、方言缺少的间隔单位、方言声明拒绝的特性。
- **规划后的一次定向改写。** 对于拥有 `kernel/rolling_select` 模板的方言（只有 Druid），规划器生成的滚动窗口 `SELECT`——它在时间范围上把时间序列左连接到聚合——改写为带过滤和分组的交叉连接，再按时段相等连接回该序列。改写发生在渲染 `statements/select` 的唯一位置；结果行与其他引擎一致；这种形式放不下的部分会报错，绝不丢弃。

### 6.3 `pp-cube-dialect`：方言

方言有三个部分：

- **模板**：Jinja 字符串，属于数据。基础模板集和各方言的覆盖项，都从固定 commit 处的 JavaScript 代码转写到数据文件里，每个模板都注明自己的来源。规划器用 `minijinja` 渲染；适配器使用同一个库。
- **函数**：时间截断、时区转换、间隔运算、时间戳转换，以及从起点算起某个时刻所属的时段；模板加少量 Rust。
- **一份声明**：它的间隔字面量接受哪些单位、它的 SQL 需要哪些会话设置、以及它拒绝哪些特性。查询一旦用到了方言不支持的内容，就回答「不支持」并指明成员；不会生成可能出错的 SQL。

| 引擎 | 模板来源 | 本项目自有的模板 | 与 Cube Core 的关系 |
| --- | --- | --- | --- |
| Presto 0.296 | 基础集 36 个，Cube 的 PrestoDB 方言 19 个 | 无 | 一百个用例，SQL 相同 |
| Doris 2.1.8 | Cube 没有 Doris 方言。基础集 34 个，Cube 的 MySQL 方言 7 个 | 9 个：时区转换、截断、时间戳转换、间隔运算、从起点算起的时段、近似去重计数 | 没有可比较的对象；仅由执行环节接受 |
| Druid 26.0 | 基础集 40 个，Cube 的 Druid 方言 7 个，Cube 的 MySQL 方言 1 个（时间序列） | 5 个：间隔字面量、从起点算起的时段、近似去重计数、等值合并键、滚动窗口。另有两个改写上游模板：合并用的 `select` 和时间序列 | 九十六个用例中，六十四个相同；三个被 Cube Core 拒绝；二十九个其 SQL 在 Druid 上失败 |

**内核在 Druid 上自己写出来的部分**，这些地方 Cube Core 的 Druid 方言给不出东西，或者给出的 SQL 跑不通：

| 特性 | Cube Core 1.8.28，Druid 方言 | 内核 |
| --- | --- | --- |
| 近似去重计数 | 拒绝 | `APPROX_COUNT_DISTINCT` |
| 从起点算起、跨多个单位的时段 | 拒绝 | `TIME_FLOOR(t, 'P2D', origin)` |
| 带偏移的粒度；时间偏移 | 写出 `INTERVAL 3 day`，Druid 无法解析 | `INTERVAL '3' DAY` |
| 多个事实表；对重复行求和 | 在键的 `UNION ALL` 之上按「相等或都为空」连接；Druid 两种都拒绝 | 选择规划器的 `FULL JOIN` 合并；按等值连接并按合并后的键分组，空键的行在此汇合 |
| 滚动窗口、期间累计 | Druid 无法解析的时间序列，以及范围连接 | 用 `VALUES` 表示序列；范围连接被改写（6.2） |

这些偏离遵循所有者的规则：**只有在做得更好的地方，内核才可以离开 Cube Core。** 目前为止「更好」是可判定的：Cube Core 给不出 SQL，或者给出的 SQL 被引擎拒绝。用例在自己的清单（manifest）里声明 `cube_core: refuses | differs`，Druid 执行检查每次运行都会问 Cube Core 和 Druid 这件事是否仍然成立。没有声明的用例必须与 Cube Core 相同。

### 6.4 `pp-cube-compile`：门面

对外有一个函数 `compile`，以及一个供保留模型的宿主使用的类型 `PreparedModel`。校验属于 `pp-cube-model`（`validate_model`、`validate_yaml`、`validate_json`），门面会先调用它。按标识符取元数据属于服务（6.8）。代码清单照代码列出；同一结果在线上传输（wire）时的名称在服务契约里。

```rust
/// What a compilation needs besides the model and the query.
pub struct CompileContext {
    /// Correlation only; excluded from result identity.
    pub request_id: String,
    pub dialect: DialectId,
    /// An IANA name. A query that names its own timezone is compiled in that one.
    pub timezone: String,
    /// Restrictions appended as top-level AND entries beside user filters.
    pub security_filters: Vec<Filter>,
}

/// One SELECT in the context's dialect and the values of its placeholders, in order.
pub struct Compiled {
    pub columns: Vec<OutputColumn>,
    pub used_cubes: Vec<UsedCube>,
    /// SHA-256 of the model's content, the query, the context and the build identity.
    pub fingerprint: [u8; 32],
    pub sql: String,
    pub parameters: Vec<Parameter>,
    /// Engine session settings this SQL needs, which the executor must apply.
    pub session_properties: Vec<SessionProperty>,
}

/// Caller-facing errors contain no planner SQL or physical source diagnostics.
pub enum CompileError {
    /// The model is invalid; the issues are those of the model validator.
    Model(Vec<ValidationIssue>),
    /// The caller can correct it; the message names the member or the rule.
    Query(String),
    /// A recognized request is outside the baseline or what the dialect implements.
    Unsupported(String),
    /// The kernel or the planner failed; a safe category, never raw diagnostics.
    Internal { detail: String },
}

/// Compiles one query after validating the complete model.
pub fn compile(
    model: &Arc<Model>,
    query: &Query,
    context: &CompileContext,
) -> Result<Compiled, CompileError>;

/// A model validated and digested once, ready to compile many queries.
impl PreparedModel {
    pub fn new(model: Arc<Model>) -> Result<Self, CompileError>;
    pub fn compile(&self, query: &Query, context: &CompileContext) -> Result<Compiled, CompileError>;
    pub fn digest(&self) -> String;
}
```

`compile` 校验模型，拒绝基线之外的已识别特性，检查安全过滤器，计算 fingerprint，把安全过滤器追加到查询过滤器的一份副本上，然后调用适配器的 `plan(model, query, dialect, timezone)`。输入绝不被改动。

安全过滤器作为查询的顶层过滤项追加，与用户的过滤器并列。它们不会落到用户自己的「or」分组里，因为追加发生在门面内部，调用方无法选择位置。

### 6.5 线程模型

规划器通篇使用 `Rc`，不能跨线程。所以：

- 模型是 `Arc<Model>`，跨线程共享。
- 适配器为每次编译、在执行编译的线程上构建规划器需要的东西（模型求值器、join 图、方言工具、查询选项）。规划器的任何东西都不在两次编译之间保留，也不在线程之间共享。
- 对一个模型只做一次的是它的准备：校验、内容摘要，以及把视图展开为 cube（`PreparedModel`）。服务在加载一个版本时准备它。
- 对一个进程只做一次的是读取方言：它的模板和声明在首次使用时解析，并被共享。
- 编译在固定大小、带有界队列的工作线程池（`CompilePool`）上同步运行。服务把请求分派到线程池，不在异步运行时的线程上调用规划器；队列满了就给出答复，而不是等待。

0.4 曾计划按线程缓存规划器上下文，以模型摘要和方言为键。它没有建成：测得的编译时间（[性能](../../performance.md)）并不要求它，而按线程缓存 `Rc` 对象是内核不需要的状态。

### 6.6 错误模型

规划器的错误分两类：用户错误和内部错误。门面把它们映射到 6.4 的四种错误上。返回给调用方的消息只包含成员名和规则，不包含物理表结构。

### 6.7 确定性

- 被测的六条查询在不同进程运行中给出相同输出，但规划器使用哈希容器，没有结构性保证。
- 保障措施是：每类基线查询各有一个 golden（快照）用例，在 CI 中由若干独立进程分别编译并比较；出现差异就追溯到上游，把修复提交到那里。
- `fingerprint` 包含内核版本和固定的上游 commit，用于计划缓存和问题追溯。**因此每一次内核发布、每一次移动固定点，都会改变所有 fingerprint**；以 fingerprint 为键的缓存在升级后会未命中一次。

### 6.8 `pp-cube-service`：服务

契约是 `ppcube.engine.v1.CubeEngine`，定义在 `crates/pp-cube-service/proto/engine.proto`，一切以它为准。0.4 的草案版清单已被取代并删除。

| 操作 | 说明 |
| --- | --- |
| `Compile` | 指定一个可用的模型版本、一个方言、一个时区和安全过滤器；返回 SQL、带类型的参数、列、用到的 cube、会话属性和 fingerprint。只有当方言覆盖查询读取的每个数据源时才返回 SQL |
| `ValidateModel` | 返回所有问题；没有问题时返回内容摘要 |
| `GetMeta` | 某个模型版本公开的 cube、视图和成员；绝不返回 SQL 或表。**只按标识符查找，不做搜索** |
| `ListModels`、`PublishModel`、`RetireModel` | 模型版本；默认关闭，使用 token 时需要管理员 token |

它的各个部分：

| 部分 | 作用 |
| --- | --- |
| 核心 `CubeService` | 发布、下线和列出模型版本；编译；回答元数据。同步，不启动任何服务器 |
| gRPC 层 | `ppcube.engine.v1.CubeEngine` 和标准的 `grpc.health.v1.Health` |
| 模型存储 | 从一个目录或一个 S3 协议的桶读取版本，其布局为 `<business line>/models/<version>/`，内含 `manifest.json`、`cubes/` 和 `views/`，并跟随它。出现其他名字的文件会使该版本失败 |
| 工作线程池 | 6.5 |
| 遥测 | 通过 HTTP 提供的指标，以及结构化日志 |

模型通过三种途径到达服务：从存储、从启动时指定的文件，或通过 `PublishModel`。

目前的实现：模型版本来自共享存储——一个目录或一个 S3 协议的桶——各副本跟随它；数据源在启动时映射到方言；除了回环地址之外，服务要求 TLS 和只读 token；健康检查、指标和结构化日志不携带 SQL、参数值或表名；服务无状态，以三个或更多副本运行。

**范围变化之后它的位置**：今天这个服务既是进程入口，也是对外接口。等语义层的编写、发布和服务接口到位，它就成了它们的编译部分，模型版本操作则让位于发布快照。这些接口如何合并，是语义层设计要回答的问题。

### 6.9 升级上游

- 固定的是一个 commit。升级是一个有意为之的动作，在需要上游的某个修复或能力时进行，不按日历，这是所有者于 2026-12-07 决定的。**自内核建成以来固定点从未移动，升级的代价至今没有测量过**：第一次升级要走完下面的每一步，并为 6.10 的耦合点可能暴露的问题留出时间。
- 固定的 commit 应当是某个 Cube 发布标签对应的 commit。与 Cube Core 的比较使用该版本的镜像；不是发布的 commit 没有可比较的镜像。
- 步骤：
  1. 移动 submodule；重新对齐工具链、`[patch]` 段和 `Cargo.lock`。
  2. 编译适配器。接口变化在这里暴露。
  3. 重新转写基础模板和各方言的覆盖项，并逐个与数据文件比较。
  4. **逐一检查 6.10 的耦合点。**
  5. 运行 golden 用例、三项引擎检查以及与新版 Cube Core 的比较；审查每一处 SQL 差异。
  6. 再次核对 Druid 用例中声明为 `refuses` 或 `differs` 的项。如果上游已经修复了其中一项，该声明就失效；去掉它，回到 Cube 的 SQL。
- 上游目录变动频繁，它的接口也不承诺稳定。升级本身是一次变更，绝不与功能混在一起。

### 6.10 对上游的依赖，以及更宽的范围带来了什么

既然项目现在就是整个语义层，依赖 Cube 的那部分是否必须改变？

**不需要：上游怎么用、用多少都不变。语义层新增的内容没有一样落在上游身上。但自 0.4 以来，依赖在三处变宽了——升级时必须检查这些地方——另有一处变窄了。**

**未变**

| 方面 | |
| --- | --- |
| 如何引入 | 规划器以 submodule 形式引入，未改动，固定，只读；没有本地补丁 |
| 用了什么 | 只用 Rust 规划器 `cubesqlplanner`。不用 Cube 的 Node 层、访问策略或 SQL 接口 |
| 内核契约 | Cube 的模型格式和查询格式，只是收窄，没有扩展 |
| 标尺 | 固定点对应版本的 Cube Core，只用于检查；从不部署 |
| 许可 | Apache-2.0；仓库中带一份 NOTICE；没有复制任何上游文件 |

元模型与校验、变更单元、发布与快照、权限执行、实现选择、执行、执行依据、向上下文服务的投影：这些全都在内核之上，没有一样需要上游的东西。Cube 自己的对应物从未被使用。

**三处变宽**

| 位置 | 原因 | 耦合 | 升级时的检查 |
| --- | --- | --- | --- |
| 1. 本项目自有的模板 | Cube 没有 Doris 方言；它的 Druid 方言缺一些模板，还有些写错了 | 九个 Doris 模板和五个 Druid 模板不是上游的，另有两个 Druid 模板改写上游模板。规划器按名字调用它们；规划器一旦改动模板的参数，它们必须跟着改 | 模板名称与参数 |
| 2. 读取规划器输出的两处 | Druid 只支持等值连接，没有空值安全的连接 | 滚动改写通过别名 `"rolling_source"` 找到规划器的 `SELECT`。Druid 合并模板通过 `COALESCE("q_l".…` 找到合并后的键，并依赖规划器在该模板存在时选择它的 `FULL JOIN` 合并 | 这些别名和这个选择是否还在。如果不在了，SQL 会丢掉分组或不再被改写，golden 用例和 Druid 检查都会失败；不可能悄悄通过 |
| 3. 用了规划器的更多部分 | B1 已交付 | 多事实合并、`multi_stage` 时间偏移、滚动窗口与时间序列、视图、声明的粒度和近似计数都依赖规划器；0.4 只测量过 B0 | 这些项的 golden 差异 |

**一处变窄**

| 位置 | |
| --- | --- |
| Cube 契约内部没有私有约定 | 0.4 打算在 Cube 模型的 `meta` 字段里承载 Cube 没有的概念，比如时间角色和快照度量，由门面读取。现在它们属于语义层，并被投影成一个普通的 Cube 模型。内核契约可以保持为纯粹的 Cube，上游的模型格式演进时不会遇到私有扩展 |

**一个新约束**：投影必须产出合法的 Cube 模型（[引擎设计](engine-design_cn.md)，第 4 章）。业务指标和维度无论在上层如何设计，这就是它们的上限。技术指标的投影按契约原样使用：一个类型为 `number` 的度量、度量 `filters`、一个视图和 `meta`（[语义层设计](semantic-layer_cn.md)，4.3）。

**Cube 在其 Node 层做的事情，因此本项目自己做**

| 特性 | 在 Cube 中 | 在这里 |
| --- | --- | --- |
| 相对日期 | API 层 | 指标服务把它们解析为绝对日期 |
| `compareDateRange` | API 层，拆成多个查询 | 指标服务把它拆成多次编译 |
| 默认行数上限 | API 层 | 没有；指标服务可以按策略设置 |
| 访问策略、行级安全 | API 层和模型 | 语义层中的权限执行；内核接收安全过滤器，并把它们保持在顶层 |
| 预聚合匹配 | 规划器里有匹配代码；构建与存储在 Node 层和 Cube Store 里 | 未使用也未验证；随查询加速一并决定 |
| 结果缓存、查询队列 | 编排层 | 执行组件 |

**Spark**：不在范围内，所以没有第四种方言。Cube 的 Databricks 方言能否作为种子，尚未考察。

## 7 语义层与内核

0.4 中本章把工作分给外部调用方和内核。调用方的工作按设计在本项目里，在语义层。**其中大部分尚未建成**：最后一列说明现在存在什么。在其余部分建成之前，调用方就是使用客户端的任何一方：示例的后端和集成测试工具包以手工方式完成语义层的那部分工作。

| 活动 | 语义层的其余部分（设计） | 内核 | 今天已存在 |
| --- | --- | --- | --- |
| 编辑、校验、存储和发布资产 | 编写与发布；对象存储仓库是权威 | — | 元模型和两层校验，以库的形式 |
| 资产 → Cube 模型 | 发布时投影；结果必须是合法的 Cube 模型 | 加载时校验 | 投影以库的形式存在；没有任何东西把它的结果写入存储。存储里的模型是手写的 |
| 结构化查询 → Cube 查询 | 指标服务：按标识符给出定义、实现选择、可用维度、相对时段到绝对日期 | — | 没有。由调用方编写 Cube 查询 |
| 权限结论 → 行级过滤器 | 指标服务负责执行；结论来自外部服务 | 把过滤器追加为顶层条件 | 内核的部分。过滤器由调用方提供 |
| 编译 | 调用 | 完成 | 有 |
| 执行 SQL | 执行组件通过引擎适配器：绑定参数、应用会话属性、不改写 SQL | — | 有一个库 `pp-semantic-execute`，对 Presto 和 Druid 上的单条语句做到这一点。还没有任何组件用它为调用方执行：仍由调用方执行；示例和工具包演示了做法 |
| 结果处理、输出控制、执行依据 | 完成 | 提供列信息、用到的 cube 和表、fingerprint | 内核的部分 |
| 需要多个查询的特性，比如 `compareDateRange` | 拆成多次编译并合并结果 | — | 没有 |

依赖只有一个方向：语义层调用内核。面向代理的检索与上下文不在本项目范围内；它按稳定标识符提供服务。

## 8 基线验收（按实际做法）

| 层次 | 方法 | 状态 |
| --- | --- | --- |
| golden 用例 | 「模型 + 查询 → SQL」按方言存储；任何改动都需要人工审查 | 每次拉取请求 |
| 确定性 | 同一用例由若干进程各编译一次 | 每次拉取请求 |
| 与 Cube Core 比较 | 同一模型和查询交给固定点对应版本的 Cube Core；比较 SQL 和参数，并执行 Cube 的 SQL | Presto：一百个相同。Druid：与它的执行在同一次运行中，六十四个相同，三个被拒绝，二十九个不同且被引擎拒绝 |
| 容器中的真实引擎 | 现场编译的 SQL 在固定版本的 Presto、Doris 和 Druid 上运行，并与手工算出的预期结果逐行比较 | Presto 100/100，Doris 100/100，Druid 96/100 |
| 校验器 | 为每条基线约束构造一个违反它的模型 | 每一条都被拒绝，问题定位到具体字段 |
| 访问过滤器 | 一个带「or」分组的用户过滤器，加上安全过滤器 | 安全条件始终位于顶层「and」位置 |
| 调用方路径 | Java 客户端和 Python 客户端各跑通一个例子：通过服务编译，在 Presto 上执行，核对结果 | 每次相关的拉取请求 |
| 真实环境 | 在真实集群上用真实模型手工测试 | **未运行**；测试工具包和它的指南都已就绪 |

Cube Core 只在检查中运行。它没有 Doris 方言；Doris 由执行环节接受。

## 附录 A：测得的输出

本附录是内核建成之前测得的输出，保留作为记录。当前的 golden 是仓库里的测试快照。

下面的 SQL 由固定 commit 处的规划器用上游 fixtures 的默认模板生成，因此是 PostgreSQL 风格。它是在一个私有演示模型上测得的。在这个版本中，表、列和成员名都换成了中性的名字；每条语句的结构未变。

这里所用的模型命名：`sales`（销售明细，`sql_table: dw.sales_dtl`）、`refunds`（退款明细）和 `dim_store`（门店维度表）。每个事实 cube 都有一条指向 `dim_store` 的 `many_to_one` join。

**Q1. 单个 cube：求和、去重计数、过滤后的度量、比值，带过滤条件和时间范围**

```sql
SELECT "sales".channel_cd "sales__channel_cd",
       sum("sales".amount) "sales__amount",
       COUNT(DISTINCT "sales".order_no) "sales__order_count",
       sum(CASE WHEN ("sales".category_cd = 'TOY') THEN "sales".amount END) "sales__toy_amount",
       sum("sales".amount) / NULLIF(COUNT(DISTINCT "sales".order_no), 0) "sales__amount_per_order"
FROM dw.sales_dtl AS "sales"
WHERE ("sales".sold_at >= $1::timestamptz AND "sales".sold_at <= $2::timestamptz)
  AND ("sales".is_valid = $3)
  AND ("sales".channel_cd IN ($4, $5))
GROUP BY 1
ORDER BY 1 ASC
LIMIT 1001
```

参数：`2026-10-01T00:00:00.000`、`2026-10-31T23:59:59.999`、`1`、`C1`、`C2`。

**Q2. 多对一 join：来自门店表的维度，按月分组**

```sql
SELECT "dim_store".region_cd "dim_store__region_cd",
       date_trunc('month', ("sales".sold_at::timestamptz AT TIME ZONE 'UTC')) "sales__sold_at_month",
       sum("sales".amount) "sales__amount"
FROM dw.sales_dtl AS "sales"
LEFT JOIN dw.dim_store AS "dim_store" ON "sales".store_cd = "dim_store".store_cd
WHERE ("sales".sold_at >= $1::timestamptz AND "sales".sold_at <= $2::timestamptz)
  AND ("dim_store".region_cd IN ($3, $4))
GROUP BY 1, 2
ORDER BY 2 ASC
```

**Q6. 与其他顶层过滤器并列的「or」分组**

```sql
SELECT sum("sales".amount) "sales__amount"
FROM dw.sales_dtl AS "sales"
WHERE ("sales".is_valid = $1)
  AND (("sales".channel_cd = $2) OR ("sales".category_cd = $3))
```

**B1 查询的形态**（Q3 多事实、Q4 本月累计、Q5 去年同期）：

- Q3：每个事实一个公共表表达式，各自连接并聚合到共享维度；然后所有表达式的维度键用 `UNION ALL` 合并并去重成一个键集合，再把每个表达式 `LEFT JOIN` 回去，join 条件把空值视为相等。
- Q4：先生成按天的时间序列，再按范围连接（range join）到按天的聚合结果并求和。
- Q5：去年同期就是把时间列加一年后的同一个聚合结果，作为一个公共表表达式，按 Q3 合并事实的同样方式与当期合并。

三者都在子查询里包含 `UNION ALL`，或者包含时间序列的生成。0.4 据此断定 B1 在 Druid 上会受限；后来找到了 Druid 26.0 能执行的等价形式（6.2、6.3），现在三者在那里都受支持。
