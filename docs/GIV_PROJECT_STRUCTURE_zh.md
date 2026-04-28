# Giv 项目结构与背景 / Giv Project Structure and Background

> 本文档介绍 Giv 项目的架构设计、技术选型和核心概念。

## 目录 / Table of Contents

1. [项目背景](#1-项目背景)
2. [核心概念](#2-核心概念)
3. [系统架构](#3-系统架构)
4. [目录结构](#4-目录结构)
5. [数据存储](#5-数据存储)
6. [技术栈](#6-技术栈)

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

Giv 引入了**虚拟分支**概念，在单一工作目录中实现文件级隔离。

### 1.3 目标用户 / Target Users

- AI Agent 开发者
- 需要并行处理任务的人类开发者
- 追求高效分支管理的团队

---

## 2. 核心概念 / Core Concepts

### 2.1 虚拟分支 / Virtual Branch

虚拟分支是 Giv 的核心创新：
- **文件级隔离**：不同分支可以修改同一文件的不同部分
- **零成本创建**：基于写时复制（Copy-on-Write）
- **即时切换**：毫秒级分支切换，无磁盘操作
- **自动合并**：冲突发生时提供智能合并建议

### 2.2 会话 / Session

会话是 AI Agent 的工作单元，包含 ID、描述、分支名、状态等信息。

### 2.3 快照 / Snapshot

快照是文件系统的只读状态，包含文件列表和根目录哈希。

### 2.4 对象存储 / Object Store

使用 SHA-256 作为键的内容寻址存储。

---

## 3. 系统架构 / System Architecture

### 3.1 分层架构 / Layered Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI 层                                │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐   │
│  │  init   │  │  branch   │  │  session   │  │  commit   │   │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                       核心引擎                                │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐  ┌─────────┐ │
│  │Repository│  │  Branch   │  │   Session   │  │  Merge  │ │
│  │ Manager  │  │  Engine   │  │  Manager    │  │  Engine │ │
│  └──────────┘  └───────────┘  └────────────┘  └─────────┘ │
├─────────────────────────────────────────────────────────────┤
│                       存储层                                  │
│        ┌───────────────┐      ┌─────────────────┐          │
│        │ Object Store  │      │   JSON Files    │          │
│        └───────────────┘      └─────────────────┘          │
├─────────────────────────────────────────────────────────────┤
│                      Git 兼容层                              │
│                  ┌─────────────────┐                       │
│                  │    git2-rs      │                       │
│                  └─────────────────┘                       │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 组件职责 / Component Responsibilities

| 组件 | 职责 | 状态 |
|------|------|------|
| CLI | 解析用户命令 | ✅ |
| Repository | 仓库生命周期管理 | ✅ |
| Branch Engine | 分支创建、切换、合并 | ✅ |
| Session Manager | AI 会话管理 | ✅ |
| Merge Engine | 智能合并与冲突检测 | ✅ |
| Snapshot Manager | 快照创建与管理 | ✅ |
| Object Store | 内容寻址存储 | ✅ |

---

## 4. 目录结构 / Directory Structure

### 4.1 项目结构 / Project Structure

```
giv/
├── src/
│   ├── main.rs              # 入口点
│   ├── cli.rs               # CLI 参数解析
│   ├── gitignore.rs         # Gitignore 支持
│   ├── commands/            # 命令实现
│   │   ├── mod.rs
│   │   ├── init.rs
│   │   ├── branch.rs
│   │   ├── session.rs
│   │   ├── commit.rs
│   │   ├── log.rs
│   │   ├── status.rs
│   │   └── merge.rs
│   ├── core/                # 核心引擎
│   │   ├── repository.rs
│   │   ├── branch.rs
│   │   ├── session.rs
│   │   ├── snapshot.rs
│   │   └── commit.rs
│   ├── storage/             # 存储层
│   │   ├── mod.rs
│   │   └── object_store.rs
│   └── git_integration/     # Git 集成
├── docs/                    # 文档
├── Cargo.toml
└── build.rs
```

### 4.2 仓库结构 / Repository Structure (.giv/)

```
.giv/
├── config.json              # 仓库配置
├── objects/                 # 内容寻址对象存储
├── branches/               # 分支元数据
├── commits/                # 提交对象
├── snapshots/              # 快照数据
├── sessions/               # AI 会话元数据
├── staging/                # 暂存区
├── worktrees/              # 工作树目录
└── merge_state.json        # 合并状态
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

---

## 6. 技术栈 / Technology Stack

| 组件 | 选择 | 原因 |
|------|------|------|
| 语言 | Rust | 性能 + 内存安全 |
| 存储 | JSON 文件 + 文件系统 | 简单、可移植 |
| Git | git2-rs | 成熟稳定 |
| CLI | Clap | 类型安全 |
| 压缩 | Zstd | 高压缩比、快速 |

---

## 实现状态 / Implementation Status

### Phase 1: MVP (v0.1.0) - ✅ 完成

- 项目结构 ✅
- 仓库初始化 ✅
- 基本分支操作 ✅
- 文件暂存 ✅
- 提交 ✅
- 持久化存储 ✅

### Phase 2: 虚拟分支 (v0.2.0) - ✅ 完成

- 内容寻址存储 ✅
- 快照系统 ✅
- 分支 diff ✅
- 快速合并 ✅
- 三路合并检测 ✅
- 冲突检测 ✅

### Phase 3: 智能合并 (v0.3.0) - ✅ 完成

- 三路合并 ✅
- 冲突解决 ✅
- 冲突可视化 ✅
- 撤销/重做 ✅

### Phase 4: 虚拟分支 (v0.4.0) - ✅ 完成

- CLI `-b/--branch` 参数支持 ✅
- 虚拟分支提交隔离 ✅
- 跨分支合并 (`--source`) ✅
- 分支提交历史追踪 ✅
- 自动创建分支（当指定时）✅

---

*文档版本: v0.3.0*
*最后更新: 2026-04-24*
