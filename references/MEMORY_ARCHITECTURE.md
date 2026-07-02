# 类人记忆架构 · Human-Like Memory Architecture (v0.2 Optimized)

> **v0.2 变更说明**：
> - 核心栈中的 server-memory、core-memory-mcp、codebase-memory-mcp 已合并为单个 **memory-unified**（Rust）MCP 服务器
> - 新增：自动去重、冲突检测、1 步会话恢复（`load_memory_context`）
> - 下方架构图标注 `[*]` 的组件在当前版本中已集成到 memory-unified
> - 增强选项（long-term-memory、mcp-memory-engine）的外部工具链依赖保持不变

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
│  memory-unified (detect_conflicts / merge_entities) [*]           │
│  mcp-memory-engine (Rust, 增强)  |  core-memory-mcp reflect       │
├──────────────────────────────────────────────────────────────────┤
│           语义记忆                  │       程序记忆               │
│           Layer 3a                 │       Layer 3b              │
│  事实 · 概念 · 关系                │  技能 · 工作流 · 惯例        │
│  ─────────────────────             │  ─────────────────────       │
│  memory-unified [*]                │  memory-unified [*]          │
│  (save_fact / search /             │  (save_skill / list_skills)   │
│   list_entities / create_relation) │                              │
│  long-term-memory (Python, 增强)    │                              │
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
├──────────────────────────────────────────────────────────────────┤
│                     感官捕获 · Sensory Capture                    │
│                     Layer 0                                      │
│  自动拦截：tool call · file edit · bash · prompt                    │
│  ─────────────────────────────────                               │
│  open-mem hooks                                                  │
└──────────────────────────────────────────────────────────────────┘

        ↕ Consolidation (巩固) ↕         ↕ Forgetting (遗忘) ↕
        open-mem 闲时压缩                 TTL / 衰减
        memory-unified consolidate()      去重 / 归档
        detect_conflicts() → merge_entities()
```

> `[*]` 在当前 v0.2 中，标记组件已集成到 **memory-unified** 单一 MCP 服务器。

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

### 选型理由

open-mem 是 OpenCode 原生插件，只需要在 `opencode.json` 添加 `"open-mem"` 到 `plugin` 数组即可。它自动：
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
┌──────────────────────┐
│  open-mem             │
│  闲时 AI 压缩          │
│  ── observation:       │
│   • decision           │
│   • bugfix             │
│   • feature            │
│   • refactor           │
│   • discovery          │
│   • change             │
└──────────┬───────────┘
           │
           ▼
┌────────────────────────┐
│  情景检索接口            │
│  memory.find (open-mem) │
└────────────────────────┘
```

### 工具选型

| 工具 | 方式 | 适用场景 |
|------|------|----------|
| **open-mem** `mem-find` | 混合搜索（FTS5 + vector + KG + RRF） | 通用情景回忆，自动注入 |

### 选型理由

open-mem 的 AI 压缩是关键创新：原始 Tool output → 结构化 observation。这对应了人脑的"记忆编码"——不是存储原始 sensory 数据，而是提取有意义的"事件"。

---

## 6. 层 3a：语义记忆 —— Semantic Memory

**人脑对应**：通用知识。"巴黎是法国的首都"、"JWT 由三部分组成"。不依赖时间背景的事实。

### 职责

- 知识图谱（实体 - 关系 - 观察）
- 项目架构知识、技术决策、约定惯例
- **自动去重**（v0.2 新增）
- **冲突检测**（v0.2 新增）

### 实现

```
┌────────────────────────────────────────────┐
│              memory-unified (Rust)          │
│                                            │
│  ┌──────────────────────────────────────┐  │
│  │  SQLite Knowledge Graph              │  │
│  │  ────────────────                    │  │
│  │  entities (name UNIQUE, entity_type) │  │
│  │  observations (entity_id, content)   │  │
│  │  relations (from, to, type)          │  │
│  │  skills (name, steps, confidence)    │  │
│  │  conflicts (a vs b, reason)          │  │
│  │  session_contexts (summary, saved)   │  │
│  └──────────────────────────────────────┘  │
│                                            │
│  工具:                                     │
│  ─────                                     │
│  save_fact (with dedup)                    │
│  search (entity + skill unified)           │
│  list_entities (with type filter)          │
│  create_relation                           │
│  read_graph                                │
│  detect_conflicts                          │
│  merge_entities                            │
└────────────────────────────────────────────┘
```

