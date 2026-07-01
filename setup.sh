#!/usr/bin/env bash
# ============================================================================
# Human Memory — Setup / Uninstall Script
# Usage: bash setup.sh [--quick|--uninstall|--help]
# ============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$SCRIPT_DIR"

# ── Colors ──────────────────────────────────────────────────────────────────
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
RED='\033[0;31m'
BOLD='\033[1m'
NC='\033[0m'
PASS="${GREEN}✓${NC}"
FAIL="${RED}✗${NC}"
WARN="${YELLOW}⚠${NC}"
INFO="${CYAN}ℹ${NC}"

# ── Help ────────────────────────────────────────────────────────────────────
show_help() {
    cat <<EOF
${BOLD}Human Memory — Setup Script${NC}

${BOLD}Usage:${NC}
  bash setup.sh            Full setup (install open-mem + check components)
  bash setup.sh --quick    Quick setup (skip optional checks)
  bash setup.sh --uninstall  Remove open-mem and clean up config
  bash setup.sh --help     Show this help

${BOLD}What it does:${NC}
  1. Install/verify open-mem plugin (L0+L2 capture + episodic)
  2. Check toolchain (Node.js, npm/bun)
  3. Test memory-kg / server-memory availability (L3a)
  4. Check optional components: memory-code, memory-skills
  5. Generate project opencode.json config template
  6. Verify global OpenCode config has open-mem plugin

${BOLD}Prerequisites:${NC}
  - OpenCode v1.17+
  - Node.js 20+ / Bun 1+
EOF
    exit 0
}

# ── Log helpers ─────────────────────────────────────────────────────────────
log_pass() { echo -e "  ${PASS} $1"; }
log_fail() { echo -e "  ${FAIL} $1"; }
log_warn() { echo -e "  ${WARN} $1"; }
log_info() { echo -e "  ${INFO} $1"; }
section() { echo -e "\n${BOLD}── $1 ──${NC}"; }

# ── Check: command exists ──────────────────────────────────────────────────
cmd_exists() { command -v "$1" &>/dev/null; }

# ── Parse flags ─────────────────────────────────────────────────────────────
MODE="full"
case "${1:-}" in
    --help|-h)    show_help ;;
    --quick|-q)   MODE="quick" ;;
    --uninstall|-u) MODE="uninstall" ;;
esac

# ============================================================================
# UNINSTALL
# ============================================================================
if [ "$MODE" = "uninstall" ]; then
    echo -e "${CYAN}╔══════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║   Human Memory — Uninstall                   ║${NC}"
    echo -e "${CYAN}╚══════════════════════════════════════════════╝${NC}"

    section "Removing open-mem plugin"
    if cmd_exists npx; then
        npx open-mem --remove 2>/dev/null && log_pass "open-mem removed via CLI" || log_warn "open-mem --remove failed, may need manual cleanup"
    fi

    section "Cleaning project config"
    PROJECT_CONFIG="$REPO_ROOT/opencode.json"
    if [ -f "$PROJECT_CONFIG" ]; then
        echo -e "  ℹ  Remove memory MCP servers manually from $PROJECT_CONFIG"
        echo -e "     Look for: memory-kg, memory-skills, memory-code"
    fi

    section "Global config"
    GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
    if [ -f "$GLOBAL_CONFIG" ]; then
        echo -e "  ℹ  Remove \"open-mem\" from plugin array in:"
        echo -e "     $GLOBAL_CONFIG"
    fi

    echo -e "\n${GREEN}Uninstall complete. Manual steps noted above.${NC}"
    exit 0
fi

# ============================================================================
# SETUP
# ============================================================================
echo -e "${CYAN}╔══════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║   Human Memory — Agent Skill Setup            ║${NC}"
echo -e "${CYAN}╚══════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${INFO} Mode: ${MODE}"
echo ""

# ── Step 0: Pre-flight checks ──────────────────────────────────────────────
section "0/6  Pre-flight checks"

NODE_OK=false
NPM_OK=false
BUN_OK=false
OPENCODE_OK=false
HAS_PKG_MANAGER=false

if cmd_exists node; then
    NODE_VER=$(node --version 2>/dev/null || echo "unknown")
    NODE_MAJOR=$(echo "$NODE_VER" | sed 's/v//;s/\..*//')
    if [ "$NODE_MAJOR" -ge 20 ] 2>/dev/null; then
        log_pass "node $NODE_VER"
        NODE_OK=true
    else
        log_warn "node $NODE_VER (need 20+)"
    fi
else
    log_fail "node not found — install Node.js 20+ first"
fi

if cmd_exists npm; then
    log_pass "npm $(npm --version 2>/dev/null || true)"
    NPM_OK=true
    HAS_PKG_MANAGER=true
fi

if cmd_exists bun; then
    log_pass "bun $(bun --version 2>/dev/null || true)"
    BUN_OK=true
    HAS_PKG_MANAGER=true
fi

if cmd_exists opencode; then
    OC_VER=$(opencode --version 2>/dev/null || echo "unknown")
    log_pass "opencode $OC_VER"
    OPENCODE_OK=true
else
    log_warn "opencode not found in PATH (may still work if launched elsewhere)"
fi

if [ "$HAS_PKG_MANAGER" = false ]; then
    echo -e "  ${FAIL} No package manager found — install npm or bun"
    exit 1
fi

# ── Step 1: Install open-mem ────────────────────────────────────────────────
section "1/6  Installing open-mem (L0+L2: Capture + Episodic)"

if [ "$NPM_OK" = true ]; then
    if [ -d "node_modules/open-mem" ]; then
        log_pass "open-mem already installed (node_modules/open-mem)"
    else
        echo -e "  ${INFO} Running: npm install open-mem"
        npm install open-mem 2>&1 | tail -3
        log_pass "open-mem installed"
    fi
