#!/usr/bin/env bash
# Human Memory — Setup / Uninstall Script (Optimized v0.2)
# Usage: bash setup.sh [--quick|--uninstall|--help]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$SCRIPT_DIR"

GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; RED='\033[0;31m'; BOLD='\033[1m'; NC='\033[0m'
PASS="${GREEN}✓${NC}"; FAIL="${RED}✗${NC}"; WARN="${YELLOW}⚠${NC}"; INFO="${CYAN}ℹ${NC}"

log_pass() { echo -e "  ${PASS} $1"; }
log_fail() { echo -e "  ${FAIL} $1"; exit 1; }
log_warn() { echo -e "  ${WARN} $1"; }
log_info() { echo -e "  ${INFO} $1"; }
section() { echo -e "\n${BOLD}── $1 ──${NC}"; }
cmd_exists() { command -v "$1" &>/dev/null; }

show_help() {
    cat <<EOF
${BOLD}Human Memory — Setup Script (v0.2 — Optimized)${NC}

${BOLD}Usage:${NC}
  bash setup.sh            Full setup
  bash setup.sh --quick    Quick setup
  bash setup.sh --uninstall  Remove and clean up
  bash setup.sh --help     Show help

${BOLD}What's new in v0.2:${NC}
  - Unified Rust MCP server (memory-unified) replaces 3 separate MCPs
  - No more git clone + build for core-memory-mcp
  - Built-in dedup + conflict detection
  - 1-step session start protocol (load_memory_context)
EOF
    exit 0
}

MODE="full"
case "${1:-}" in
    --help|-h) show_help ;;
    --quick|-q) MODE="quick" ;;
    --uninstall|-u) MODE="uninstall" ;;
esac

if [ "$MODE" = "uninstall" ]; then
    echo -e "${CYAN}╔════════════════════════════════╗${NC}"
    echo -e "${CYAN}║   Human Memory — Uninstall      ║${NC}"
    echo -e "${CYAN}╚════════════════════════════════╝${NC}"

    section "Removing open-mem"
    cmd_exists npx && npx open-mem --remove 2>/dev/null && log_pass "open-mem removed" || log_warn "Manual cleanup may be needed"

    section "Project config"
    echo "  Remove memory-unified from opencode.json mcpServers if present"
    echo "  Remove contextPaths entries if present"

    section "Global config"
    echo "  Remove \"open-mem\" from plugin array in ~/.config/opencode/opencode.jsonc"
    echo ""

    echo -e "${GREEN}Uninstall script complete. Manual steps noted above.${NC}"
    exit 0
fi

echo -e "${CYAN}╔════════════════════════════════╗${NC}"
echo -e "${CYAN}║   Human Memory — Setup v0.2     ║${NC}"
echo -e "${CYAN}╚════════════════════════════════╝${NC}"
echo -e "${INFO} Mode: ${MODE}\n"

section "0/4 Pre-flight checks"
NODE_OK=false; HAS_PKG=false

if cmd_exists node; then
    VER=$(node --version)
    MAJOR=$(echo "$VER" | sed 's/v//;s/\..*//')
    if [ "$MAJOR" -ge 20 ] 2>/dev/null; then log_pass "node $VER"; NODE_OK=true
    else log_warn "node $VER (need 20+)"; fi
else log_warn "node not found"; fi

cmd_exists npm && log_pass "npm $(npm --version)" && HAS_PKG=true
cmd_exists bun && log_pass "bun $(bun --version)" && HAS_PKG=true

if [ "$HAS_PKG" = false ]; then log_fail "No package manager found — install npm or bun"; fi

# Check Rust (for memory-unified build)
if cmd_exists cargo; then
    log_pass "cargo $(cargo --version | cut -d' ' -f2)"
else
    log_warn "cargo not found — memory-unified MCP server needs Rust to build"
    echo "  Install: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "  Then re-run this script."
    exit 1
fi

section "1/4 Installing open-mem (L0+L2: Capture + Episodic)"
if [ -d "node_modules/open-mem" ]; then
    log_pass "open-mem already installed"