### 工具选型

| 工具 | 存储 | 安装 | 适用场景 |
|------|------|------|----------|
| **memory-unified** | SQLite | `cargo build --release`（一次） | 全部语义记忆：知识 + 技能 + 代码结构 |
| *long-term-memory* | ChromaDB + NetworkX | 需要 pip | 带强化学习策略的 GraphRAG（增强选项） |

### 知识图谱数据结构

```
Entity:
  name: "payment-service"        # 唯一标识，自动归一化去重
  entityType: "service"          # person | organization | service | concept | ...
  observations: [                # 原子观察
    "Handles Stripe webhooks",
    "Deployed on k8s cluster beta",
    "Rate limit: 1000 req/min"
  ]

Relation:
  from: "payment-service"
  to: "user-service"
  relationType: "depends_on"

Search: search("payment") → entities + skills 统一结果
```

### 选型理由

memory-unified（Rust）替代了 v0.1 中的三个独立 MCP：server-memory、core-memory-mcp、codebase-memory-mcp。优势：
- **单一进程**：更少内存、更少配置
- **统一查询**：一次 search 同时搜索实体和技能
- **内置去重**：名称归一化后自动合并 observation
- **冲突检测**：自动发现否定/肯定矛盾
- **更小的体积**：编译后 ~2.9M 静态二进制

---

## 7. 层 3b：程序记忆 —— Procedural Memory

**人脑对应**："怎么做"——骑车、打字、调试内存泄漏。通过反复练习固化的技能。

### 职责

- 从问题解决中提取可复用的技能
- 技能带置信度评分
- 自动匹配当前问题到已知技能

### 实现

```
Agent 解决问题 → memory-unified save_skill()
    │
    ▼
┌─────────────────────────┐
│  SQLite skills 表        │
│  ──────────────          │
│  name (UNIQUE)          │
│  description            │
│  steps (JSON array)     │
│  gotchas (JSON array)   │
│  confidence (0.0-1.0)   │
│  tags (JSON array)      │
└─────────────────────────┘
    │
    ▼
  下次会话 → list_skills(keyword) → 匹配 → 复用
```

### 技能生命周期

```
创建（solve）→ 使用（apply）→ 反馈（confidence↑↓）→ 精炼（update）→ 归档（inactive）
```

### v0.2 变更

v0.1 需要 core-memory-mcp（git clone + npm build）。v0.2 直接用 memory-unified 的 `save_skill` 工具，存储在同一个 SQLite 数据库中，不需要额外 MCP 进程。

---

## 8. 层 4：元记忆 —— Metamemory

**人脑对应**："我知道我知道这个"、"我不确定"、"感觉我忘了什么"——对自身记忆状态的觉知。

### 职责

- **矛盾检测**：新旧知识冲突时告警（`detect_conflicts` — v0.2 新增）
- **合并去重**：将重复实体合并（`merge_entities` — v0.2 新增）
- **Schema 抽象**：从具体经验中提炼抽象原则
- **知识盲区识别**：追踪"检索近失"

### v0.2 实现

```
memory-unified built-in:
  detect_conflicts()
    → 自动扫描所有实体的 observation
    → 检测否定/肯定矛盾（"use X" vs "don't use X"）
    → 返回未解决的冲突列表
  
  merge_entities(from, into)
    → 把 from 的所有 observation + relation 移到 into
    → 删除 from
    → 返回合并统计
  
  consolidate()
    → 保存会话上下文
    → 自动触发 conflict scan
    → 返回下轮恢复指令
```