else
    echo -e "  ${INFO} Running: bun add open-mem"
    bun add open-mem 2>&1 | tail -3
    log_pass "open-mem installed (via bun)"
fi

echo -e "  ${INFO} Running: npx open-mem --quick"
npx open-mem --quick 2>&1 | tail -5 || log_warn "open-mem init may need manual config"

# Verify
if [ -f "opencode.json" ] || [ -f ".opencode/opencode.json" ] || [ -f ".opencode/opencode.jsonc" ]; then
    log_pass "opencode config found"
else
    log_warn "No opencode.json detected — will generate one below"
fi

# ── Step 2: Test memory-kg (server-memory) ──────────────────────────────────
section "2/6  Testing memory-kg (L3a: Semantic KG — server-memory)"

if npx -y @modelcontextprotocol/server-memory --help &>/dev/null; then
    log_pass "server-memory available via npx"
else
    log_warn "server-memory test skipped (loads on-demand via MCP)"
fi

# ── Step 3: Check optional components ───────────────────────────────────────
section "3/6  Optional components"

if cmd_exists codebase-memory-mcp; then
    CB_VER=$(codebase-memory-mcp --version 2>/dev/null || echo "?")
    log_pass "codebase-memory-mcp ${CB_VER} (L3a+: code structure)"
else
    log_info "memory-code (codebase-memory-mcp) not installed"
    echo -e "       Install: npx codebase-memory-mcp install opencode"
fi

if cmd_exists core-memory; then
    log_pass "core-memory available (L3b: procedural/skills)"
else
    log_info "memory-skills (core-memory-mcp) not installed"
    echo -e "       Install:"
    echo -e "         git clone https://github.com/danielmriley/core-memory-mcp"
    echo -e "         cd core-memory-mcp && npm install && npm run build && npm link"
fi

if [ "$MODE" = "quick" ]; then
    echo -e "  ${INFO} Quick mode — skipping remaining steps"
    goto_finish=true
fi

# ── Step 4: Generate project opencode.json template ─────────────────────────
section "4/6  Project opencode.json template"

TEMPLATE_FILE="$REPO_ROOT/opencode.example.json"
if [ ! -f "$TEMPLATE_FILE" ]; then
    cat > "$TEMPLATE_FILE" <<'JSONEOF'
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
      "description": "程序记忆：可复用技能提取与管理 (requires build)"
    },
    "memory-code": {
      "type": "stdio",
      "command": "codebase-memory-mcp",
      "description": "代码结构记忆：AST 分析，函数/类/调用链/路由"
    }
  },
  "contextPaths": ["AGENTS.md", "MEMORY_ARCHITECTURE.md"]
}
JSONEOF
    log_pass "Generated opencode.example.json"
else
    log_pass "opencode.example.json already exists"
fi

# ── Step 5: Verify global OpenCode config ───────────────────────────────────
section "5/6  Global OpenCode config check"

GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
if [ -f "$GLOBAL_CONFIG" ]; then
    if grep -q '"open-mem"' "$GLOBAL_CONFIG" 2>/dev/null; then
        log_pass "open-mem plugin found in $GLOBAL_CONFIG"
    else
        log_warn 'Add "open-mem" to the plugin array in:'
        echo -e "         $GLOBAL_CONFIG"
        echo -e '         Example: "plugin": ["oh-my-openagent@latest", "open-mem"]'
    fi
else
    log_warn "No global OpenCode config at $GLOBAL_CONFIG"
    echo -e "       Create it with: mkdir -p ~/.config/opencode"
    echo -e '       Then add: "plugin": ["oh-my-openagent@latest", "open-mem"]'
fi

# ── Step 6: Create .open-mem config directory ───────────────────────────────
section "6/6  .open-mem config directory"

if [ ! -d "$REPO_ROOT/.open-mem" ]; then
    mkdir -p "$REPO_ROOT/.open-mem"
    log_pass "Created .open-mem/ directory"
else
    log_pass ".open-mem/ exists"
fi

CONFIG_TEMPLATE="$REPO_ROOT/.open-mem/config.json.example"
if [ ! -f "$CONFIG_TEMPLATE" ]; then
    cat > "$CONFIG_TEMPLATE" <<'JSONEOF'
{
  "compressionEnabled": true,
  "maxContextTokens": 4000,
  "retentionDays": 90,
  "sensitivePatterns": [
    "api[_-]?key",
    "sk-[a-zA-Z0-9]+",
    "token.*=",
    "password.*=",
    "bearer\\s+[a-zA-Z0-9_\\-\\.]+"
  ]
}
JSONEOF
    log_pass "Created .open-mem/config.json.example"
fi

# ============================================================================
# FINISH
# ============================================================================
echo ""
echo -e "${GREEN}╔══════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║   Setup Complete!                            ║${NC}"
echo -e "${GREEN}╚══════════════════════════════════════════════╝${NC}"
echo ""
echo -e "  ${BOLD}Next steps:${NC}"
echo -e "  1. Restart OpenCode"
echo -e "  2. In project: copy opencode.example.json → opencode.json and edit"
echo -e "  3. Load skill: ${CYAN}skill(name=\"human-memory\")${NC}"
echo -e "  4. Run health check: ${CYAN}bash scripts/health-check.sh${NC}"
echo ""
echo -e "  ${BOLD}Memory Protocol Quick Reference:${NC}"
echo -e "  ${CYAN}search_nodes(\"\")${NC}         → Load project knowledge"
echo -e "  ${CYAN}create_entities()${NC}   + add_observations() → Save facts"
echo -e "  ${CYAN}create_skill()${NC}       → Extract reusable pattern"
echo ""
