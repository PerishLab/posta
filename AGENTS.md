# Posta

构建于 Keel 之上的库优先邮政协议。开始工作以及交付或关闭 Issue 前，须阅读规范的 [PerishLab delivery governance](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)；该文档管辖全组织通用的 Issue、PR 与验收策略，本文件仅保留仓库级约束，不重复抄写组织策略。

## Question

如何在不引入独立二进制、运行时配置或独立散文规范的前提下，于 Keel 之上提供幂等、因果有序、事务闭环且事实不可变的库优先邮政协议？

## Responsibility

Posta 负责邮政领域词汇与事务仪式，Keel 负责通用资源机制与投影（storage、HTTP、authority、lifecycle、events 与 estate evolution），产品调用方负责声明运行时策略、监听器、凭据托管（credential custody）与部署。

### 核心词汇

- `mailbox`：稳定的本地收件实体（stable local recipient）。
- `thread`：绑定到单个 `mailbox` 的远端会话（remote conversation bound to one mailbox）。
- `letter`：不可变的投递（posted）或回复（replied）内容。
- `receipt`：将已投递 `letter` 接纳进 `thread` 的不可变凭证。
- `pending`：等待所属 `thread` 就绪的隐蔽回复（veiled reply awaiting its thread）。
- `request`：投递 `letter` 的幂等键（idempotency key for a posted letter）。
- `cause`：回复 `letter` 的幂等与因果键（idempotency and causal key for a replied letter）。

### 接口与版本边界

- `graph()` 是唯一规范的持久化模型，`Store` 是保持不变量的协议入口。
- `posta` crate 版本即已发布的 executable model schema 版本。
- 缺失通用资源机制时，暂停 Posta 侧实现，优先落地到 Keel。

## Invariants

- 凡 Keel 可强制不可变之处，已持久化的协议事实一律不可变。
- 重放（replay）仅在完整语义载荷一致时返回既有事实；同一幂等键（`request` 或 `cause`）下载荷变更必须按冲突拒绝。
- 早到回复（early reply）在其所属 `thread` 尚未知晓前保持持久化且隐蔽（durable and veiled）的 `pending` 状态；`receipt` 接纳创建 `thread` 并原子性结算挂起的 `pending` 回复。
- 每次多事实协议转换均在单个 Keel 事务内闭合。
- 未知、畸形、冲突或漂移（drifted）的状态一律拒绝。
- HTTP 仅是 Keel 对 `graph()` 的投影，不是 Posta 的创作表面；隐蔽的 `pending` 事实不暴露任何 HTTP 路由。
- 冷启动无需独立二进制或独立散文规范。
- 代码与结构法：单字命名（single word）、`block depth <= 4`、`path depth <= 3`、默认禁止注释（comments denied by default）。
- 操作约束：禁止在 `main` 分支提交；每个 checkout 须执行一次 `plumb configuration install` 投影钩子；提交须经 pre-commit `plumb guard` 校验并携带 `Plumb-Guard-Proof`（`plumb guard .`）；仅通过 `plumb land` 合入。

## Non-goals

- 运行时配置、监听器（listeners）、凭据准入（credential admission）、signed capabilities 与托管服务（hosted service）。
- 独立 Posta 二进制、独立散文协议规范或跨语言 schema。
- 将 HTTP 作为 Posta 创作表面，或为未绑定 `thread` 的 `pending` 事实暴露 HTTP 路由。
- Santi 或 Stim 依赖迁移。
- 群组成员（group membership）、附件（attachments）、编辑（edits）、表态（reactions）与联邦互通（federation）。

## Authorities

- [AGENTS.md](AGENTS.md)：仓库级宪章、领域词汇、不变量与冷启动验证契约唯一权威。
- [plumb.toml](plumb.toml) 与 [.plumb/affirmed.toml](.plumb/affirmed.toml)：仓库布局、身份声明（`[identity] ns = "posta"`）及席位确认凭据。
- [crates/posta](crates/posta)：可执行协议模型（`graph()`、`Store`、事务仪式）与场景测试集。
- [README.md](README.md)：公开介绍与冷启动库用法示例。

### Gaps

- `README.md` 末尾仍引用已并入本文件 `## Verification` 的历史路径 `docs/run/verify.md`，受只读范围约束暂未修改，后续需单独同步清理。

## Verification

冷启动闭环标准为：由库接口 `Store` 与 Keel 投影共同闭合首个邮政循环。

### 分层证据

- `L1`：模型与事务仪式的单元测试行为。
- `L2`：重开真实 SQLite estate 并驱动进程内 Keel axum Router。
- `L3`：`fmt`、`clippy`、Ectropy 与 Plumb（`plumb guard .`、`plumb doctor .`）。

### 冷启动必过行为

- 单个 `request` 在单个 `mailbox` 下暂存一封出站 `letter`。
- 完全一致的 `request` 重放返回同一 `letter`；相同 `request` 下内容变更拒绝。
- 回复可在远端 `thread` 尚未知晓前到达；完全一致的早到回复重放保持为单一持久化 `pending` 事实。
- `receipt` 接纳创建 `thread` 并原子性结算挂起的 `pending` 回复。
- 重开同一 Keel SQLite estate 后保留并可完成上述闭环。
- 完全一致的已结算回复重放返回同一 `letter`；相同 `cause` 下内容变更拒绝。
- Keel 通过进程内 Router 投影公开邮政资源；隐蔽的 `pending` 事实无 HTTP 路由。
- 仓库门禁（`plumb guard .`）全绿。

## Exit

- `L1`、`L2`（真实 SQLite 重开 + 进程内 Keel axum Router）与 `L3` 全部通过，且冷启动必过行为逐项成立。
- `plumb doctor .` 无架构环、无结构漂移，且无 `document.charter-skeleton`、`document.unstructured-whitelist`、`document.bailiwick-indexed` 或 `structure.seat-affirmed` 告警。
- 在非 `main` 分支通过 `plumb guard` 生成带 `Plumb-Guard-Proof` 的提交，并仅经 `plumb land` 合入。
