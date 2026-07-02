# Human Memory v0.2 — AI Agent 五层类人记忆框架（优化版）

为 AI Agent 提供**跨会话**的情景记忆、语义知识、程序技能和元认知能力。

## v0.2 优化亮点

| 改进 | v0.1 痛点 | v0.2 方案 |
|------|-----------|----------|
| **1 个 MCP 替代 3 个** | server-memory + core-memory-mcp + codebase-memory-mcp 三个独立进程 | **memory-unified**（Rust 单二进制，SQLite 存储） |
| **零构建依赖** | core-memory-mcp 需要 git clone + npm install + build | `cargo build --release` 一次编译即可 |
| **1 步会话启动** | 3 步协议：read open-mem + search_nodes + search_graph | **`load_memory_context()`** 一步恢复全部上下文 |
| **自动去重** | 无去重机制，同一概念可能存两份 | 名称归一化 + 自动合并 observation |
| **冲突检测** | 无矛盾检测 | **`detect_conflicts()`** 自动扫描否定/肯定矛盾 |
| **自动合并** | 无合并能力 | **`merge_entities()`** 合并重复实体 |
| **自动固化** | 手动会话收尾 | **`consolidate()`** 保存状态 + 检测冲突 |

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

### 工作中

```markdown
→ memory-unified → save_fact(name="api-service", entityType="service",
    observations=["Uses port 8080", "Deployed on k8s"])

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

| 工具 | 说明 | 替代旧组件 |
|------|------|-----------|
| `load_memory_context` | 1 步会话启动 | search_nodes + search_graph + open-mem |
| `save_fact` | 保存事实（自动去重） | create_entities + add_observations |
| `search` | 统一搜索 | search_nodes + list_skills |
| `list_entities` | 列出实体 | open_nodes + read_graph |
| `save_skill` | 提取技能 | core-memory-mcp create_skill |
| `list_skills` | 浏览技能 | core-memory-mcp list_skills |
| `create_relation` | 关联实体 | create_relations |
| `detect_conflicts` | 冲突检测 | 无（新增） |
| `merge_entities` | 合并重复 | 无（新增） |
| `consolidate` | 会话固化 | 手动 protocol |
| `stats` | 统计 | 无（新增） |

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
