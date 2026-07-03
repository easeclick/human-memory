---
name: human-memory
description: "Human Memory v0.5 — 你的 AI 有了长期记忆，还会自我进化。跨会话记住知识、偏好、技能和上下文，无需唤醒。自动保存、自动召回、自动会话延续、自动评估行为规则。装一次，永远记得，越用越聪明。Triggers: 'memory', 'remember', 'forget', '记忆', '记住', '上次', '之前', 'human memory', 'load_memory_context'."
---

# Human Memory — 你有记忆了，用就是了

你已经有了跨会话的长期记忆。**它会自动工作，不需要你主动调用什么。**

---

## 自动行为（你不用管的）

### 会话开始时 — 自动加载记忆
每次新会话启动时，你自动调用 `load_memory_context()`。这会恢复：
- 上次会话的摘要（做了什么、留下了什么）
- 所有项目实体和观察
- 所有已保存的技能
- 未解决的冲突

**不需要问用户"要不要加载"。默默加载就好。**

### 会话中 — 自动保存
用户跟你聊天的过程中，你自动做三件事：

1. **用户透露偏好时** → 自动 `save_fact(scope="user")`
   - 用户说"我喜欢 2-space"、"用 TypeScript strict mode"、"别用 any"
   - 立即保存到用户画像，跨项目永久有效

2. **发现可提取的知识时** → 自动 `retain(scope="project")`
   - 每 3-5 轮对话，把了解到的项目实体和事实批量保存
   - 配置文件改了？API 换了？架构决定了？→ 保存

3. **用户提到过去的事情时** → 自动 `recall()`
   - 用户说"上次那个 bug"、"之前提到的方案"、"我记得"
   - 自动从记忆中搜索相关实体，带回上下文

### 会话结束时 — 自动固化
用户表示会话结束、或长时间无对话时，自动调用 `consolidate()`：
- 保存会话摘要
- 扫描新冲突
- 下次会话自动无缝续接

---

## 激活方式

加载这个 skill 之后，记忆就激活了：

```
skill(name="human-memory")
```

之后一切自动运行。

---

## 手动操作（需要时也可以用）

有时候你需要主动查、存、改：

```
# 主动保存一个事实
save_fact(name="payment-service", entityType="service",
  observations=["超时时间改为 30s", "部署在 k8s"])
  → scope 默认 project，想跨项目用 scope="user"

# 主动搜索记忆
recall(query="payment timeout", scope="all")
  → 返回排序结果，跨项目+用户画像一起搜

# 批量保存（一次多个事实）
retain(facts=[
  {name="api-service", entityType="service", observations=["端口 8080"]},
  {name="auth-module", observations=["JWT 认证", "1h 过期"]}
])

# 编辑/删除
edit_fact(name="api-service",
  addObservations=["迁移到 9090 端口"],
  forgetObservations=["端口 8080"])
delete_fact(name="过时服务")

# 技能提取
save_skill(name="调试超时问题", confidence=0.8,
  steps=["1. 检查配置文件", "2. 追踪调用链"],
  gotchas=["改完配置要重启服务"])

# 完整性检查
detect_conflicts()    → 找矛盾
diagnose()            → 健康检查
stats()               → 查看统计

# 会话固化
consolidate(sessionId="2026-07-03-session",
  summary="修复了支付超时问题，改配置解决")
```

---

## 快速参考

| 你想... | 用这个 |
|---------|--------|
| 什么也不做，让记忆自己工作 | ✅ 默认就会 |
| 主动保存一个事实 | `save_fact(name, observations, scope?)` |
| 主动搜索 | `recall(query, scope?)` |
| 批量保存 | `retain(facts=[...], scope?)` |
| 编辑记忆 | `edit_fact(name, addObs?, forgetObs?)` |
| 删除 | `delete_fact(name, scope?)` |
| 提取技能 | `save_skill(name, steps, ...)` |
| 找矛盾 | `detect_conflicts()` |
| 合并重复 | `merge_entities(from, into)` |
| 健康检查 | `diagnose()` |
| 会话固化 | `consolidate(summary, ...)` |

---

## 自我进化

你的行为规则（这个 SKILL.md）可以根据实际使用情况**自我进化**。

### 进化机制

每次会话结束时，用 `consolidate()` 时同时自我评估：

```
# 在 consolidate 之前，先自我问三个问题：
1. 这个会话中，哪些规则真正用到了？哪些从来没触发过？
2. 用户的使用模式有没有变化？有没有新的偏好需要记住？
3. SKILL.md 里有没有过时、错误、或者可以优化的地方？

# 如果发现有价值的改进，调用 evolve()
evolve(
  changes=[{
    action: "update_section",
    section: "Auto Behaviors" | "Important Rules" | "Quick Reference",
    content: "更新后的内容"
  }],
  reason: "为什么这么改",
  mode: "suggest"  # 先建议，不要直接改
)
```

### 进化工作流

```
每 5 轮对话 → 自我评估行为规则
   ↓
发现可改进点 → evolve(mode="suggest")
   ↓
累积一定量后 → 用户确认 → evolve(mode="apply")
   ↓
SKILL.md 更新 → 下次会话自动加载新版
```

**进化原则：**
- 先 `suggest`，不要直接 `apply`——让用户决定是否采纳
- 每次 suggestion 附带原因，方便追溯
- 定期（每 5 轮对话）做一次自我评估
- 不要随意删除规则——优先增改，谨慎删减
- 查看历史用 `evolution_history()`

---

## 存储范围

| scope | 存哪里 | 什么时候用 |
|-------|--------|-----------|
| `user` | 跨项目用户画像 | 偏好、风格、习惯（永久跨项目） |
| `project`（默认） | 当前项目 | 项目知识、实体、事实 |
| `all` | 两边都搜（仅查询） | 需要全局信息时 |

**原则：用户偏好用 `user`，项目知识用 `project`，不要混。**

---

## 重要规则

- 记忆是自动的——**不要问用户"要不要保存"**
- 偏好、习惯、风格 → `scope="user"`
- 代码、配置、架构 → `scope="project"`（默认）
- 每条观察保持原子性——一个事实一条字符串
- 需要修正时用 `edit_fact`，不要先删再加
- 如果记忆系统看起来异常 → `diagnose()`

## Important Rules

- 记忆是自动的——不要问用户要不要保存
- 偏好、习惯、风格 → scope="user"
- 代码、配置、架构 → scope="project"（默认）
- 每条观察保持原子性——一个事实一条字符串
- 需要修正时用 edit_fact，不要先删再加
- 如果记忆系统看起来异常 → diagnose()
- **每 5 轮对话，自我评估一次：这些规则还适用吗？有没有需要更新的？**
