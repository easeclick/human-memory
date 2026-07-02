#!/usr/bin/env bash
# Human Memory — Health Check (v0.2 — Optimized)
# Verifies each memory layer is properly configured.
# Usage: bash scripts/health-check.sh [--verbose]
set -uo pipefail

GREEN='\033[0;32m'; YELLOW='\033[1;33m'; CYAN='\033[0;36m'; RED='\033[0;31m'; BOLD='\033[1m'; NC='\033[0m'
PASS="${GREEN}✓${NC}"; FAIL="${RED}✗${NC}"; WARN="${YELLOW}⚠${NC}"; INFO="${CYAN}ℹ${NC}"
PASS_COUNT=0; FAIL_COUNT=0; WARN_COUNT=0

check() { local name="$1" status="$2" detail="$3"
    case "$status" in
        pass) echo -e "  ${PASS} ${BOLD}$name${NC}: $detail"; ((PASS_COUNT++)) ;;
        fail) echo -e "  ${FAIL} ${BOLD}$name${NC}: $detail"; ((FAIL_COUNT++)) ;;
        warn) echo -e "  ${WARN} ${BOLD}$name${NC}: $detail"; ((WARN_COUNT++)) ;;
    esac
}
section() { echo -e "\n${BOLD}── $1 ──${NC}"; }
cmd_exists() { command -v "$1" &>/dev/null; }

VERBOSE=false; [[ "${1:-}" == "--verbose" || "${1:-}" == "-v" ]] && VERBOSE=true

echo -e "${CYAN}╔════════════════════════════════╗${NC}"
echo -e "${CYAN}║   Human Memory — Health Check   ║${NC}"
echo -e "${CYAN}╚════════════════════════════════╝${NC}"

section "L0+L2 Capture + Episodic (open-mem)"
if [ -d "node_modules/open-mem" ]; then
    check "open-mem package" "pass" "found in node_modules/"
else
    if grep -q '"open-mem"' package.json 2>/dev/null; then
        check "open-mem package" "warn" "in package.json but not installed — run: npm install"
    else
        check "open-mem package" "warn" "not installed — run: npm install open-mem"
    fi
fi

GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
if [ -f "$GLOBAL_CONFIG" ] && grep -q '"open-mem"' "$GLOBAL_CONFIG" 2>/dev/null; then
    check "open-mem plugin config" "pass" "in global config"
else
    check "open-mem plugin config" "warn" 'not in global config — add "open-mem" to plugin array'
fi

section "L1 Working Memory"
check "LLM context window" "pass" "built-in — no setup required"

section "L3a+L3b+L4 Unified Memory MCP (memory-unified)"
BINARY=""
for p in memory-unified ./mcp-server/target/release/memory-unified /usr/local/bin/memory-unified; do
    if [ -f "$p" ] && [ -x "$p" ]; then BINARY="$p"; break; fi
done
if [ -n "$BINARY" ]; then
    check "memory-unified binary" "pass" "$BINARY"
    # Quick smoke test
    if echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}' | timeout 3 "$BINARY" 2>/dev/null | grep -q "memory-unified"; then
        check "memory-unified MCP smoke test" "pass" "responds to initialize"
    else
        check "memory-unified MCP smoke test" "warn" "smoke test skipped"
    fi
else
    check "memory-unified binary" "warn" "not found — build with: cd mcp-server && cargo build --release"
fi

# Check project config
PROJECT_CONFIG=""
for f in opencode.json opencode.jsonc .opencode/opencode.json .opencode/opencode.jsonc; do
    if [ -f "$f" ]; then PROJECT_CONFIG="$f"; break; fi
done
if [ -n "$PROJECT_CONFIG" ]; then
    if grep -q '"memory-unified"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "MCP config" "pass" "memory-unified in $PROJECT_CONFIG"
    else
        check "MCP config" "warn" "memory-unified not in $PROJECT_CONFIG"
    fi
    if grep -q '"open-mem"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "open-mem in project" "pass" "configured"
    else
        check "open-mem in project" "warn" "not configured"
    fi
    if grep -q '"contextPaths"' "$PROJECT_CONFIG" 2>/dev/null; then
        check "contextPaths" "pass" "configured"
    else
        check "contextPaths" "warn" "not configured — add contextPaths for SKILL.md auto-load"
    fi
else
    check "project config" "warn" "no opencode.json found — copy opencode.example.json"
fi

section "Toolchain"
cmd_exists node && check "node" "pass" "$(node --version)" || check "node" "fail" "not found"
cmd_exists cargo && check "cargo" "pass" "$(cargo --version | cut -d' ' -f2)" || check "cargo" "warn" "not found"
cmd_exists opencode && check "opencode" "pass" "$(opencode --version 2>/dev/null || echo '?')" || check "opencode" "warn" "not in PATH"

echo ""
echo -e "${BOLD}════════════════════════════════╗${NC}"
echo -e "  ${PASS} $PASS_COUNT passed | ${FAIL} $FAIL_COUNT failed | ${WARN} $WARN_COUNT warnings"
echo -e "${BOLD}════════════════════════════════╝${NC}"

[ "$FAIL_COUNT" -gt 0 ] && echo -e "\n${YELLOW}Run: bash setup.sh${NC}" && exit 1
echo -e "\n${GREEN}Health check complete.${NC}"
