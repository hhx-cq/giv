# Giv 项目结构与背景 / Giv Project Structure and Background

> 本文档介绍 Giv 项目的架构设计、技术选型和核心概念。

## 目录 / Table of Contents

1. [项目背景](#1-项目背景)
2. [核心概念](#2-核心概念)
3. [系统架构](#3-系统架构)
4. [目录结构](#4-目录结构)
5. [数据存储](#5-数据存储)
6. [技术栈](#6-技术栈)
7. [实现状态](#7-实现状态)

---

## 1. 项目背景 / Project Background

### 1.1 问题陈述 / Problem Statement

在 AI 辅助开发场景中，开发者经常需要多个 AI 会话同时处理同一项目的不同任务。传统 Git 的分支模型存在以下问题：

| 问题 | 描述 |
|------|------|
| 频繁冲突 | 多个 AI 修改同一文件导致合并冲突 |
| 隔离困难 | Git worktree 管理复杂 |
| 切换成本高 | 频繁的分支切换影响效率 |
| 缺乏可视化 | 无法直观查看多会话并发状态 |

### 1.2 解决方案 / Solution

Giv 提供了两层隔离机制：

1. **虚拟分支 (Virtual Branches)**：通过独立工作目录实现目录级隔离
2. **工作树 (Worktrees)**：通过物理目录实现完全隔离

### 1.3 目标用户 / Target Users

- AI Agent 开发者
- 需要并行处理任务的人类开发者
- 追求高效分支管理的团队

---

## 2. 核心概念 / Core Concepts

### 2.1 虚拟分支 / Virtual Branch

虚拟分支是 Giv 的核心创新，通过 CLI 参数实现文件级隔离：
- **文件级隔离**：使用 `-b/--branch` 参数指定分支，每个分支有独立的暂存区和提交历史
- **命令行参数**：通过 `giv -b <branch>` 方式操作指定分支
- **零成本创建**：自动创建分支元数据，无需手动初始化
- **多终端原生支持**：不同终端使用不同 `-b` 参数即可并发工作
- **智能合并**：支持跨分支合并，冲突发生时提供智能合并建议

### 2.2 工作树 / Worktree

工作树提供物理隔离：
- **独立目录**：每个工作树有独立的文件系统目录
- **独立存储**：每个工作树有独立的 `.giv` 数据库
- **完全隔离**：不同工作树之间完全独立
- **真实并发**：适合多终端真实并发操作

### 2.3 会话 / Session

会话是 AI Agent 的工作单元，包含 ID、描述、分支名、状态等信息。

### 2.4 快照 / Snapshot

快照是文件系统的只读状态，包含文件列表和根目录哈希。

### 2.5 对象存储 / Object Store

使用 SHA-256 作为键的内容寻址存储。

---

## 3. 系统架构 / System Architecture

### 3.1 分层架构 / Layered Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI 层                               │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐     │
│  │  init   │  │  branch  │  │  worktree │  │  commit  │     │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘     │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐     │
│  │ session │  │   merge  │  │   status  │  |  log     │     │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘     │
├─────────────────────────────────────────────────────────────┤
│                       核心引擎                               │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐  ┌─────────┐   │
│  │Repository│  │  Branch   │  │   Session  │  │  Merge  │   │
│  │ Manager  │  │  Engine   │  │  Manager   │  │  Engine │   │
│  └──────────┘  └───────────┘  └────────────┘  └─────────┘   │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐                │
│  │Snapshot  │  │  Object   │  │   GitIgnore│                │
│  │ Manager  │  │  Store    │  │   Manager  │                │
│  └──────────┘  └───────────┘  └────────────┘                │
├─────────────────────────────────────────────────────────────┤
│                       存储层                                 │
│        ┌───────────────┐      ┌─────────────────┐           │
│        │     Sled      │      │   JSON Files    │           │
│        │   (Embedded)  │      │   (Metadata)    │           │
│        └───────────────┘      └─────────────────┘           │
├─────────────────────────────────────────────────────────────┤
│                      Git 兼容层                              │
│           ┌─────────────────────────────┐                   │
│           │   git_integration/          │                   │
│           │   (Import/Export)           │                   │
│           └─────────────────────────────┘                   │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 组件职责 / Component Responsibilities

| 组件 | 职责 | 状态 |
|------|------|------|
| CLI | 解析用户命令 | ✅ |
| Repository | 仓库生命周期管理 | ✅ |
| Branch Engine | 分支创建、切换、合并 | ✅ |
| Session Manager | AI 会话管理 | ✅ |
| Worktree Manager | 工作树管理 | ✅ |
| Merge Engine | 智能合并与冲突检测 | ✅ |
| Snapshot Manager | 快照创建与管理 | ✅ |
| Object Store | 内容寻址存储 | ✅ |
| GitIgnore Manager | Gitignore 解析 | ✅ |

---

## 4. 目录结构 / Directory Structure

### 4.1 项目结构 / Project Structure

```
giv/
├── src/
│   ├── main.rs              # 入口点
│   ├── cli.rs               # CLI 参数解析 (clap)
│   ├── error.rs             # 错误处理
│   ├── gitignore.rs         # Gitignore 支持
│   ├── commands/            # 命令实现
│   │   ├── mod.rs           # 命令模块导出
│   │   ├── init.rs          # init 命令
│   │   ├── branch.rs        # branch 子命令
│   │   ├── commit.rs        # commit 命令
│   │   ├── log.rs           # log 命令
│   │   ├── status.rs        # status 命令
│   │   ├── merge.rs         # merge 命令
│   │   ├── session.rs       # ai 子命令
│   │   └── worktree.rs      # worktree 子命令
│   ├── core/                # 核心引擎
│   │   ├── mod.rs           # 核心模块导出
│   │   ├── repository.rs    # 仓库抽象
│   │   ├── branch.rs        # 分支模型
│   │   ├── commit.rs        # 提交模型
│   │   ├── session.rs       # 会话模型
│   │   └── snapshot.rs     # 快照管理
│   ├── storage/             # 存储层
│   │   ├── mod.rs           # 存储模块（RepoStore）
│   │   └── object_store.rs  # 对象存储
│   └── git_integration/     # Git 集成
│       ├── mod.rs
│       ├── git_export.rs    # 导出到 Git
│       └── git_import.rs    # 从 Git 导入
├── docs/                    # 文档
├── Cargo.toml               # 项目配置
└── README.md                # 项目说明
```

### 4.2 仓库结构 / Repository Structure (.giv/)

```
.giv/
├── config.json              # 仓库配置
├── objects/                 # 内容寻址对象存储 (Blob)
├── branches/               # 分支元数据
├── commits/                # 提交对象
├── snapshots/              # 快照数据
├── sessions/               # AI 会话元数据
├── staging/                # 暂存区（按分支存储）
├── virtual-branches/       # 虚拟分支工作目录
│   ├── session-a/          # session-a 的独立工作目录
│   │   ├── README.md
│   │   └── feature_a.txt
│   └── session-b/          # session-b 的独立工作目录
│       ├── README.md
│       └── feature_b.txt
├── worktrees/              # 工作树元数据
├── merge_state.json        # 合并状态
├── history.json            # 操作历史（撤销/重做）
└── branches.json           # 分支列表
```

### 4.3 工作树结构 / Worktree Structure

```
repository/
├── .giv/                    # 主仓库元数据
├── worktrees/               # 工作树目录
│   ├── session-a/
│   │   ├── .giv/           # 独立的工作树元数据
│   │   ├── src/
│   │   └── ...
│   ├── session-b/
│   │   ├── .giv/           # 独立的元数据
│   │   ├── src/
│   │   └── ...
│   └── session-a.json      # 工作树元数据
├── src/                     # 主仓库工作目录
└── ...
```

---

## 5. 数据存储 / Data Storage

### 5.1 仓库配置 / Repository Config

```json
{
  "version": "1.0.0",
  "current_branch": "main"
}
```

### 5.2 分支引用 / Branch Reference

```json
{
  "name": "main",
  "head": "sha256-hash",
  "created_at": "2026-04-24T10:00:00Z",
  "is_current": true,
  "parent": null
}
```

### 5.3 提交对象 / Commit Object

```json
{
  "id": "sha256-hash",
  "message": "Add login feature",
  "author": "user",
  "timestamp": "2026-04-24T10:00:00Z",
  "parents": ["parent-commit-id"],
  "tree_id": "snapshot-hash"
}
```

### 5.4 快照数据 / Snapshot Data

```json
{
  "id": "snapshot-hash",
  "files": [
    {
      "path": "readme.txt",
      "blob_id": "sha256-hash",
      "mode": 33188
    }
  ],
  "root_tree": "tree-hash",
  "parent": "parent-snapshot-id",
  "timestamp": "2026-04-24T10:00:00Z"
}
```

### 5.5 工作树元数据 / Worktree Metadata

```json
{
  "name": "session-a",
  "path": "/path/to/repo/worktrees/session-a",
  "base_branch": "main",
  "created_at": "2026-04-29T10:00:00Z"
}
```

---

## 6. 技术栈 / Technology Stack

| 组件 | 选择 | 原因 |
|------|------|------|
| 语言 | Rust | 性能 + 内存安全 |
| 存储 | Sled (Embedded) + JSON 文件 | 高性能、可移植 |
| Git | git2-rs (可选) | 成熟稳定 |
| CLI | Clap | 类型安全 |
| 压缩 | Zstd | 高压缩比、快速 |
| 异步 | Tokio | 生产级异步运行时 |
| 日期时间 | Chrono | 完整的时间处理 |
| 哈希 | SHA-256, BLAKE3 | 快速、安全 |
| UUID | uuid | 会话 ID 生成 |
| 路径 | walkdir, parking_lot | 高效目录遍历、并发安全 |

---

## 7. 实现状态 / Implementation Status

### Phase 1: MVP (v0.1.0) - ✅ 完成

- [x] 项目结构搭建
- [x] 仓库初始化 (`giv init`)
- [x] 基本分支操作（创建、列出、切换）
- [x] 文件暂存和提交
- [x] 持久化存储（JSON 文件）

### Phase 2: 虚拟分支基础 (v0.2.0) - ✅ 完成

- [x] 内容寻址对象存储
- [x] 快照系统
- [x] 分支对比 (`giv diff`)
- [x] 快速合并
- [x] 三路合并检测
- [x] 冲突检测

### Phase 3: 智能合并 (v0.3.0) - ✅ 完成

- [x] 三路合并算法实现
- [x] 冲突解决（ours/theirs 选择）
- [x] 合并冲突可视化
- [x] 撤销/重做操作
- [x] 合并状态持久化
- [x] Gitignore 支持

### Phase 4: 虚拟分支 + CLI (v0.4.0) - ✅ 完成

- [x] CLI `-b/--branch` 参数支持
- [x] 虚拟分支提交隔离
- [x] 跨分支合并 (`--source` 和 `--into`)
- [x] 分支提交历史追踪
- [x] 自动创建指定分支
- [x] `--cwd` 工作目录选项

### Phase 5: 工作树系统 (v0.5.0) - ✅ 完成

- [x] `giv worktree start` 创建隔离工作空间
- [x] `giv worktree list` 列出工作树
- [x] `giv worktree finish` 完成并合并
- [x] `giv worktree clean` 清理孤立目录
- [x] 每个工作树独立 `.giv` 存储
- [x] 工作树间文件完全隔离

### Phase 6: AI 会话管理 (v0.6.0) - ✅ 完成

- [x] `giv ai new` 创建新会话
- [x] `giv ai list` 列出所有会话
- [x] `giv ai submit` 提交会话
- [x] `giv ai abort` 中止会话
- [x] `giv ai sync` 同步会话
- [x] 会话状态追踪

### Phase 7: 稳定与优化 (v0.7.0) - 进行中

- [ ] 性能优化
- [ ] 错误处理完善
- [ ] 更多测试覆盖
- [ ] Git 导入/导出完善

---

## 功能对比表

### 虚拟分支 vs 工作树

| 特性 | 虚拟分支 | 工作树 |
|------|---------|--------|
| 隔离级别 | 文件级（独立暂存区） | 目录级（独立 .giv） |
| 存储 | 共享 .giv | 独立 .giv |
| 切换方式 | `-b` 参数 | `cd` 到工作树 |
| 多终端 | ✅ 原生支持 | ✅ 原生支持 |
| 适用场景 | 单终端多分支 | 多终端完全隔离 |
| 创建速度 | 快（自动创建） | 较慢（需初始化 .giv） |
| 复杂度 | 低 | 中 |

### 版本历史

| 版本 | 日期 | 主要功能 |
|------|------|---------|
| v0.1.0 | 2026-04-24 | MVP 基本功能 |
| v0.2.0 | 2026-04-24 | 快照系统、合并 |
| v0.3.0 | 2026-04-27 | 冲突解决、撤销重做 |
| v0.4.0 | 2026-04-28 | CLI 虚拟分支 |
| v0.5.0 | 2026-04-29 | 工作树系统 |
| v0.6.0 | 2026-04-29 | AI 会话管理 |

---

*文档版本: v0.6.1*
*最后更新: 2026-04-30*
*更新说明: 更新虚拟分支描述为 CLI 参数方式*