else
    cmd_exists npm && npm install open-mem 2>&1 | tail -1
    log_pass "open-mem installed"
fi
npx open-mem --quick 2>&1 | tail -3 || log_warn "open-mem init may need manual config"

section "2/4 Building memory-unified MCP server (Rust)"
if [ -f "$REPO_ROOT/mcp-server/target/release/memory-unified" ]; then
    log_pass "memory-unified binary already exists"
else
    echo "  Building (this takes ~2 min the first time)..."
    (cd "$REPO_ROOT/mcp-server" && cargo build --release 2>&1) || log_fail "Build failed"
    log_pass "memory-unified built successfully"
fi

# Install to PATH
INSTALL_DIR="/usr/local/bin"
if [ -w "$INSTALL_DIR" ]; then
    cp "$REPO_ROOT/mcp-server/target/release/memory-unified" "$INSTALL_DIR/memory-unified"
    log_pass "memory-unified installed to $INSTALL_DIR/memory-unified"
else
    log_warn "Cannot write to $INSTALL_DIR — install manually:"
    echo "  sudo cp mcp-server/target/release/memory-unified /usr/local/bin/"
fi

section "3/4 Project config template"
TEMPLATE="$REPO_ROOT/opencode.example.json"
if [ -f "$TEMPLATE" ]; then
    log_pass "opencode.example.json ready"
    echo "  Copy to project: cp opencode.example.json <your-project>/opencode.json"
fi

section "4/4 Global OpenCode config check"
GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
if [ -f "$GLOBAL_CONFIG" ]; then
    if grep -q '"open-mem"' "$GLOBAL_CONFIG" 2>/dev/null; then
        log_pass "open-mem plugin found in $GLOBAL_CONFIG"
    else
        log_warn 'Add "open-mem" to plugin array in:'
        echo "         $GLOBAL_CONFIG"
        echo '         "plugin": ["oh-my-openagent@latest", "open-mem"]'
    fi
else
    log_warn "No global config at $GLOBAL_CONFIG"
    echo "  mkdir -p ~/.config/opencode"
    echo '  Create opencode.jsonc with "plugin": ["oh-my-openagent@latest", "open-mem"]'
fi

# .open-mem config
mkdir -p "$REPO_ROOT/.open-mem"
if [ ! -f "$REPO_ROOT/.open-mem/config.json" ]; then
    cat > "$REPO_ROOT/.open-mem/config.json" <<'EOF'
{
  "compressionEnabled": true,
  "maxContextTokens": 4000,
  "retentionDays": 90,
  "sensitivePatterns": [
    "api[_-]?key", "sk-[a-zA-Z0-9]+",
    "token.*=", "password.*=",
    "bearer\\s+[a-zA-Z0-9_\\-\\.]+"
  ]
}
EOF
    log_pass ".open-mem/config.json created"
fi

echo ""
echo -e "${GREEN}╔════════════════════════════════╗${NC}"
echo -e "${GREEN}║   Setup Complete! v0.2          ║${NC}"
echo -e "${GREEN}╚════════════════════════════════╝${NC}"
echo ""
echo -e "  ${BOLD}Next steps:${NC}"
echo "  1. Restart OpenCode"
echo "  2. Add to project opencode.json:"
echo '     { "plugin": ["open-mem"],'
echo '       "mcpServers": { "memory-unified": {'
echo '         "type": "stdio", "command": "memory-unified" } },'
echo '       "contextPaths": ["SKILL.md", "references/MEMORY_ARCHITECTURE.md"] }'
echo "  3. Load skill: skill(name=\"human-memory\")"
echo "  4. Start session: memory-unified → load_memory_context()"
echo ""
echo -e "  ${BOLD}Quick Reference:${NC}"
echo "  load_memory_context()   → 1-step session start"
echo "  save_fact()             → Save knowledge with dedup"
echo "  save_skill()            → Extract reusable pattern"
echo "  detect_conflicts()      → Find contradictions"
echo "  consolidate()           → End-of-session save"
