---
name: human-memory
description: "5-layer human-like memory architecture for AI agents (OpenCode). open-mem plugin for capture+episodic, memory-kg for knowledge graph, memory-skills for procedural skill extraction, memory-code for code structure intelligence. Use when working with memory systems, needing cross-session persistence, or when the project requires structured knowledge retention. Triggers: 'human memory', 'memory system', 'memory architecture', '5-layer memory', '记忆系统', 'open-mem', 'core-memory', 'server-memory', 'codebase-memory-mcp'."
---

# Human Memory — 5-Layer Memory Framework

A human-like memory architecture for AI agents. Provides episodic recall (past sessions), semantic knowledge (facts/graph), procedural skills (reusable solutions), and code structure awareness via MCP servers.

See `references/MEMORY_ARCHITECTURE.md` for the full architecture design.

## Memory Stack

| Layer | Name | Component | Access |
|-------|------|-----------|--------|
| L0+L2 | Capture + Episodic | **open-mem** (plugin) | Auto-injected context + `mem-find` / `mem-create` / `mem-history` |
| L3a | Semantic KG | **memory-kg** (MCP) | `search_nodes`, `open_nodes`, `create_entities`, `create_relations`, `read_graph`, `add_observations` |
| L3b | Procedural/Skills | **memory-skills** (MCP) | `create_skill`, `list_skills`, `get_skill`, `update_skill` |
| L3a+ | Code Structure | **memory-code** (MCP) | `search_graph`, `get_symbol`, `get_callers`, `get_callees` |

## Prerequisites

- OpenCode v1.17+
- Node.js 20+ / Bun 1+
- Plugins: `oh-my-openagent@latest` + `open-mem` in global `opencode.jsonc`
- MCP servers configured in project `opencode.json`

## Setup

```bash
# 1. Install open-mem plugin (adds to opencode.json)
npm install open-mem
npx open-mem --quick

# 2. MCP servers (in project opencode.json):
# memory-kg: npx -y @modelcontextprotocol/server-memory
# memory-skills: core-memory (requires git clone + build)
# memory-code: codebase-memory-mcp

# 3. Verify
npx -y @modelcontextprotocol/server-memory --help   # memory-kg
codebase-memory-mcp --version                        # memory-code
core-memory --version                                # memory-skills
```

### opencode.json (project config)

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
      "description": "程序记忆：可复用技能提取与管理"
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

## Memory Protocol

### Session Start (MANDATORY — run in order)

```
1. Read open-mem injected context (auto-injected into system prompt)
2. memory-kg → search_nodes("")           # Get project entity overview
3. memory-code → search_graph("")         # If working with code
```

### During Work

```
# Save facts and decisions:
memory-kg → create_entities() + add_observations()
if has_relation_to_existing:
    memory-kg → create_relations()

# Extract reusable patterns (3+ steps, non-trivial):
memory-skills → create_skill(confidence=0.7)

# Before reading unfamiliar code:
memory-code → search_graph(module_name)   # Get structure overview
```

### Session End

```
1. memory-kg → Store current task state as entities/observations
2. memory-skills → If novel solution found: create_skill()
3. DO NOT delete anything unless explicitly told
```

### Recovery (next session)

```
1. open-mem → Auto-injected context from last session
2. memory-kg → search_nodes() for project entities
3. memory-code → search_graph() for code context
```

## Important Rules

- **DO NOT** call `mem-remove` / `delete_entities` unless the user asks
- **PREFER** `search_nodes` over `read_graph` for large graphs (paginated)
- **DO** store atomic observations — one fact per `add_observations` entry
- **DO** use `create_relations` to connect related entities
- **DO NOT** store secrets, API keys, passwords (open-mem auto-redacts)

## Tool Dependency

```
memory-kg (server-memory)    → runs via npx, no setup needed
memory-skills (core-memory)  → needs git clone + npm install + npm build
memory-code (codebase-memory-mcp) → downloads prebuilt binary
```

## Quick Reference

```
┌──────────────────────┬──────────────────────────────┬──────────────┐
│ You want to...       │ Call this                    │ Via          │
├──────────────────────┼──────────────────────────────┼──────────────┤
│ Save a fact          │ create_entities +            │ memory-kg    │
│                      │ add_observations             │              │
│ Connect two entities │ create_relations             │ memory-kg    │
│ Search memory        │ search_nodes(query)          │ memory-kg    │
│ Review last session  │ open-mem auto-inject         │ built-in     │
│ Find past sessions   │ mem-find(query)              │ open-mem     │
│ Extract a skill      │ create_skill()               │ memory-skills│
│ Browse skills        │ list_skills(keyword)         │ memory-skills│
│ Get code structure   │ search_graph(symbol)         │ memory-code  │
│ Find callers         │ get_callers(function)        │ memory-code  │
└──────────────────────┴──────────────────────────────┴──────────────┘
```
