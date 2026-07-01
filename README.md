# Human Memory — AI Agent 五层类人记忆框架

为 AI Agent 提供**跨会话**的情景记忆、语义知识、程序技能和代码结构感知能力。

基于 [OpenCode](https://opencode.ai) 构建，由 open-mem 插件和三个 MCP 服务器驱动。

---

## 目录

- [架构](#架构)
- [环境要求](#环境要求)
- [快速安装](#快速安装)
- [配置](#配置)
- [验证安装](#验证安装)
- [使用指南](#使用指南)
- [故障排查](#故障排查)
- [卸载](#卸载)
- [项目结构](#项目结构)
- [许可证](#许可证)

---

## 架构

```
┌──────────────────────────────────────────────────────┐
│  L4  元记忆                mcp-memory-engine* (Rust)  │
├──────────────────────────────────────────────────────┤
│  L3a 语义知识图谱           server-memory              │
│  L3b 程序技能               core-memory-mcp            │
│  L3a+ 代码结构              codebase-memory-mcp        │
├──────────────────────────────────────────────────────┤
│  L2  情景记忆               open-mem (插件)            │
├──────────────────────────────────────────────────────┤
│  L1  工作记忆               LLM 上下文窗口              │
├──────────────────────────────────────────────────────┤
│  L0  感官捕获               open-mem hooks             │
└──────────────────────────────────────────────────────┘
```

| 层 | 功能 | 组件 | 使用方式 |
|----|------|------|---------|
| **L0+L2** | 捕获历史会话 + 回忆 | open-mem 插件 | 自动上下文注入，`mem-find`，`mem-create` |
| **L3a** | 知识图谱（事实与概念） | memory-kg (MCP) | `search_nodes`，`create_entities`，`add_observations` |
| **L3b** | 可复用的技能提取 | memory-skills (MCP) | `create_skill`，`list_skills`，`get_skill` |
| **L3a+** | 代码结构智能 | memory-code (MCP) | `search_graph`，`get_callers`，`get_callees` |

---

## 环境要求

| 依赖 | 最低版本 |
|------|---------|
| OpenCode | v1.17+ |
| Node.js | 20+ (推荐 22 LTS) |
| 或 Bun | 1+ |

---

## 快速安装

### 方式 A：一键安装（推荐）

```bash
# 1. 克隆或进入项目目录
cd your-project

# 2. 运行安装脚本
bash path/to/human-memory/setup.sh
```

脚本会自动完成：安装 open-mem → 检查工具链 → 测试各组件 → 生成配置模板。

### 方式 B：手动安装

```bash
# 1. 安装 open-mem 插件
npm install open-mem
npx open-mem --quick

# 2. （可选）安装代码结构 MCP
npx codebase-memory-mcp install opencode

# 3. 重启 OpenCode
```

---

## 配置

### 全局 OpenCode 配置

编辑 `~/.config/opencode/opencode.jsonc`，在 `plugin` 数组添加 `"open-mem"`：

```jsonc
{
  "plugin": ["oh-my-openagent@latest", "open-mem"]
}
```

### 项目 opencode.json

在项目根目录创建 `opencode.json`（或参考 `opencode.example.json`）：

```json
{
  "plugin": ["open-mem"],
  "mcpServers": {
    "memory-kg": {
      "type": "stdio",
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-memory"],
      "description": "语义知识图谱 — Entity-Relation-Observation"
    },
    "memory-skills": {
      "type": "stdio",
      "command": "core-memory",
      "description": "程序记忆：可复用技能提取与管理（需编译）"
    },
    "memory-code": {
      "type": "stdio",
      "command": "codebase-memory-mcp",
      "description": "代码结构记忆：AST 分析，函数/类/调用链/路由"
    }
  },
  "contextPaths": ["AGENTS.md", "MEMORY_ARCHITECTURE.md"]
}
```

### open-mem 配置（可选）

创建 `.open-mem/config.json`：

```json
{
  "compressionEnabled": true,
  "maxContextTokens": 4000,
  "retentionDays": 90,
  "sensitivePatterns": [
    "api[_-]?key",
    "sk-[a-zA-Z0-9]+",
    "token.*=",
    "password.*="
  ]
}
```

### 安装可选 MCP 服务器

```bash
# memory-code — 代码结构（推荐）
npx codebase-memory-mcp install opencode

# memory-skills — 程序技能（需要编译）
git clone https://github.com/danielmriley/core-memory-mcp
cd core-memory-mcp && npm install && npm run build && npm link
```

---

## 验证安装

运行健康检查脚本验证各层是否正常工作：

```bash
bash scripts/health-check.sh
```

输出示例：

```
╔══════════════════════════════════════════════╗
║   Human Memory — Health Check                ║
╚══════════════════════════════════════════════╝

── L0+L2  Capture + Episodic Memory (open-mem) ──
  ✓ open-mem package: found in node_modules/
  ✓ open-mem plugin config: found in global config
  ✓ project opencode config: open-mem plugin in opencode.json

── L3a  Semantic Knowledge Graph (server-memory) ──
  ✓ server-memory (memory-kg): available via npx
  ✓ memory-kg MCP config: configured in opencode.json

── L3a+  Code Structure (codebase-memory-mcp) ──
  ⚠ codebase-memory-mcp: not installed
── ... ──

Results:
  ✓ 8 passed
  ✗ 0 failed
  ⚠ 2 warnings
```

---

## 使用指南

### 加载 Skill

在 OpenCode 中：

```
skill(name="human-memory")
```

### 会话启动协议

每次会话开始时按顺序执行：

```
1. 读取 open-mem 自动注入的上下文
2. memory-kg → search_nodes("")     # 加载项目知识
3. memory-code → search_graph("")    # 加载代码结构
```

### 工作中

```bash
# 保存学到的知识：
memory-kg → create_entities() + add_observations()
memory-kg → create_relations()     # 关联相关实体

# 提取可复用的模式：
memory-skills → create_skill(confidence=0.7)

# 探索不熟悉的代码：
memory-code → search_graph("模块名")
```

### 工具参考

| 目标 | 调用方式 | MCP 服务器 |
|------|---------|------------|
| 保存事实 | `create_entities` + `add_observations` | memory-kg |
| 关联实体 | `create_relations` | memory-kg |
| 搜索知识 | `search_nodes(查询)` | memory-kg |
| 浏览历史会话 | `mem-find(查询)` | open-mem |
| 创建技能 | `create_skill()` | memory-skills |
| 查找技能 | `list_skills(关键词)` | memory-skills |
| 探索代码 | `search_graph(符号)` | memory-code |
| 查找调用方 | `get_callers(函数)` | memory-code |

---

## 故障排查

### open-mem 没注入上下文

**原因**：全局配置中缺少 open-mem 插件声明。

**解决**：
```bash
# 检查是否已安装
ls node_modules/open-mem

# 检查全局配置
cat ~/.config/opencode/opencode.jsonc | grep open-mem

# 如果都没有，重新安装
npm install open-mem
npx open-mem --quick
```

### memory-kg MCP 不工作

**原因**：项目 `opencode.json` 缺少 memory-kg 配置。

**解决**：复制 `opencode.example.json` → `opencode.json` 并重启 OpenCode。

### codebase-memory-mcp 找不到命令

```bash
# 重新安装
npx codebase-memory-mcp install opencode
```

### core-memory（memory-skills）无法构建

```bash
# 确保已安装 build 工具链
npm install -g node-gyp

# 或者使用 Bun 尝试
git clone https://github.com/danielmriley/core-memory-mcp
cd core-memory-mcp && bun install && bun run build
```

### 健康检查脚本全部失败

```bash
# 运行 setup 修复
bash setup.sh
```

---

## 卸载

```bash
bash setup.sh --uninstall
```

脚本会：
1. 调用 `npx open-mem --remove` 清理 open-mem
2. 提示从全局配置中移除 open-mem 插件
3. 提示从项目 `opencode.json` 移除 MCP 服务器配置

---

## 项目结构

```
human-memory/
├── SKILL.md                    # 可加载的 skill 定义
├── references/
│   └── MEMORY_ARCHITECTURE.md  # 完整架构设计文档
├── scripts/
│   └── health-check.sh         # 健康检查脚本
├── .open-mem/
│   └── config.json             # open-mem 配置（按需修改）
├── package.json                # npm 包定义
├── setup.sh                    # 一键安装/卸载脚本
├── opencode.example.json       # opencode.json 配置模板
├── .gitignore
├── LICENSE                     # MIT
└── README.md                   # 本文件
```

---

## 许可证

MIT
