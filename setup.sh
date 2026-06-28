#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
QUICK_MODE="${1:-}"

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

echo -e "${CYAN}╔══════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║   Human Memory — Agent Skill Setup            ║${NC}"
echo -e "${CYAN}╚══════════════════════════════════════════════╝${NC}"
echo ""

# ── Step 1: Install open-mem ──────────────────────────────────
echo -e "${YELLOW}[1/5] Installing open-mem (L0+L2: Capture + Episodic)...${NC}"
if command -v bun &>/dev/null; then
    bun add open-mem 2>/dev/null || npm install open-mem 2>/dev/null
else
    npm install open-mem
fi
npx open-mem --quick 2>/dev/null || true
echo -e "${GREEN}  ✓ open-mem installed${NC}"
echo ""

# ── Step 2: Verify toolchain ──────────────────────────────────
echo -e "${YELLOW}[2/5] Verifying toolchain...${NC}"
command -v node &>/dev/null && echo -e "${GREEN}  ✓ node $(node --version)${NC}" || echo -e "${YELLOW}  ⚠ node not found${NC}"
echo ""

# ── Step 3: Test memory-kg ────────────────────────────────────
echo -e "${YELLOW}[3/5] Testing memory-kg (L3a: Semantic KG)...${NC}"
if npx -y @modelcontextprotocol/server-memory --help &>/dev/null; then
    echo -e "${GREEN}  ✓ server-memory available${NC}"
else
    echo -e "${YELLOW}  ⚠ server-memory test skipped (loads on demand)${NC}"
fi
echo ""

# ── Step 4: Optional components ───────────────────────────────
echo -e "${YELLOW}[4/5] Optional components...${NC}"
if command -v codebase-memory-mcp &>/dev/null; then
    echo -e "${GREEN}  ✓ codebase-memory-mcp $(codebase-memory-mcp --version)${NC}"
else
    echo -e "  • codebase-memory-mcp (L3a+: code structure):"
    echo -e "    Install: npx codebase-memory-mcp install opencode"
fi
if command -v core-memory &>/dev/null; then
    echo -e "${GREEN}  ✓ core-memory (memory-skills) available${NC}"
else
    echo -e "  • core-memory (L3b: procedural/skills):"
    echo -e "    git clone https://github.com/danielmriley/core-memory-mcp"
    echo -e "    cd core-memory-mcp && npm install && npm run build && npm link"
fi
echo ""

# ── Step 5: Verify config ─────────────────────────────────────
echo -e "${YELLOW}[5/5] Configuration check...${NC}"
GLOBAL_CONFIG="$HOME/.config/opencode/opencode.jsonc"
if [ -f "$GLOBAL_CONFIG" ]; then
    if grep -q '"open-mem"' "$GLOBAL_CONFIG" 2>/dev/null; then
        echo -e "${GREEN}  ✓ open-mem plugin in global config${NC}"
    else
        echo -e "  ℹ Add \"open-mem\" to plugin array in $GLOBAL_CONFIG"
    fi
fi
echo ""

echo -e "${GREEN}╔══════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║   Setup Complete!                            ║${NC}"
echo -e "${GREEN}║                                             ║${NC}"
echo -e "${GREEN}║   Next: Restart OpenCode                     ║${NC}"
echo -e "${GREEN}║   Load skill: skill(name=\"human-memory\")   ║${NC}"
echo -e "${GREEN}╚══════════════════════════════════════════════╝${NC}"
