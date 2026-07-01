#!/usr/bin/env bash
# ============================================================================
# Human Memory — Health Check
# Verifies each memory layer is properly configured and accessible.
# Usage: bash scripts/health-check.sh [--verbose]
# ============================================================================
set -euo pipefail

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

PASS_COUNT=0
FAIL_COUNT=0
WARN_COUNT=0

check() {
    local name="$1"
    local status="$2"  # pass | fail | warn
    local detail="$3"
    case "$status" in
        pass) echo -e "  ${PASS} ${BOLD}$name${NC}: $detail"; PASS_COUNT=$((PASS_COUNT + 1)) ;;
        fail) echo -e "  ${FAIL} ${BOLD}$name${NC}: $detail"; FAIL_COUNT=$((FAIL_COUNT + 1)) ;;
        warn) echo -e "  ${WARN} ${BOLD}$name${NC}: $detail"; WARN_COUNT=$((WARN_COUNT + 1)) ;;
    esac
}

section() { echo -e "\n${BOLD}── $1 ──${NC}"; }
cmd_exists() { command -v "$1" &>/dev/null; }

VERBOSE=false
[[ "${1:-}" == "--verbose" || "${1:-}" == "-v" ]] && VERBOSE=true

# ============================================================================
echo -e "${CYAN}╔══════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║   Human Memory — Health Check                ║${NC}"
echo -e "${CYAN}╚══════════════════════════════════════════════╝${NC}"

# ── L0+L2: open-mem plugin ──────────────────────────────────────────────────
section "L0+L2  Capture + Episodic Memory (open-mem)"

# Check if open-mem is installed
if [ -d "node_modules/open-mem" ]; then
    check "open-mem package" "pass" "found in node_modules/"
elif cmd_exists npx && npx open-mem --version &>/dev/null 2>&1; then
    check "open-mem package" "pass" "available via npx"
else
    check "open-mem package" "fail" "not installed — run: npm install open-mem"
fi

# Check global opencode config
GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
if [ -f "$GLOBAL_CONFIG" ] && grep -q '"open-mem"' "$GLOBAL_CONFIG" 2>/dev/null; then
    check "open-mem plugin config" "pass" "found in $GLOBAL_CONFIG"
else
    check "open-mem plugin config" "warn" 'not in global config — add "open-mem" to plugin array'
fi

# Check project-level opencode config
PROJECT_CONFIG=""
for f in opencode.json opencode.jsonc .opencode/opencode.json .opencode/opencode.jsonc; do
    if [ -f "$f" ]; then
        PROJECT_CONFIG="$f"
        break
    fi
done
if [ -n "$PROJECT_CONFIG" ]; then
    if grep -q '"open-mem"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "project opencode config" "pass" "open-mem plugin in $PROJECT_CONFIG"
    else
        check "project opencode config" "warn" "open-mem plugin not in $PROJECT_CONFIG"
    fi
else
    check "project opencode config" "warn" "no opencode.json found — copy opencode.example.json"
fi

# ── L1: Working Memory ──────────────────────────────────────────────────────
section "L1  Working Memory (LLM context window)"
check "LLM context window" "pass" "built-in — no setup required"

# ── L3a: Semantic KG (server-memory) ────────────────────────────────────────
section "L3a  Semantic Knowledge Graph (server-memory)"

if cmd_exists npx; then
    if npx -y @modelcontextprotocol/server-memory --help &>/dev/null 2>&1; then
        check "server-memory (memory-kg)" "pass" "available via npx"
    else
        check "server-memory (memory-kg)" "warn" "npx package exists, --help check skipped"
    fi
else
    check "server-memory (memory-kg)" "fail" "npx not found — install Node.js 20+"
fi

# Check if server-memory is configured in project opencode.json
if [ -n "$PROJECT_CONFIG" ]; then
    if grep -q '"memory-kg"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "memory-kg MCP config" "pass" "configured in $PROJECT_CONFIG"
    else
        check "memory-kg MCP config" "warn" "not configured — add memory-kg to mcpServers"
    fi
fi

# ── L3a+: Code Structure (codebase-memory-mcp) ──────────────────────────────
section "L3a+  Code Structure (codebase-memory-mcp)"

if cmd_exists codebase-memory-mcp; then
    CB_VER=$(codebase-memory-mcp --version 2>/dev/null || echo "?")
    check "codebase-memory-mcp" "pass" "installed (${CB_VER})"
else
    check "codebase-memory-mcp" "warn" "not installed — run: npx codebase-memory-mcp install opencode"
fi

if [ -n "$PROJECT_CONFIG" ]; then
    if grep -q '"memory-code"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "memory-code MCP config" "pass" "configured in $PROJECT_CONFIG"
    else
        check "memory-code MCP config" "warn" "not configured"
    fi
fi

# ── L3b: Procedural/Skills (core-memory-mcp) ────────────────────────────────
section "L3b  Procedural Memory / Skills (core-memory-mcp)"

if cmd_exists core-memory; then
    check "core-memory (memory-skills)" "pass" "available in PATH"
else
    check "core-memory (memory-skills)" "warn" "not installed — requires git clone + build"
fi

if [ -n "$PROJECT_CONFIG" ]; then
    if grep -q '"memory-skills"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "memory-skills MCP config" "pass" "configured in $PROJECT_CONFIG"
    else
        check "memory-skills MCP config" "warn" "not configured"
    fi
fi

# ── L4: Metamemory ──────────────────────────────────────────────────────────
section "L4  Metamemory"

if cmd_exists cargo; then
    check "Rust toolchain" "pass" "cargo available — can build mcp-memory-engine"
    check "mcp-memory-engine" "warn" "not yet installed (optional Rust component)"
else
    check "mcp-memory-engine" "info" "requires Rust — use core-memory-mcp reflect() as fallback"
fi

# ── Toolchain ───────────────────────────────────────────────────────────────
section "Toolchain"

cmd_exists node    && check "node" "pass" "$(node --version)" \
                   || check "node" "fail" "not found"
cmd_exists npm     && check "npm"  "pass" "$(npm --version)" \
                   || check "npm"  "warn" "not found"
cmd_exists opencode && check "opencode" "pass" "$(opencode --version 2>/dev/null || echo '?')" \
                    || check "opencode" "warn" "not in PATH (may still work)"

# ── Summary ─────────────────────────────────────────────────────────────────
echo ""
echo -e "${BOLD}═══════════════════════════════════════════${NC}"
echo -e "  ${BOLD}Results:${NC}"
echo -e "  ${PASS} ${PASS_COUNT} passed"
echo -e "  ${FAIL} ${FAIL_COUNT} failed"
echo -e "  ${WARN} ${WARN_COUNT} warnings"
echo -e "${BOLD}═══════════════════════════════════════════${NC}"

if [ "$FAIL_COUNT" -gt 0 ]; then
    echo -e "\n${YELLOW}Some checks failed. Run the setup script first:${NC}"
    echo -e "  bash setup.sh"
    echo -e "\n${YELLOW}Or refer to README.md for manual setup.${NC}"
    exit 1
fi

if [ "$WARN_COUNT" -gt 0 ]; then
    echo -e "\n${CYAN}Some optional components are missing. The core stack still works.${NC}"
fi

echo -e "\n${GREEN}Health check complete.${NC}"
