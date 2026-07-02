---
name: human-memory
description: "5-layer human-like memory architecture for AI agents (OpenCode). v0.3: retain/recall auto memory + memory_edit (CRUD) + scope isolation. Unified MCP server (memory-unified) replaces 3 separate MCPs — all in one binary. Triggers: 'human memory', 'memory system', 'memory architecture', '5-layer memory', '记忆系统', 'load_memory_context'."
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

**Key difference from v0.1**: One MCP server replaces three. No build dependencies.

## v0.4 — Three-Layer Memory Architecture

**Three storage scopes, two SQLite databases:**

| Scope | DB File | Purpose |
|-------|---------|---------|
| `user` | `~/.config/opencode/memory-user.db` | Cross-project user profile — preferences, style, conventions |
| `project` | `~/.config/opencode/memory-{project}.db` | Project-specific knowledge — entities, facts, skills |
| session | (in project DB) | Per-session summary via `consolidate()` |

The `scope` parameter on `save_fact`, `retain`, `recall`, `search`, and `list_entities` controls which DB is accessed:
- **`scope="user"`** — read/write user profile (cross-project)
- **`scope="project"`** — read/write project memory (default)
- **`scope="all"`** — search across both (recall, search, list_entities only)

`load_memory_context()` returns both user profile and project context merged.  
`stats()` and `diagnose()` report across both scopes.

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

### During Work (Auto Memory Extraction)

```markdown
When you learn something new:
→ memory-unified → save_fact(name="<entity>", entityType="<type>", observations=["<fact>"])

When you learn multiple things at once (batch):
→ memory-unified → retain(facts=[
    {name="<entity>", entityType="<type>", observations=["<fact>"]},
    {name="<entity2>", observations=["<fact2>"]}
  ])
  Using retain() batches saves into one call — use this when extracting
  structured knowledge from conversation.

When you need to remember something mid-session (recall):
→ memory-unified → recall(query="<search terms>", limit=10)
  Returns scored/ranked results. Searches entity names, types, AND observations.

When you need to correct or update a stored fact:
→ memory-unified → edit_fact(name="<entity>",
    newName="<rename-to>",          # optional
    entityType="<new-type>",        # optional
    addObservations=["<new obs>"],  # optional
    forgetObservations=["<bad obs>"] # optional
  )

When a fact is out of date / should be removed:
→ memory-unified → delete_fact(name="<entity>")

When you solve a non-trivial problem:
→ memory-unified → save_skill(name="<pattern>", confidence=0.7, tags=["<tag1>"], steps=["step1", "step2"], gotchas=["gotcha1"])

When you encounter a conflict:
→ memory-unified → detect_conflicts()
  - To fix: merge_entities(from="duplicate", into="canonical")
  - To correct: edit_fact(name="<entity>", forgetObservations=["<wrong obs>"])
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
┌──────────────────────────────┬──────────────────────────────────────────────────────┬───────────────┐
│ You want to...               │ Call this                                            │ Via           │
├──────────────────────────────┼──────────────────────────────────────────────────────┼───────────────┤
│ Start session                │ load_memory_context()                                │ memory-unified │
│ Save a fact                  │ save_fact(name,observations,scope?)                  │ memory-unified │
│ Batch save facts (auto)      │ retain(facts=[{name,obs},...],scope?)                │ memory-unified │
│ Recall / search memory       │ recall(query, limit, scope?) ranked results          │ memory-unified │
│ Search memory (flat)         │ search(query, scope?)                                │ memory-unified │
│ Edit a fact                  │ edit_fact(name, newName, addObs, forgetObs, scope?)  │ memory-unified │
│ Delete a fact                │ delete_fact(name, scope?)                            │ memory-unified │
│ Save user preference         │ save_fact(name,observations,scope="user")            │ memory-unified │
│ Review last session          │ open-mem auto-inject                               │ built-in      │
│ Extract a skill              │ save_skill(name,steps,...)                           │ memory-unified │
│ Browse skills                │ list_skills(keyword)                                │ memory-unified │
│ Find conflicts               │ detect_conflicts()                                  │ memory-unified │
│ Merge duplicates             │ merge_entities(from,into)                           │ memory-unified │
│ Scope-isolated project       │ --project <name> (CLI flag)                         │ memory-unified │
│ End session                  │ consolidate(summary,...)                            │ memory-unified │
│ Health check                 │ diagnose()                                           │ memory-unified │
│ Get stats (aggregated)       │ stats()                                             │ memory-unified │
└──────────────────────────────┴──────────────────────────────────────────────────────┴───────────────┘
```

### Auto-Save Workflow (v0.4)

The agent should automatically extract and persist knowledge during conversation:

1. **Trigger phrases** — When user says "记住", "别忘了", "remember", "don't forget", "save this", or reveals a preference → immediately call `retain()` or `save_fact(scope="user")` for preferences.
2. **Periodic extraction** — Every few turns, silently extract structured facts from the conversation and batch-save via `retain()`. Project knowledge → `retain(scope="project")`. User preferences → `retain(scope="user")`.
3. **Scope discipline** — Project-specific facts (codebase, config, architecture) go to `scope="project"`. Cross-project user facts (preferred tools, style guide, coding style) go to `scope="user"`.
4. **Session end** — Always call `consolidate()` so next session can pick up seamlessly. The session context lives in project scope.

## Important Rules

- **DO** call `load_memory_context()` once at session start — it's the single entry point (returns user profile + project context)
- **DO** use `retain()` for batch saves when extracting multiple facts from a single conversation turn
- **DO** use `recall()` instead of `search()` when you need relevance-ranked results
- **DO** use `edit_fact()` to correct observations — avoids losing data by re-saving
- **DO NOT** use `delete_fact()` unless you're sure the entity is no longer needed (prefer `edit_fact(forgetObservations=[])` to remove specific obs)
- **DO** store atomic observations — one fact per observation string
- **DO** call `consolidate()` at session end so next session can pick up where you left off
- **DO** use `--project <name>` when working on isolated project contexts to keep memory separate
- **DO** use `scope="user"` for preferences, style, and cross-project facts (they persist across projects)
- **DO** use `scope="project"` (default) for codebase knowledge, configs, and project-specific facts
- **DO** call `diagnose()` if the memory system seems unhealthy or for a quick health check
- **DO NOT** confuse user profile with project knowledge — keep scope discipline
