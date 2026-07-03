# Human Memory v0.4 — 你的 AI 从此拥有长期记忆

**装一次，永远记得。无需唤醒，自然使用。**

每次打开新会话，AI 都像失忆了一样从头开始。human-memory 给它装上长期记忆——知识、偏好、技能、上下文，跨会话自动延续。

---

## 30 秒快速体验

装好之后，你什么都不用做。记忆自动工作：

```
你：帮我看看上次那个支付超时的问题修好了没
  AI → 自动从记忆中找到上次的会话摘要和相关实体
  AI：上次（7月2日）修复了 payment-service 的超时问题，
      把 timeout 移到了配置文件中。目前状态正常。

你：对了，记得我喜欢用 2-space 缩进
  AI → 自动保存到你的用户偏好（跨项目永久记住）
  AI：已记住，之后所有项目都会用 2-space 缩进。
```

**全程你不需要调用任何记忆函数。记忆自动发生。**

---

## 记忆系统（自动运行）

| 层次 | 功能 | 运行方式 |
|------|------|---------|
| L0+L2 | 捕获 + 情景记忆 | 插件自动注入，无需操作 |
| L3a | 知识图谱（实体/事实） | AI 自动提取和保存 |
| L3b | 技能/模式 | AI 自动保存和复用 |
| L4 | 元记忆（冲突检测/合并） | AI 自动扫描和维护 |

三层存储：
- **用户画像**（`scope=user`）→ 跨项目的个人偏好、风格、习惯
- **项目知识**（`scope=project`）→ 当前项目的实体、事实、技能
- **会话摘要** → 每次会话结束时自动保存，下次自动恢复

---

## 安装

### 前置依赖

| 依赖 | 版本 |
|------|------|
| Rust | 最新 stable |
| OpenCode | v1.17+ |
| Node.js | 20+ |

### 一键安装

```bash
bash setup.sh
```

脚本自动完成：
1. 安装 open-mem 插件（L0+L2）
2. 编译 Rust MCP 服务器（memory-unified）
3. 安装到 PATH
4. 生成配置模板

### 验证

```bash
bash scripts/health-check.sh
```

应看到全绿通过。

---

## 怎么用？

**正常聊天就行。** 记忆在后台自动工作：

| 场景 | AI 自动做的事 |
|------|-------------|
| 新会话开始 | 自动加载之前的记忆上下文 |
| 你说到之前提过的东西 | 自动从记忆中召回相关事实 |
| 你透露了偏好或习惯 | 自动保存到用户画像 |
| 你解决了某个问题 | 自动提取为可复用的技能 |
| 会话结束 | 自动保存摘要，下次无缝续接 |

如果需要手动操作，也随时可以用：

```
→ memory-unified → save_fact(name="xxx", observations=["事实"])
→ memory-unified → recall(query="xxx")
→ memory-unified → consolidate(summary="xxx")
```

完整工具列表见 `SKILL.md`。

---

## 架构

```
L4  元记忆               memory-unified (Rust)
L3a 语义知识             冲突检测/合并/诊断
L3b 程序技能             技能提取/浏览
───────────────────────────────────
L2  情景记忆             open-mem (插件自动注入)
L1  工作记忆             LLM 上下文窗口
L0  感官捕获             open-mem hooks
```

**单一 MCP 二进制，内存更低、配置更简、API 统一。**

---

## 项目结构

```
human-memory/
├── SKILL.md                    # 记忆行为定义（自动加载）
├── references/
│   └── MEMORY_ARCHITECTURE.md
├── scripts/
│   └── health-check.sh
├── mcp-server/
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs
│   │   ├── protocol.rs
│   │   └── storage.rs          # SQLite 存储 + 去重 + 冲突检测
│   └── target/release/
│       └── memory-unified      # 编译产物（~3M）
├── .open-mem/
│   └── config.json
├── setup.sh
├── opencode.example.json
└── package.json
```

## 许可证

MIT
