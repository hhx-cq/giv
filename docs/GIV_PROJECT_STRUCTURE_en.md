# Giv Project Structure and Background / Giv 项目结构与背景

> This document introduces Giv's architecture design, technology choices, and core concepts.

## Table of Contents / 目录

1. [Project Background](#1-project-background)
2. [Core Concepts](#2-core-concepts)
3. [System Architecture](#3-system-architecture)
4. [Directory Structure](#4-directory-structure)
5. [Data Storage](#5-data-storage)
6. [Technology Stack](#6-technology-stack)

---

## 1. Project Background / 项目背景

### 1.1 Problem Statement / 问题陈述

In AI-assisted development, developers often need multiple AI sessions to handle different tasks on the same project simultaneously. Traditional Git's branch model has these issues:

| Problem | Description |
|---------|-------------|
| Frequent Conflicts | Multiple AIs modifying the same file causes merge conflicts |
| Difficult Isolation | Git worktree management is complex |
| High Switching Cost | Frequent branch switching affects efficiency |
| Lack of Visualization | No intuitive view of multi-session concurrency |

### 1.2 Solution / 解决方案

Giv introduces **Virtual Branches** concept, enabling file-level isolation within a single working directory.

### 1.3 Target Users / 目标用户

- AI Agent developers
- Human developers needing parallel task handling
- Teams pursuing efficient branch management

---

## 2. Core Concepts / 核心概念

### 2.1 Virtual Branch / 虚拟分支

Virtual Branch is Giv's core innovation:
- **File-level Isolation**: Different branches can modify different parts of the same file
- **Zero-cost Creation**: Based on Copy-on-Write (COW)
- **Instant Switching**: Millisecond-level branch switching, no disk operations
- **Auto-merge**: Smart merge suggestions when conflicts occur

### 2.2 Session / 会话

Session is the work unit for AI Agents, containing ID, description, branch name, status, etc.

### 2.3 Snapshot / 快照

Snapshot is a read-only state of the file system, containing file list and root directory hash.

### 2.4 Object Store / 对象存储

Content-addressable storage using SHA-256 as key.

---

## 3. System Architecture / 系统架构

### 3.1 Layered Architecture / 分层架构

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI Layer                             │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐   │
│  │  init   │  │  branch   │  │  session   │  │  commit   │   │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                       Core Engine                            │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐  ┌─────────┐ │
│  │Repository│  │  Branch   │  │   Session   │  │  Merge  │ │
│  │ Manager  │  │  Engine   │  │  Manager    │  │  Engine │ │
│  └──────────┘  └───────────┘  └────────────┘  └─────────┘ │
├─────────────────────────────────────────────────────────────┤
│                       Storage Layer                          │
│        ┌───────────────┐      ┌─────────────────┐          │
│        │ Object Store  │      │   JSON Files    │          │
│        └───────────────┘      └─────────────────┘          │
├─────────────────────────────────────────────────────────────┤
│                      Git Compatibility Layer                │
│                  ┌─────────────────┐                       │
│                  │    git2-rs      │                       │
│                  └─────────────────┘                       │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 Component Responsibilities / 组件职责

| Component | Responsibility | Status |
|-----------|----------------|--------|
| CLI | Parse user commands | ✅ |
| Repository | Repository lifecycle management | ✅ |
| Branch Engine | Branch creation, switching, merging | ✅ |
| Session Manager | AI session management | ✅ |
| Merge Engine | Smart merge and conflict detection | ✅ |
| Snapshot Manager | Snapshot creation and management | ✅ |
| Object Store | Content-addressable storage | ✅ |

---

## 4. Directory Structure / 目录结构

### 4.1 Project Structure / 项目结构

```
giv/
├── src/
│   ├── main.rs              # Entry point
│   ├── cli.rs               # CLI argument parsing
│   ├── gitignore.rs         # Gitignore support
│   ├── commands/            # Command implementations
│   │   ├── mod.rs
│   │   ├── init.rs
│   │   ├── branch.rs
│   │   ├── session.rs
│   │   ├── commit.rs
│   │   ├── log.rs
│   │   ├── status.rs
│   │   └── merge.rs
│   ├── core/                # Core engine
│   │   ├── repository.rs
│   │   ├── branch.rs
│   │   ├── session.rs
│   │   ├── snapshot.rs
│   │   └── commit.rs
│   ├── storage/             # Storage layer
│   │   ├── mod.rs
│   │   └── object_store.rs
│   └── git_integration/     # Git integration
├── docs/                    # Documentation
├── Cargo.toml
└── build.rs
```

### 4.2 Repository Structure / 仓库结构 (.giv/)

```
.giv/
├── config.json              # Repository config
├── objects/                 # Content-addressable object store
├── branches/               # Branch metadata
├── commits/                # Commit objects
├── snapshots/              # Snapshot data
├── sessions/               # AI session metadata
├── staging/                # Staging area
├── worktrees/              # Worktree directories
└── merge_state.json        # Merge state
```

---

## 5. Data Storage / 数据存储

### 5.1 Repository Config / 仓库配置

```json
{
  "version": "1.0.0",
  "current_branch": "main"
}
```

### 5.2 Branch Reference / 分支引用

```json
{
  "name": "main",
  "head": "sha256-hash",
  "created_at": "2026-04-24T10:00:00Z",
  "is_current": true,
  "parent": null
}
```

### 5.3 Commit Object / 提交对象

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

### 5.4 Snapshot Data / 快照数据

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

## 6. Technology Stack / 技术栈

| Component | Choice | Reason |
|-----------|--------|--------|
| Language | Rust | Performance + Memory safety |
| Storage | JSON Files + File System | Simple, portable |
| Git | git2-rs | Mature and stable |
| CLI | Clap | Type-safe |
| Compression | Zstd | High compression ratio, fast |

---

## Implementation Status / 实现状态

### Phase 1: MVP (v0.1.0) - ✅ COMPLETE

- Project structure ✅
- Repository initialization ✅
- Basic branch operations ✅
- File staging ✅
- Commit ✅
- Persistent storage ✅

### Phase 2: Virtual Branches (v0.2.0) - ✅ COMPLETE

- Content-addressable storage ✅
- Snapshot system ✅
- Branch diff ✅
- Fast-forward merge ✅
- Three-way merge detection ✅
- Conflict detection ✅

### Phase 3: Smart Merging (v0.3.0) - ✅ COMPLETE

- Three-way merge ✅
- Conflict resolution ✅
- Conflict visualization ✅
- Undo/redo ✅

### Phase 4: Virtual Branches (v0.4.0) - ✅ COMPLETE

- CLI `-b/--branch` parameter support ✅
- Virtual branch commit isolation ✅
- Cross-branch merge (`--source`) ✅
- Branch commit history tracking ✅
- Auto-create branch when specified ✅

---

*Document Version: v0.3.0*
*Last Updated: 2026-04-24*
