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
# Quick setup (recommended):
bash setup.sh

# Or manual:
npm install open-mem
npx open-mem --quick
npx -y @modelcontextprotocol/server-memory --help   # verify memory-kg
```

See `README.md` for detailed setup instructions.

## Memory Protocol

### Session Start (MANDATORY — run in order)

```markdown
Now entering a new session. Loading memory context...

1. Check open-mem injected context (auto-injected into system prompt)
   → Look for "Previous session observations" section

2. Restore semantic knowledge:
   memory-kg → search_nodes("")
   → If results exist, review project entities and their observations

3. If working with code:
   memory-code → search_graph("")
   → Review code structure overview from past sessions
```

**Copy-paste ready prompt for Agent:**

```markdown
I need to load memory context for this session.
1. Read the open-mem injected context from my system prompt.
2. Call memory-kg `search_nodes("")` to find any existing project knowledge.
3. If relevant, call memory-code `search_graph("")` for code structure.
Report what you found before proceeding with my request.
```

### During Work

```markdown
When you encounter a decision, discovery, or convention:

→ Save it to long-term memory:
  memory-kg → create_entities({
    name: "<thing>",
    entityType: "<type>",     # service | concept | convention | decision | preference
    observations: ["<what I learned>"]
  })
  memory-kg → create_relations({
    from: "<thing>",
    to: "<related thing>",
    relationType: "<relation>"  # depends_on | implements | contradicts | extends | ...
  })

When you solve a non-trivial problem (3+ steps):

→ Extract as reusable skill:
  memory-skills → create_skill(
    name="<pattern name>",
    confidence=0.7,
    tags=["<tag1>", "<tag2>"]
  )

Before exploring unfamiliar code:

→ Get structure overview first:
  memory-code → search_graph("<module name>")
  memory-code → get_symbol("<function/class name>")
```

**Copy-paste ready prompt for Agent:**

```markdown
During our work together:
1. If you learn something about the project structure, architecture, or my preferences,
   save it to knowledge graph via memory-kg `create_entities` + `add_observations`.
2. If you solve something non-trivial (took 3+ steps or involved debugging),
   call memory-skills `create_skill()` to save the approach for reuse.
3. Before reading unfamiliar code, call memory-code `search_graph()` first
   to check if structure info already exists.
```

### Session End

```markdown
1. Store current task state:
   memory-kg → create_entities() for what was accomplished
   memory-kg → add_observations() for key decisions made

2. If a novel solution was found:
   memory-skills → create_skill()

3. Do NOT delete any memory entities unless I explicitly ask.
```

**Copy-paste ready prompt for Agent:**

```markdown
Before this session ends:
1. Summarize what we accomplished as entities/observations in memory-kg.
2. If we found any reusable solution pattern, save it as a skill via memory-skills.
3. Do NOT delete anything.
```

### Recovery (next session)

```markdown
1. open-mem → Auto-injected context from last session
2. memory-kg → search_nodes() for project entities
3. memory-code → search_graph() for code context
```

## Complete Workflow Example

Here's what a full agent interaction looks like with all memory layers active:

```markdown
## Session: Fix payment timeout bug

### 1. Session Start — Memory Recovery
- [auto] open-mem injects: "Last session you worked on payment-service, identified a timeout issue"
- memory-kg → search_nodes("payment")
  → Found entities: payment-service (service), stripe-webhook (endpoint), timeout-config (concept)
  → Observations: "Payment service uses Stripe", "Timeout currently set to 30s"
- memory-code → search_graph("payment")
  → Found: PaymentService.process(), StripeWebhook.handle(), ConfigManager.getTimeout()

### 2. Debugging — Save Discoveries
- Found that timeout is hardcoded in PaymentService.process()
- memory-kg → create_entities({name: "hardcoded-timeout-bug", entityType: "bug"})
- memory-kg → add_observations({name: "hardcoded-timeout-bug", observations: ["Timeout hardcoded at 30s in PaymentService.process() line 142"]})

### 3. Fix — Extract Skill
- Created config-driven timeout pattern
- This is reusable! 
- memory-skills → create_skill(name="config-driven-timeout", confidence=0.8, tags=["pattern", "timeout", "config"])

### 4. Session End — Consolidate
- memory-kg → add_observations({name: "payment-service", observations: ["Timeout moved to config (March 2026)"]})
- Skill saved: config-driven-timeout (confidence: 0.8)

### 5. Next Session — Auto-Recovery
- open-mem injects: "Fixed payment timeout, extracted reusable timeout pattern"
- memory-kg → search_nodes("payment")
- memory-skills → list_skills("timeout") → finds config-driven-timeout skill
```

## Important Rules

- **DO NOT** call `mem-remove` / `delete_entities` unless the user asks
- **PREFER** `search_nodes` over `read_graph` for large graphs (paginated)
- **DO** store atomic observations — one fact per `add_observations` entry
- **DO** use `create_relations` to connect related entities
- **DO NOT** store secrets, API keys, passwords (open-mem auto-redacts)
- **DO** check memory before starting work — don't assume a blank slate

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

## Agent Prompt Templates Quick Access

| Scenario | Use this prompt |
|----------|----------------|
| Session start | "Load memory context: read open-mem injection, search_nodes(''), search_graph('')" |
| During work | "Save important findings to memory-kg as entities/observations" |
| After solving something | "Extract this as a reusable skill via memory-skills" |
| Session end | "Consolidate: save session state to memory-kg, extract skills if applicable" |
| Explore code | "Check memory-code for existing structure before reading files" |
