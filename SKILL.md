---
name: human-memory
description: "5-layer human-like memory architecture for AI agents (OpenCode). Unified MCP server (memory-unified) replaces 3 separate MCPs — knowledge graph + skills + code structure + conflict detection in one binary. Memory protocol is now 1-step instead of 3-step. Triggers: 'human memory', 'memory system', 'memory architecture', '5-layer memory', '记忆系统', 'load_memory_context'."
---

# Human Memory — 5-Layer Memory Framework (Optimized)

See `references/MEMORY_ARCHITECTURE.md` for the full architecture design.

## Memory Stack

| Layer | Name | Component | Access |
|-------|------|-----------|--------|
| L0+L2 | Capture + Episodic | **open-mem** (plugin) | Auto-injected context + `mem-find` |
| L3a | Semantic KG | **memory-unified** (MCP) | `save_fact`, `search`, `list_entities` |
| L3b | Procedural/Skills | **memory-unified** (MCP) | `save_skill`, `list_skills` |
| L3a+ | Code Structure | **memory-unified** (MCP) | Entity-based code structure tracking |
| L4 | Metamemory | **memory-unified** (MCP) | `detect_conflicts`, `merge_entities`, `consolidate` |

**Key difference from v0.1**: One MCP server replaces three (server-memory + core-memory-mcp + codebase-memory-mcp). No build dependencies. Skills stored as entities in the same database.

## Setup

```bash
# 1. Install open-mem
npm install open-mem
npx open-mem --quick

# 2. Add memory-unified MCP to opencode.json (copy opencode.example.json)
# 3. Restart OpenCode
```

See `README.md` for detailed setup.

## Memory Protocol (Simplified — 1 step instead of 3)

### Session Start

```markdown
Now entering a new session. Loading memory context...

→ memory-unified → load_memory_context()
   This single call restores:
   - Last session summary (what was done, what was left)
   - All project entities and their observations
   - All saved skills
   - Any unresolved conflicts

   No need to call search_nodes + search_graph + open-mem separately.
```

### During Work

```markdown
When you learn something:
→ memory-unified → save_fact(name="<entity>", entityType="<type>", observations=["<fact>"])

When you solve a non-trivial problem:
→ memory-unified → save_skill(name="<pattern>", confidence=0.7, tags=["<tag1>"], steps=["step1", "step2"], gotchas=["gotcha1"])

When you encounter a conflict:
→ memory-unified → detect_conflicts()
→ memory-unified → merge_entities(from="duplicate", into="canonical")
```

### Session End

```markdown
→ memory-unified → consolidate(
    sessionId="<id>",
    entitiesReviewed=["entity1", "entity2"],
    skillsReviewed=["skill1"],
    summary="What was accomplished this session"
  )
  This automatically:
  1. Saves session context for next load_memory_context()
  2. Scans for new contradictions
  3. Returns next-session recovery instructions
```

## Quick Reference

```
┌──────────────────────┬────────────────────────────────┬───────────────┐
│ You want to...       │ Call this                     │ Via           │
├──────────────────────┼────────────────────────────────┼───────────────┤
│ Start session        │ load_memory_context()          │ memory-unified │
│ Save a fact          │ save_fact(name,observations)   │ memory-unified │
│ Search memory        │ search(query)                  │ memory-unified │
│ Review last session  │ open-mem auto-inject           │ built-in      │
│ Extract a skill      │ save_skill(name,steps,...)     │ memory-unified │
│ Browse skills        │ list_skills(keyword)           │ memory-unified │
│ Find conflicts       │ detect_conflicts()             │ memory-unified │
│ Merge duplicates     │ merge_entities(from,into)      │ memory-unified │
│ End session          │ consolidate(summary,...)       │ memory-unified │
│ Get stats            │ stats()                        │ memory-unified │
└──────────────────────┴────────────────────────────────┴───────────────┘
```

## Important Rules

- **DO** call `load_memory_context()` once at session start — it's the single entry point
- **DO NOT** call tools from old separate MCPs (memory-kg, memory-skills, memory-code) — use memory-unified instead
- **DO NOT** delete entities unless asked (use `detect_conflicts` + `merge_entities` to resolve issues)
- **DO** store atomic observations — one fact per observation string
- **DO** call `consolidate()` at session end so next session can pick up where you left off
