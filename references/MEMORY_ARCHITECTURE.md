# 类人记忆架构 · Human-Like Memory Architecture

> 为 AI Agent（OpenCode 为主）设计的五层记忆系统，模仿人类记忆的编码、存储、巩固、检索与遗忘机制。
> 基于 MCP（Model Context Protocol）插件生态实现，开箱即用。

---

## 目录

1. [人类记忆模型参考](#1-人类记忆模型参考)
2. [架构总览：五层金字塔](#2-架构总览五层金字塔)
3. [层 0：感官捕获 —— Sensory Capture](#3-层-0感官捕获--sensory-capture)
4. [层 1：工作记忆 —— Working Memory](#4-层-1工作记忆--working-memory)
5. [层 2：情景记忆 —— Episodic Memory](#5-层-2情景记忆--episodic-memory)
6. [层 3a：语义记忆 —— Semantic Memory](#6-层-3a语义记忆--semantic-memory)
7. [层 3b：程序记忆 —— Procedural Memory](#7-层-3b程序记忆--procedural-memory)
8. [层 4：元记忆 —— Metamemory](#8-层-4元记忆--metamemory)
9. [巩固循环 —— Consolidation Cycle](#9-巩固循环--consolidation-cycle)
10. [遗忘机制 —— Forgetting](#10-遗忘机制--forgetting)
11. [快速启动](#11-快速启动)
12. [Agent 记忆协议](#12-agent-记忆协议)

---

## 1. 人类记忆模型参考

```
                        ┌─────────────────────┐
                        │     感官记忆          │
                        │  Sensory Memory       │
                        │  ~ms 级, 自动过滤       │
                        └──────────┬──────────┘
                                   │ 注意 (Attention)
                                   ▼
                        ┌─────────────────────┐
                        │     工作记忆          │
                        │  Working Memory       │
                        │  ~s~min, 7±2 项容量    │
                        └──────────┬──────────┘
                                   │ 编码 + 巩固 (睡眠)
                                   ▼
        ┌─────────────────────────────────────────────┐
        │                 长时记忆                      │
        │  ┌──────────────┐  ┌──────────────────────┐  │
        │  │  外显记忆      │  │  内隐记忆              │  │
        │  │  Explicit     │  │  Implicit             │  │
        │  │  ├─ 情景(事件) │  │  ├─ 程序(技能)         │  │
        │  │  └─ 语义(事实) │  │  └─ 启动效应/条件反射   │  │
        │  └──────────────┘  └──────────────────────┘  │
        └─────────────────────────────────────────────┘
                   ↕ 提取 ↕ 再巩固 ↕ 遗忘
```

| 记忆类型 | 人脑特征 | AI 对应 |
|---------|---------|---------|
| **感官记忆** | 毫秒级缓冲，未经注意即消失 | 事件拦截/hook，原始 Tool Call 流 |
| **工作记忆** | 容量有限(7±2)，短期存活 | LLM 上下文窗口 + HotCache |
| **情景记忆** | 自传体，"昨天修复了那个 bug" | 历史会话索引，可搜索的过去 |
| **语义记忆** | 通用知识，"JWT 有三部分" | 知识图谱 + 向量数据库 |
| **程序记忆** | 技能，"如何调试内存泄漏" | Skill 文件 + 可复用工作流 |
| **元记忆** | 知道自己知道/不知道什么 | 矛盾检测 + 知识盲区 + 模式发现 |

---

## 2. 架构总览：五层金字塔

```
┌──────────────────────────────────────────────────────────────────┐
│                      元记忆 · Metamemory                         │
│          Layer 4                                                  │
│  知道自己知道什么 / 不知道什么 · 矛盾检测 · Schema 抽象            │
│  ───────────────────────────────────────────────                  │
│  mcp-memory-engine*  |  core-memory-mcp (reflect)                 │
├──────────────────────────────────────────────────────────────────┤
│           语义记忆                  │       程序记忆               │
│           Layer 3a                 │       Layer 3b              │
│  事实 · 概念 · 关系                │  技能 · 工作流 · 惯例        │
│  ─────────────────────             │  ─────────────────────       │
│  知识图谱 (KG)                     │  可复用 Skill 提取           │
│  @modelcontextprotocol/            │  core-memory-mcp             │
│  server-memory                     │  agentmemory skills          │
│  codebase-memory-mcp (代码结构)     │                              │
├──────────────────────────────────────────────────────────────────┤
│                     情景记忆 · Episodic Memory                   │
│                     Layer 2                                      │
│  历史会话 · 过去决策 · 可搜索的经历                                │
│  ─────────────────────────────────                               │
│  open-mem (压缩 observation)  |  code-session-memory (向量索引)    │
├──────────────────────────────────────────────────────────────────┤
│                     工作记忆 · Working Memory                     │
│                     Layer 1                                      │
│  当前会话上下文 · 热数据 · 最近交互                                 │
│  ─────────────────────────────────                               │
│  LLM 上下文窗口 (built-in)  |  open-mem context injection          │
│  memorymcp Tier 0 HotCache (5min LRU)                            │
├──────────────────────────────────────────────────────────────────┤
│                     感官捕获 · Sensory Capture                    │
│                     Layer 0                                      │
│  自动拦截：tool call · file edit · bash · prompt                    │
│  ─────────────────────────────────                               │
│  open-mem hooks  |  agentmemory 22 hooks  |  MCP 事件流           │
└──────────────────────────────────────────────────────────────────┘

        ↕ Consolidation (巩固) ↕         ↕ Forgetting (遗忘) ↕
        open-mem 闲时压缩                 TTL / 衰减
        long-term-memory 睡眠周期*        重要性评分
        mcp-memory-engine Schema 合成*   去重 / 归档
```

> `*` 标注的组件需要 Python 或 Rust 工具链，属于可选增强。核心栈纯 Node.js 可运行。

---

## 3. 层 0：感官捕获 —— Sensory Capture

**人脑对应**：感官记忆（ iconic / echoic memory）。毫秒级缓冲，自动过滤，未经注意即消失。

### 职责

- 拦截 Agent 的全部活动：用户 Prompt、Tool Call、文件编辑、命令执行
- 原始事件流 → 结构化 Observation
- **不做语义理解**，只做捕获 + 基础去噪

### 实现

```
        用户输入        Tool 输出        文件变更        命令结果
           │              │               │              │
           └──────────────┴───────────────┴──────────────┘
                              │
                    ┌─────────▼─────────┐
                    │   open-mem hooks   │  ← 原生 OpenCode Plugin
                    │   自动捕获一切       │
                    └─────────┬─────────┘
                              │
                    ┌─────────▼─────────┐
                    │   原始事件缓存      │
                    │   SQLite 暂存       │
                    └──────────────────┘
                              │ 闲时 AI 压缩
                              ▼
                    ┌──────────────────┐
                    │  结构化 Observation │
                    │  {type, title,     │
                    │   narrative,        │
                    │   importance}       │
                    └──────────────────┘
```

### 工具选型

| 工具 | 方式 | 优点 | 限制 |
|------|------|------|------|
| **open-mem** | 原生 OpenCode Plugin | 0 配置，自动捕获 + AI 压缩 + 上下文注入，无需额外进程 | 需要 AI provider 做压缩 |
| agentmemory | 22 hooks + MCP | 更细粒度的事件控制 | 需要额外 MCP server 进程 |

### 选型理由

**open-mem** 是 OpenCode 原生插件，只需要在 `opencode.json` 添加 `"open-mem"` 到 `plugin` 数组即可。它自动：
- 拦截每个 tool output
- 闲时调用 AI 压缩为结构化 observation（decision / bugfix / feature / refactor / discovery / change）
- 下轮会话自动注入最相关的摘要到系统提示词

> **配置参考**：`.open-mem/config.json`
> ```json
> {
>   "compressionEnabled": true,
>   "maxContextTokens": 4000,
>   "retentionDays": 90,
>   "sensitivePatterns": ["api[_-]?key", "sk-[a-zA-Z0-9]+", "token.*=", "password.*="]
> }
> ```

---

## 4. 层 1：工作记忆 —— Working Memory

**人脑对应**：短期记忆。容量有限（7±2 个组块），存活秒到分钟。是当前意识的焦点。

### 职责

- 当前会话的上下文：Agent 正在做什么、刚做了什么
- 零延迟访问（不需要查数据库）
- 自动过期（会话结束或 compaction 后清空）

### 实现

```
┌───────────────────────────────────────────────┐
│            LLM 上下文窗口 (内置)                 │
│  当前对话的消息历史 = 自然的工作记忆                │
│  自动滑动窗口 / compaction 管理容量                │
└──────────────────┬────────────────────────────┘
                   │ 互补
                   ▼
┌───────────────────────────────────────────────┐
│            open-mem Context Injection           │
│  会话启动时注入相关 observation 摘要               │
│  Token budget: maxContextTokens=4000            │
│  渐进式暴露：先给索引，Agent 按需深入               │
└───────────────────────────────────────────────┘
```

### 工具选型

| 组件 | 说明 |
|------|------|
| **LLM 上下文窗口（内置）** | 工作记忆的主要载体。不需要额外工具 |
| **open-mem context injection** | 缓存了上一轮压缩后的 observation，注入到系统提示词 |
| **memorymcp Tier 0 HotCache** | 纯内存 LRU，5min TTL。可选增强（需 Python） |

### 关键设计

工作记忆**不需要单独的存储引擎**——LLM 的上下文窗口天然就是工作记忆。open-mem 的 context injection 补充了"上一轮会话记住了什么"。关键约束：

```
Token budget 分配建议（总计 4000）：
├── 当前任务上下文: 50%
├── 相关 observation: 30%
├── 项目约定/风格: 10%
└── 用户偏好: 10%
```

---

## 5. 层 2：情景记忆 —— Episodic Memory

**人脑对应**：自传体记忆。"我昨天修复了那个 API 鉴权 bug"——带时间戳的个人经历。

### 职责

- 完整记录 Agent 的过去经历
- 支持按时间、项目、关键词检索
- 跨会话搜索："之前是怎么处理这个问题的？"

### 实现

```
会话消息
    │
    ▼
┌──────────────────────┐    ┌──────────────────────┐
│  open-mem             │    │  code-session-memory  │
│  闲时 AI 压缩          │    │  自动索引到向量库       │
│  ── observation:       │    │  ── SQLite + 向量     │
│   • decision           │    │  ── 跨工具共享         │
│   • bugfix             │    │  ── 时间范围过滤       │
│   • feature            │    │  ── source 过滤        │
│   • refactor           │    │                      │
│   • discovery          │    │                      │
│   • change             │    │                      │
└──────────┬───────────┘    └──────────┬───────────┘
           │                           │
           └──────────┬───────────────┘
                      ▼
         ┌────────────────────────┐
         │  情景检索接口            │
         │  memory.find (open-mem) │
         │  query_sessions (csm)   │
         └────────────────────────┘
```

### 工具选型

| 工具 | 方式 | 适用场景 |
|------|------|----------|
| **open-mem** `mem-find` | 混合搜索（FTS5 + vector + KG + RRF） | 通用情景回忆，自动注入 |
| **code-session-memory** `query_sessions` | 向量搜索会话 JSON | 跨工具搜索（OpenCode + Claude Code + Cursor） |

### 选型理由

open-mem 的 AI 压缩是关键创新：原始 Tool output → 结构化 observation。这对应了人脑的"记忆编码"——不是存储原始 sensory 数据，而是提取有意义的"事件"。

code-session-memory 作为补充，提供完整的原始会话搜索能力，适合"那句代码是什么来着"的场景。

---

## 6. 层 3a：语义记忆 —— Semantic Memory

**人脑对应**：通用知识。"巴黎是法国的首都"、"JWT 由三部分组成"。不依赖时间背景的事实。

### 职责

- 知识图谱（实体 - 关系 - 观察）
- 项目架构知识、技术决策、约定惯例
- 代码结构理解（AST 分析）

### 实现

```
┌────────────────────────────────────────────────────────────┐
│                   语义记忆存储层                              │
│                                                             │
│  ┌─────────────────────┐    ┌───────────────────────────┐  │
│  │ 知识图谱 (KG)        │    │ 代码结构知识               │  │
│  │ ────────────         │    │ ─────────────              │  │
│  │ Entity → Relation    │    │ tree-sitter AST 158语言     │  │
│  │       → Observation  │    │ 函数 / 类 / 调用链 / 路由   │  │
│  │                     │    │                           │  │
│  │ server-memory       │    │ codebase-memory-mcp       │  │
│  └──────────┬──────────┘    └─────────────┬─────────────┘  │
│             │                             │                │
└─────────────┼─────────────────────────────┼────────────────┘
              │                             │
              ▼                             ▼
┌─────────────────────────┐  ┌────────────────────────────┐
│  查询接口                │  │  查询接口                    │
│  search_nodes           │  │  search_graph / get_symbol  │
│  open_nodes             │  │  get_callers / get_callees  │
│  read_graph             │  │                            │
└─────────────────────────┘  └────────────────────────────┘
```

### 工具选型

| 工具 | 模型 | 安装 | 适用场景 |
|------|------|------|----------|
| **@modelcontextprotocol/server-memory** | Entity-Relation-Observation KG | `npx -y @modelcontextprotocol/server-memory` ⚡ | 通用语义记忆：项目知识、用户偏好、架构决策 |
| **codebase-memory-mcp** | Tree-sitter AST + Hybrid LSP | `npx codebase-memory-mcp install opencode` | 代码结构记忆：函数定义、调用链、路由、依赖 |
| **long-term-memory*** | RL + ChromaDB + NetworkX | 需要 pip | 带强化学习策略的 GraphRAG，支持中文 |

> `*` 需要 Python/pip，属于扩展增强

### 知识图谱数据结构

```
Entity:
  name: "payment-service"        # 唯一标识
  entityType: "service"          # person | organization | service | concept | ...
  observations: [                # 原子观察
    "Handles Stripe webhooks",
    "Deployed on k8s cluster beta",
    "Rate limit: 1000 req/min"
  ]

Relation:                        # 有向关系
  from: "payment-service"
  to: "user-service"
  relationType: "depends_on"     # uses | depends_on | implements | ...

Search:
  - search_nodes("payment")      → 名称/类型/observation 全文搜索
  - open_nodes(["payment-service"]) → 节点 + 关联关系
  - read_graph()                 → 完整图
```

### 选型理由

server-memory 是 Anthropic 官方的记忆 MCP 服务器，使用标准 Entity-Relation-Observation 模型。它是生态中的"语义记忆标准"——简单、可靠、广泛兼容。

codebase-memory-mcp 填充了一个独特的生态位：代码结构理解。它不是存"事实"，而是存"代码是怎么组织的"。两个工具互补不冲突。

---

## 7. 层 3b：程序记忆 —— Procedural Memory

**人脑对应**："怎么做"——骑车、打字、调试内存泄漏。通过反复练习固化的技能。

### 职责

- 从问题解决中提取可复用的技能
- 技能带置信度评分，版本化管理
- 自动匹配当前问题到已知技能

### 实现

```
Agent 解决问题
    │
    ▼
┌─────────────────────────┐
│   core-memory-mcp        │
│   create_skill            │
│   ── problem pattern     │
│   ── approach             │
│   ── steps                │
│   ── gotchas              │
│   ── confidence (0-1)    │
│   ── tags                 │
└──────────┬──────────────┘
           │
           ▼
┌─────────────────────────┐
│   Skill 库               │
│   ┌─────────────────┐   │
│   │ debug-oauth.md  │   │  confidence: 0.9
│   │  ── 问题模式      │   │
│   │  ── 排查步骤      │   │
│   │  ── 已知坑点      │   │
│   ├─────────────────┤   │
│   │ setup-k8s.md    │   │  confidence: 0.7
│   ├─────────────────┤   │
│   │ ...             │   │
│   └─────────────────┘   │
└─────────────────────────┘
           │
           ▼ 新问题到来
┌─────────────────────────┐
│   list_skills(keyword)   │
│   get_skill(id)          │
│   → 匹配 → 复用          │
└─────────────────────────┘
```

### 工具选型

| 工具 | 技能机制 | 安装 |
|------|---------|------|
| **core-memory-mcp** | `create_skill` 自动提取；`list_skills` 搜索；版本化 + 置信度 | 需 clone 构建 |
| **agentmemory 15 skills** | 预置 15 个记忆操作 skill（recall / remember / handoff / forget 等） | `npx @agentmemory/mcp` + 插件安装 |

### 选型理由

程序记忆是大多数记忆系统忽略的部分。core-memory-mcp 的 skill 提取对应了人脑的"程序化"过程：有意识的解题 → 反复使用 → 自动化的技能。

agentmemory 的 15 个预置 skill 提供了开箱即用的记忆操作能力，两者互补。

### 技能生命周期

```
创建（solve）→ 使用（apply）→ 反馈（confidence↑↓）→ 精炼（update）→ 归档（inactive）
```

---

## 8. 层 4：元记忆 —— Metamemory

**人脑对应**："我知道我知道这个"、"我不确定"、"感觉我忘了什么"——对自身记忆状态的觉知。

### 职责

- **矛盾检测**：新旧知识冲突时告警
- **Schema 抽象**：从具体经验中提炼抽象原则
- **知识盲区识别**：追踪"检索近失"（几乎找到但没找到）
- **忆源监测**：知道某个记忆的来源

### 实现

```
┌────────────────────────────────────────────────────────────┐
│                     元记忆引擎                               │
│                                                             │
│  mcp-memory-engine (可选扩展，需 Rust toolchain)              │
│  ─────────────────────────────────                           │
│  • get_contradictions()    → 冲突 insight 列表               │
│  • resolve_contradiction() → 选择保留版本                     │
│  • generate_schemas()      → 聚类 → Schema 合成 prompt       │
│  • commit_schema()         → 存储抽象原则                     │
│  • get_knowledge_gaps()    → 已知的未知                        │
│  • get_interference_hotspots() → 易混淆概念对                  │
│  • store_intention()       → 上下文触发提醒（前瞻记忆）        │
│                                                             │
│  core-memory-mcp (可用)                                      │
│  ─────────────────────                                       │
│  • reflect()              → 人格反射/模式总结                  │
│  • distill()              → 聚类关联记忆到核心记忆             │
│  • get_context()           → 会话初始化摘要                    │
└────────────────────────────────────────────────────────────┘
```

### 工具选型

| 能力 | 工具 | 可用性 |
|------|------|--------|
| 矛盾检测 | mcp-memory-engine | ⚠️ 需要 Rust |
| Schema 抽象 | mcp-memory-engine | ⚠️ 需要 Rust |
| 知识盲区 | mcp-memory-engine | ⚠️ 需要 Rust |
| 人格反射 | core-memory-mcp | ✅ 可用 |
| 记忆聚类蒸馏 | core-memory-mcp | ✅ 可用 |
| 前瞻记忆 | mcp-memory-engine | ⚠️ 需要 Rust |

### 无 Rust 时的替代方案

在没有 `cargo` 的环境中（大多数 Node.js/Bun 部署），元记忆层通过 **core-memory-mcp + server-memory 组合** 实现。以下是完整的替代方案：

#### 核心思路

用 server-memory 知识图谱存储"元知识"（关于知识的知识），用 core-memory-mcp 的 reflect/distill 实现反思和抽象。

#### L4 无 Rust 协议

在每个会话的**巩固阶段**（同 L2/L3 巩固循环），额外执行以下步骤：

```markdown
## L4 Metamemory — Rust-free Consolidation Protocol

### Step 1: Session Reflection
Call core-memory-mcp reflect() with this prompt:
  "Reflect on this session:
   - What new knowledge was learned?
   - What patterns repeated across tasks?
   - Were there any contradictions with what was previously known?
   - What was attempted but failed — what's the knowledge gap?"

### Step 2: Store Metaknowledge
Save the reflection results to server-memory as entities:
  memory-kg → create_entities({
    name: "metaknowledge-<date>",
    entityType: "metaknowledge",
    observations: [
      "Pattern: <repeated pattern>",
      "Contradiction: <if any>",
      "Knowledge gap: <what's unknown>",
      "Schema: <abstract principle learned>"
    ]
  })

### Step 3: Distill Core Memories
If core-memory-mcp available:
  core-memory-mcp distill()
  → This clusters related episodic memories into core memories
  → Result: higher-level abstractions from concrete experiences

### Step 4: Correlation Scan
Review existing metaknowledge entities:
  memory-kg → search_nodes("metaknowledge")
  → Look for cross-session patterns
  → If same pattern appears 3+ times → it's a validated principle
  → Promote to a permanent convention:
    memory-kg → create_entities({
      name: "convention:<principle-name>",
      entityType: "convention",
      observations: ["Validated across <N> sessions"]
    })
```

#### 完整示例

```markdown
## Example: L4 Consolidation in Action

### Session context
Agent has been working on 3 separate sessions on a payment microservice.

### L4 Reflection (end of session 3)
core-memory-mcp → reflect()
→ Output:
  "Pattern: Every payment bug involved timeout configuration
   Contradiction: None found
   Knowledge gap: Stripe webhook retry mechanism not yet explored
   Schema: All external service timeouts should be config-driven"

### Store to knowledge graph
memory-kg → create_entities({
  name: "metaknowledge-20260315",
  entityType: "metaknowledge",
  observations: [
    "Pattern: Payment bugs center on timeout config",
    "Schema: External service timeouts should be config-driven",
    "Knowledge gap: Stripe webhook retry behavior unknown"
  ]
})

### Cross-session correlation
memory-kg → search_nodes("metaknowledge")
→ Found 3 metaknowledge entities across sessions
→ All mention "config-driven timeouts"
→ This is a validated convention!

memory-kg → create_entities({
  name: "convention:config-driven-external-timeouts",
  entityType: "convention",
  observations: [
    "All external service timeouts MUST be config-driven",
    "Validated across 3 payment-related sessions",
    "Established: March 2026"
  ]
})

### Next session recovery
open-mem injects: "...established convention: config-driven timeouts"
memory-kg → search_nodes("convention")
→ Found: config-driven-external-timeouts convention
→ Agent starts the new session already knowing this project convention
```

#### 与完整 L4 的对比

| L4 能力 | Rust (mcp-memory-engine) | 无 Rust 替代方案 |
|---------|--------------------------|-----------------|
| 矛盾检测 | `get_contradictions()` 自动 | `reflect()` + 人工扫描 metaknowledge |
| Schema 抽象 | `generate_schemas()` 自动聚类 | `reflect()` 提示 Agent 手动抽象 |
| 知识盲区 | `get_knowledge_gaps()` 自动追踪 | `reflect()` 中显式记录 gaps |
| 前瞻记忆 | `store_intention()` 自动触发 | 用 server-memory `create_entities(entityType: "intention")` |
| 忆源监测 | `get_source_monitoring()` 自动 | `reflect()` 中手动标注来源 |
| 记忆聚类 | `force_consolidate()` | `core-memory-mcp distill()` |
| 自动性 | 完全自动 | 需要 Agent 在巩固阶段显式执行 L4 协议 |

#### 关键差异

- **有 Rust**：元记忆层是**被动感知**的——引擎自动检测矛盾、生成抽象、识别盲区
- **无 Rust**：元记忆层需要 Agent **主动执行** L4 协议——将 reflect() 作为会话巩固流程的固定步骤

**建议**：即使有 Rust 环境，L4 协议的主动反思流程也有价值——它提供了人类可读的解释，而不仅仅是引擎的内部状态。

---

## 9. 巩固循环 —— Consolidation Cycle

**人脑对应**：睡眠中的记忆巩固。海马体回放白天经历 → 提取核心 → 整合到皮层 → 突触修剪。

### AI 巩固循环

```
  Layer 0           Layer 2            Layer 3a/3b         Layer 4
原始事件流 ──▶ 结构化 Observation ──▶ 知识图谱/Skill ──▶ Schema/矛盾

open-mem          open-mem           server-memory       mcp-memory-engine
自动捕获          闲时 AI 压缩        CRUD 操作           定期一致性检查
                                  core-memory-mcp
                                  skill 提取
```

### 三个阶段

#### 阶段 1：微巩固（每次交互后）

```json
// open-mem 自动执行
{
  "trigger": "每30秒批量处理",
  "action": "原始 Tool output → 结构化 observation",
  "output": "{type, title, narrative, concepts, importance}"
}
```

#### 阶段 2：会话巩固（每次会话结束）

```json
{
  "trigger": "会话结束/idle",
  "actions": [
    "open-mem: 压缩未处理的 observation",
    "Agent (通过 memory 协议): 调用 server-memory create_entities/create_relations 存储关键决策",
    "Agent: 调用 core-memory-mcp create_skill 提取可复用技能"
  ]
}
```

#### 阶段 3：深度巩固（定时/按需）

```json
{
  "trigger": "定时或用户主动触发",
  "actions": [
    "open-mem: 清理过期 observation",
    "server-memory: 查询 → 去重 → 更新",
    "core-memory-mcp: distill() 聚类关联记忆",
    "mcp-memory-engine*: force_consolidate() + generate_schemas()",
    "Agent: 检查 contradiction → 解决"
  ]
}
```

---

## 10. 遗忘机制 —— Forgetting

**人脑对应**：艾宾浩斯遗忘曲线。不用的记忆逐渐衰减，重要的记忆通过重复强化。

### 分层遗忘策略

```
Layer 0 (感官):  原始事件 → 压缩后删除
Layer 1 (工作):  compaction 时自动清空
Layer 2 (情景):  90天保留期 → 自动过期 (open-mem retentionDays)
Layer 3a (语义):  人工管理，无自动删除。Agent 判断是否过时
Layer 3b (程序):  置信度衰减。长期不用的 skill 置信度降低
Layer 4 (元):    矛盾解决后废弃一方；Schema 更新后旧版归档
```

### 遗忘触发

| 触发 | 动作 | 工具 |
|------|------|------|
| 时间过期 | 删除超过 retentionDays 的 observation | open-mem 内置 |
| 去重 | 合并相似 observation | open-mem AI 压缩时自动 |
| 置信度衰减 | 不用的 skill 降低置信度 | core-memory-mcp 使用计数 |
| Explicit forget | Agent 调用 delete | server-memory delete_entities |

### 隐私保护

```
自动脱敏规则 (配置在 .open-mem/config.json):
  - api[_-]?key: ***
  - sk-[a-zA-Z0-9]+: ***
  - password.*=: ***
  - token.*=: ***
  - bearer\s+[a-zA-Z0-9_\-\.]+: ***
```

---

## 11. 快速启动

### 前置要求

- OpenCode v1.17+（确认版本：`opencode --version`）
- Node.js 20+ / Bun 1+
- npx（随 Node.js 自带）

### 一键安装

```bash
# 1. 安装 open-mem（自动写入 opencode.json）
npx open-mem --quick

# 2. 安装 MCP 记忆服务器
# 在 opencode.json 中添加以下配置后重启 OpenCode

# 3. 创建配置文件目录
mkdir -p .open-mem

# 4. （可选）安装 codebase-memory-mcp
npx codebase-memory-mcp install opencode

# 5. （可选）安装 core-memory-mcp（需要 git clone）
git clone https://github.com/danielmriley/core-memory-mcp
cd core-memory-mcp && npm install && npm run build && npm link
```

### 验证安装

```bash
# 检查 open-mem 是否正确加载
# 重启 OpenCode 后应看到 [open-mem] 日志

# 测试 MCP 服务器是否运行
# 在 OpenCode 中尝试调用 memory-kg 的工具（如 search_nodes）
```

---

## 12. Agent 记忆协议

> 以下协议写入 `AGENTS.md`，指导 Agent 如何正确使用记忆系统。

### 会话启动

```
1. 检查 open-mem 注入的上下文摘要
2. 从 server-memory 检索相关实体 / 关系（search_nodes）
3. 如果该项目已存在记忆，从 codebase-memory-mcp 获取代码结构概览
```

### 工作中

```
遇到决策性时刻：
  → server-memory create_entities + create_relations

发现可复用模式：
  → core-memory-mcp create_skill(confidence: 0.7)

学到用户偏好/项目约定：
  → server-memory 存储为 observation

重要上下文变化：
  → 确保关键信息已经持久化（不要只依赖工作记忆）
```

### 会话结束/compaction

```
1. 调用 server-memory 存储当前工作状态的实体关系
2. 如果有可复用的解决方案，调用 core-memory-mcp create_skill
3. 检查是否需要 consolidate（合并重复实体）
4. 注：open-mem 会自动压缩 observation，无需手动操作
```

### 恢复

```
启动时：
1. open-mem inject → 获得上一轮摘要
2. server-memory search_nodes(当前项目) → 项目知识
3. codebase-memory-mcp search_graph(当前文件) → 代码上下文
```

---

## 附录：工具选型矩阵

| 层 | 组件 | 核心栈 | 增强选项 | 待工具链 |
|----|------|--------|---------|---------|
| L0+L2 | 捕获+情景 | **open-mem** | agentmemory | — |
| L1 | 工作记忆 | **LLM 内置** | memorymcp Tier 0* | Python |
| L3a | 语义 KG | **server-memory** | long-term-memory* | Python |
| L3a | 代码结构 | **codebase-memory-mcp** | — | — |
| L3b | 程序/技能 | **core-memory-mcp** | agentmemory skills | — |
| L4 | 元记忆 | core-memory-mcp (部分) | **mcp-memory-engine*** | Rust |

> **核心栈**：仅需 Node.js/npx，`bun add open-mem` + 配置即可运行。
> **增强选项**：提供额外能力但需要更多配置。
> **待工具链**：需要 `pip` 或 `cargo`，当前环境不具备。

## 附录：数据流图（一次完整交互）

```
[用户提问] → "帮我修复这个支付超时问题"
    │
    ▼
┌─ L0: open-mem 捕获 prompt ──────────────────────────────┐
│  原始事件 → 暂存缓冲区                                     │
└──────────────────────────────────────────────────────────┘
    │
    ▼
┌─ L1: 工作记忆初始化 ──────────────────────────────────────┐
│  open-mem 注入相关 observation 摘要                        │
│  server-memory search_nodes("payment", "timeout")          │
│    → 找到之前关于 payment-service 的知识                    │
│  codebase-memory-mcp search_graph("payment")               │
│    → 找到 payment 相关函数和调用链                          │
└──────────────────────────────────────────────────────────┘
    │
    ▼
┌─ Agent 工作 ──────────────────────────────────────────────┐
│  1. 读代码 (codebase-memory-mcp 提供入口点)                │
│  2. 定位问题                                               │
│  3. 修改代码                                               │
│  4. 验证                                                   │
│                                                           │
│  过程中：                                                  │
│  ├─ open-mem 持续捕获工具输出                               │
│  ├─ 发现关键决策 → server-memory create_entities           │
│  └─ 发现可复用模式 → core-memory-mcp create_skill          │
└──────────────────────────────────────────────────────────┘
    │
    ▼
┌─ 会话结束 ────────────────────────────────────────────────┐
│  open-mem: 批量压缩未处理的 observation                     │
│  Agent: 确保关键知识已存入 server-memory                    │
│  Agent: 如有新技能 → core-memory-mcp create_skill          │
└──────────────────────────────────────────────────────────┘
    │
    ▼
┌─ 闲时/下一轮 ─────────────────────────────────────────────┐
│  open-mem: 自动注入上一轮摘要给新 session                   │
│  server-memory: 持续可查询                                 │
│  core-memory-mcp: 技能列表持续可用                          │
└──────────────────────────────────────────────────────────┘
```
