# Human Memory v0.3 — AI Agent 五层类人记忆框架

为 AI Agent 提供**跨会话**的情景记忆、语义知识、程序技能和元认知能力。

## 版本演进

| 版本 | 亮点 |
|------|------|
| v0.1 | 零散 MCP，3 步协议 |
| v0.2 | memory-unified 单二进制，1 步启动，冲突检测 |
| **v0.3** | **retain/recall（自动记忆提取+搜索）、memory_edit（CRUD）、scope isolation（--project）、observation 搜索** |

## v0.3 新增

| 新增 | 说明 |
|------|------|
| **`retain()`** | 批量保存多个事实，自动去重 — 用于 LLM 提取会话知识后批量写入 |
| **`recall()`** | 增强搜索，返回相关度评分排名 — 搜索实体名、类型、观察内容 |
| **`edit_fact()`** | 修改实体名称、类型、增删观察 — 完整 CRUD，无需删重建 |
| **`delete_fact()`** | 删除实体 |
| **`--project <name>`** | 按项目隔离记忆库（`~/.config/opencode/memory-{project}.db`） |
| **Observation 搜索** | `search` 和 `recall` 现在同时搜索实体名、类型和观察内容 |

## 架构

```
┌──────────────────────────────────────────────────┐
│  L4  元记忆         memory-unified (Rust)         │
│  L3a 语义知识        detect_conflicts/merge        │
│  L3b 程序技能        save_skill/list_skills        │
├──────────────────────────────────────────────────┤
│  L2  情景记忆        open-mem (插件)               │
├──────────────────────────────────────────────────┤
│  L1  工作记忆        LLM 上下文窗口                 │
├──────────────────────────────────────────────────┤
│  L0  感官捕获        open-mem hooks               │
└──────────────────────────────────────────────────┘
```

**单一 MCP 内存占用更低、配置更简单、API 更统一。**

## 快速安装

### 前置依赖

| 依赖 | 版本 |
|------|------|
| Rust | 最新 stable（`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`）|
| OpenCode | v1.17+ |
| Node.js | 20+ |

### 一键安装

```bash
bash setup.sh
```

脚本自动完成：
1. 安装 open-mem 插件（L0+L2）
2. 编译 Rust MCP 服务器（memory-unified）
3. 安装到 PATH
4. 生成配置模板

### 项目配置

复制 `opencode.example.json` 到项目根目录：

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

### 验证安装

```bash
bash scripts/health-check.sh
```

## 使用指南

### 加载 Skill

```
skill(name="human-memory")
```

### 会话启动（1 步）

```markdown
→ memory-unified → load_memory_context()
```

这一调用返回：
- 上一轮会话摘要
- 全部项目实体的知识图谱
- 全部已保存技能
- 未解决的冲突

### 工作中（v0.3 新协议）

```markdown
--- 批量保存（LLM 自动提取后推荐）---
→ memory-unified → retain(facts=[
    {name="api-service", entityType="service",
     observations=["Uses port 8080", "Deployed on k8s"]},
    {name="auth-module", entityType="module",
     observations=["Uses JWT", "Token expires in 1h"]}
  ])

--- 记忆召回（带评分排序）---
→ memory-unified → recall(query="authentication port")
  → 返回：api-service (score: 0.8), auth-module (score: 0.6)

--- 编辑记忆 ---
→ memory-unified → edit_fact(name="api-service",
    addObservations=["Migrated to port 9090"],
    forgetObservations=["Uses port 8080"])

--- 删除记忆 ---
→ memory-unified → delete_fact(name="deprecated-service")

--- 技能提取保持不变 ---
→ memory-unified → save_skill(name="debug-timeout", confidence=0.8,
    steps=["1. Check config","2. Trace the call chain"],
    gotchas=["Don't forget to restart after config change"])

→ memory-unified → detect_conflicts()
```

### 会话结束

```markdown
→ memory-unified → consolidate(
    sessionId="2026-07-02-session-1",
    entitiesReviewed=["api-service", "auth-module"],
    summary="Fixed payment timeout issue by moving timeout to config"
  )
```

## 工具参考

| 工具 | 说明 | 版本 |
|------|------|------|
| `load_memory_context` | 1 步会话启动 | v0.2 |
| `save_fact` | 保存事实（自动去重） | v0.2 |
| `search` | 统一搜索（含 observation） | v0.2→v0.3 |
| `list_entities` | 列出实体 | v0.2 |
| `save_skill` | 提取技能 | v0.2 |
| `list_skills` | 浏览技能 | v0.2 |
| `create_relation` | 关联实体 | v0.2 |
| `detect_conflicts` | 冲突检测 | v0.2 |
| `merge_entities` | 合并重复 | v0.2 |
| `consolidate` | 会话固化 | v0.2 |
| `stats` | 统计 | v0.2 |
| **`retain`** | **批量保存（自动去重）** | **v0.3** |
| **`recall`** | **增强搜索 + 评分排名** | **v0.3** |
| **`edit_fact`** | **编辑实体/观察（CRUD）** | **v0.3** |
| **`delete_fact`** | **删除实体** | **v0.3** |
| **`--project`** | **项目隔离（CLI）** | **v0.3** |

## 项目结构

```
human-memory/
├── SKILL.md                    # Skill 定义（自动加载 via contextPaths）
├── references/
│   └── MEMORY_ARCHITECTURE.md  # 架构设计
├── scripts/
│   └── health-check.sh         # 健康检查
├── mcp-server/
│   ├── Cargo.toml              # Rust 项目
│   ├── src/
│   │   ├── main.rs             # MCP 协议主循环
│   │   ├── protocol.rs         # 工具定义 + 实现
│   │   └── storage.rs          # SQLite 存储 + 去重 + 冲突检测
│   └── target/release/
│       └── memory-unified      # 编译产物（~2.9M）
├── .open-mem/
│   └── config.json
├── setup.sh                    # 一键安装
├── opencode.example.json       # 配置模板
├── package.json
└── README.md
```

## 许可证

MIT
