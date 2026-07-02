# Human Memory v0.4 — AI Agent 五层类人记忆框架

为 AI Agent 提供**跨会话**的情景记忆、语义知识、程序技能和元认知能力。

## 版本演进

| 版本 | 亮点 |
|------|------|
| v0.1 | 零散 MCP，3 步协议 |
| v0.2 | memory-unified 单二进制，1 步启动，冲突检测 |
| v0.3 | retain/recall（自动记忆提取+搜索）、memory_edit（CRUD）、scope isolation（--project）|
| **v0.4** | **三层记忆架构（user profile + project + session）、scope 参数、diagnose 健康检查** |

## v0.4 新增

| 新增 | 说明 |
|------|------|
| **三层记忆** | 用户画像库 (`memory-user.db`) + 项目知识库 (`memory-{project}.db`) + 会话摘要，3 层分离 |
| **`scope` 参数** | `save_fact/retain/recall/search/list_entities` 支持 `scope="user"` / `"project"` / `"all"` |
| **`diagnose()`** | 健康检查工具，验证两个数据库是否正常 |
| **`stats()` 升级** | 返回聚合统计（user + project 合并） |
| **`load_memory_context()` 升级** | 返回用户画像 + 项目上下文 合并结果 |
| **Auto-save 工作流** | SKILL.md 内置触发词提取、周期性事实保存、作用域规范 |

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

### 工作中（v0.4 新协议）

```markdown
--- 保存用户偏好（跨项目 user profile）---
→ memory-unified → save_fact(
    name="coding-style", entityType="preference",
    observations=["Prefers 2-space indent", "Uses TypeScript strict mode"],
    scope="user"
  )

--- 批量保存项目知识 ---
→ memory-unified → retain(facts=[
    {name="api-service", entityType="service",
     observations=["Uses port 8080", "Deployed on k8s"]},
    {name="auth-module", entityType="module",
     observations=["Uses JWT", "Token expires in 1h"]}
  ])
  # scope defaults to "project"

--- 跨域搜索（user + project）---
→ memory-unified → recall(query="port", scope="all")
  → 返回用户偏好 + 项目事实合并结果

--- 记忆召回（带评分排序）---
→ memory-unified → recall(query="authentication port")
  → 返回：api-service (score: 0.8), auth-module (score: 0.6)

--- 编辑记忆 ---
→ memory-unified → edit_fact(name="api-service",
    addObservations=["Migrated to port 9090"],
    forgetObservations=["Uses port 8080"])

--- 删除记忆 ---
→ memory-unified → delete_fact(name="deprecated-service")

--- 健康检查 ---
→ memory-unified → diagnose()
  → 返回 user_db + project_db 的健康状态和统计

--- 技能提取 ---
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
| `load_memory_context` | 1 步会话启动（返回 user profile + project context） | v0.2→v0.4 |
| `save_fact` | 保存事实（支持 `scope` 参数） | v0.2→v0.4 |
| `edit_fact` | 编辑实体/观察（支持 `scope` 参数） | v0.3→v0.4 |
| `delete_fact` | 删除实体（支持 `scope` 参数） | v0.3→v0.4 |
| `retain` | 批量保存（支持 `scope` 参数） | v0.3→v0.4 |
| `recall` | 增强搜索 + 评分排名（支持 `scope` 参数） | v0.3→v0.4 |
| `search` | 统一搜索（支持 `scope` 参数） | v0.2→v0.4 |
| `list_entities` | 列出实体（支持 `scope` 参数） | v0.2→v0.4 |
| `save_skill` | 提取技能（project 作用域） | v0.2 |
| `list_skills` | 浏览技能 | v0.2 |
| `create_relation` | 关联实体 | v0.2 |
| `read_graph` | 读取关系图 | v0.2 |
| `detect_conflicts` | 冲突检测 | v0.2 |
| `merge_entities` | 合并重复 | v0.2 |
| `consolidate` | 会话固化 | v0.2 |
| **`diagnose`** | **健康检查（双库状态）** | **v0.4** |
| **`stats`** | **聚合统计（user + project）** | **v0.2→v0.4** |
| **`scope` 参数** | **user / project / all** | **v0.4** |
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