### 无 Rust 时的替代方案

在没有 Rust 的环境中，可以用 **core-memory-mcp 的 reflect/distill** 作为元记忆的替代。
参见 v0.1 方案（SKILL.md 中的 rust-free protocol）。

---

## 9. 巩固循环 —— Consolidation Cycle

```
  Layer 0           Layer 2            Layer 3a/3b/4
原始事件流 ──▶ 结构化 Observation ──▶ 知识图谱/Skill/冲突
     │                │                     │
 open-mem          open-mem              memory-unified
 自动捕获          闲时 AI 压缩           save_fact / save_skill
                                        consolidate()
```

### 三个阶段

#### 阶段 1：微巩固（每次交互后）
open-mem 自动执行：原始 Tool output → 结构化 observation

#### 阶段 2：会话巩固（每次会话结束）
Agent 主动执行：
```markdown
→ memory-unified consolidate(sessionId, entitiesReviewed, summary)
```
自动保存会话上下文 + 扫描冲突

#### 阶段 3：深度巩固（定时/按需）
```markdown
→ memory-unified detect_conflicts()
→ memory-unified merge_entities()  # 如果发现重复
```

---

## 10. 遗忘机制 —— Forgetting

```
Layer 0 (感官):  原始事件 → 压缩后删除
Layer 1 (工作):  compaction 时自动清空
Layer 2 (情景):  90天保留期 → 自动过期 (open-mem retentionDays)
Layer 3a (语义):  人工管理，无自动删除。Agent 判断是否过时
Layer 3b (程序):  置信度衰减。长期不用的 skill 置信度降低
Layer 4 (元):    矛盾解决后废弃一方
```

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

- Rust stable（`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`）
- OpenCode v1.17+
- Node.js 20+

### 一键安装

```bash
bash setup.sh
```

### 项目配置

复制 `opencode.example.json` → `opencode.json`，确保包含：

```json
{
  "plugin": ["open-mem"],
  "mcpServers": {
    "memory-unified": {
      "type": "stdio",
      "command": "memory-unified"
    }
  },
  "contextPaths": ["SKILL.md", "references/MEMORY_ARCHITECTURE.md"]
}
```

---

## 12. Agent 记忆协议

> 以下是简化后的 v0.2 协议（1 步启动 + 1 步收尾）。

### 会话启动

```
→ memory-unified → load_memory_context()
```

### 工作中

```
学到事实：   → save_fact(name, entityType, [observations])
发现模式：   → save_skill(name, confidence, steps, tags)
检测矛盾：   → detect_conflicts()
合并重复：   → merge_entities(from, into)
```

### 会话结束

```
→ consolidate(sessionId, entitiesReviewed, summary)
```

## 附录：v0.1 → v0.2 迁移

| 旧组件 | 旧调用 | 新调用 |
|--------|--------|--------|
| server-memory | search_nodes("") | search("") |
| server-memory | create_entities + add_observations | save_fact |
| server-memory | create_relations | create_relation |
| server-memory | read_graph | read_graph |
| core-memory-mcp | create_skill | save_skill |
| core-memory-mcp | list_skills | list_skills |
| codebase-memory-mcp | search_graph | 搜索 entityType:"code" |
| 手动协议 | 3 步 session start | load_memory_context |
| 手动协议 | 会话收尾 | consolidate |

## 附录：工具选型矩阵

| 层 | 组件 | 核心栈 (v0.2) | 增强选项 | 待工具链 |
|----|------|---------------|---------|---------|
| L0+L2 | 捕获+情景 | **open-mem** | — | — |
| L1 | 工作记忆 | **LLM 内置** | — | — |
| L3a | 语义 KG | **memory-unified** | long-term-memory* | Python |
| L3b | 程序/技能 | **memory-unified** | — | — |
| L4 | 元记忆 | **memory-unified** | mcp-memory-engine* | Rust |

> **核心栈**：仅需 `bash setup.sh` 即可运行。
> **增强选项**：需要额外配置。
