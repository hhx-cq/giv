# Giv Project Structure and Background / Giv 项目结构与背景

> This document introduces Giv's architecture design, technology choices, and core concepts.

## Table of Contents / 目录

1. [Project Background](#1-project-background)
2. [Core Concepts](#2-core-concepts)
3. [System Architecture](#3-system-architecture)
4. [Directory Structure](#4-directory-structure)
5. [Data Storage](#5-data-storage)
6. [Technology Stack](#6-technology-stack)
7. [Implementation Status](#7-implementation-status)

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

Giv provides two layers of isolation:

1. **Virtual Branches**: File-level isolation via CLI parameters
2. **Worktrees**: Complete isolation via physical directories

### 1.3 Target Users / 目标用户

- AI Agent developers
- Human developers needing parallel task handling
- Teams pursuing efficient branch management

---

## 2. Core Concepts / 核心概念

### 2.1 Virtual Branch / 虚拟分支

Virtual Branch is Giv's core innovation, using CLI parameters for file-level isolation:
- **File-level Isolation**: Use `-b/--branch` parameter to specify branch, each branch has independent staging area and commit history
- **Command Line Parameter**: Operate on specific branch via `giv -b <branch>`
- **Zero-cost Creation**: Branch metadata created automatically, no manual initialization needed
- **Native Multi-terminal Support**: Different terminals use different `-b` parameters for concurrent work
- **Smart Merge**: Supports cross-branch merging with intelligent conflict resolution

### 2.2 Worktree / 工作树

Worktree provides physical isolation:
- **Independent Directory**: Each worktree has its own filesystem directory
- **Independent Storage**: Each worktree has its own `.giv` database
- **Complete Isolation**: Different worktrees are completely independent
- **Real Concurrency**: Suitable for true multi-terminal concurrent operations

### 2.3 Session / 会话

Session is the work unit for AI Agents, containing ID, description, branch name, status, etc.

### 2.4 Snapshot / 快照

Snapshot is a read-only state of the file system, containing file list and root directory hash.

### 2.5 Object Store / 对象存储

Content-addressable storage using SHA-256 as key.

---

## 3. System Architecture / 系统架构

### 3.1 Layered Architecture / 分层架构

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI Layer                             │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐   │
│  │  init   │  │  branch   │  │  worktree  │  │  commit   │   │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘   │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐  ┌──────────┐   │
│  │ session  │  │   merge   │  │   status   │  │    log    │   │
│  └─────────┘  └──────────┘  └───────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                       Core Engine                            │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐  ┌─────────┐ │
│  │Repository│  │  Branch   │  │   Session   │  │  Merge  │ │
│  │ Manager  │  │  Engine   │  │  Manager    │  │  Engine │ │
│  └──────────┘  └───────────┘  └────────────┘  └─────────┘ │
│  ┌──────────┐  ┌───────────┐  ┌────────────┐              │
│  │Snapshot  │  │  Object   │  │   GitIgnore │              │
│  │ Manager  │  │  Store    │  │   Manager   │              │
│  └──────────┘  └───────────┘  └────────────┘              │
├─────────────────────────────────────────────────────────────┤
│                       Storage Layer                          │
│        ┌───────────────┐      ┌─────────────────┐          │
│        │     Sled      │      │   JSON Files    │          │
│        │   (Embedded)  │      │   (Metadata)    │          │
│        └───────────────┘      └─────────────────┘          │
├─────────────────────────────────────────────────────────────┤
│                      Git Compatibility Layer                │
│           ┌─────────────────────────────┐                   │
│           │   git_integration/          │                   │
│           │   (Import/Export)           │                   │
│           └─────────────────────────────┘                   │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 Component Responsibilities / 组件职责

| Component | Responsibility | Status |
|-----------|----------------|--------|
| CLI | Parse user commands | ✅ |
| Repository | Repository lifecycle management | ✅ |
| Branch Engine | Branch creation, switching, merging | ✅ |
| Session Manager | AI session management | ✅ |
| Worktree Manager | Worktree management | ✅ |
| Merge Engine | Smart merge and conflict detection | ✅ |
| Snapshot Manager | Snapshot creation and management | ✅ |
| Object Store | Content-addressable storage | ✅ |
| GitIgnore Manager | Gitignore parsing | ✅ |

---

## 4. Directory Structure / 目录结构

### 4.1 Project Structure / 项目结构

```
giv/
├── src/
│   ├── main.rs              # Entry point
│   ├── cli.rs               # CLI argument parsing (clap)
│   ├── error.rs             # Error handling
│   ├── gitignore.rs         # Gitignore support
│   ├── commands/            # Command implementations
│   │   ├── mod.rs           # Command module exports
│   │   ├── init.rs          # init command
│   │   ├── branch.rs        # branch subcommand
│   │   ├── commit.rs        # commit command
│   │   ├── log.rs           # log command
│   │   ├── status.rs        # status command
│   │   ├── merge.rs         # merge command
│   │   ├── session.rs       # ai subcommand
│   │   └── worktree.rs      # worktree subcommand
│   ├── core/                # Core engine
│   │   ├── mod.rs           # Core module exports
│   │   ├── repository.rs    # Repository abstraction
│   │   ├── branch.rs        # Branch model
│   │   ├── commit.rs        # Commit model
│   │   ├── session.rs       # Session model
│   │   └── snapshot.rs      # Snapshot management
│   ├── storage/             # Storage layer
│   │   ├── mod.rs           # Storage module (RepoStore)
│   │   └── object_store.rs  # Object storage
│   └── git_integration/     # Git integration
│       ├── mod.rs
│       ├── git_export.rs    # Export to Git
│       └── git_import.rs    # Import from Git
├── docs/                    # Documentation
├── Cargo.toml               # Project configuration
└── README.md                # Project readme
```

### 4.2 Repository Structure / 仓库结构 (.giv/)

```
.giv/
├── config.json              # Repository config
├── objects/                 # Content-addressable object store (Blob)
├── branches/               # Branch metadata
├── commits/                # Commit objects
├── snapshots/              # Snapshot data
├── sessions/               # AI session metadata
├── staging/                # Staging area
├── worktrees/              # Worktree metadata
├── merge_state.json        # Merge state
├── history.json            # Operation history (undo/redo)
└── branches.json           # Branch list
```

### 4.3 Worktree Structure / 工作树结构

```
repository/
├── .giv/                    # Main repository metadata
├── worktrees/               # Worktrees directory
│   ├── session-a/
│   │   ├── .giv/           # Independent worktree metadata
│   │   ├── src/
│   │   └── ...
│   ├── session-b/
│   │   ├── .giv/           # Independent metadata
│   │   ├── src/
│   │   └── ...
│   └── session-a.json      # Worktree metadata
├── src/                     # Main repository working directory
└── ...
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

### 5.5 Worktree Metadata / 工作树元数据

```json
{
  "name": "session-a",
  "path": "/path/to/repo/worktrees/session-a",
  "base_branch": "main",
  "created_at": "2026-04-29T10:00:00Z"
}
```

---

## 6. Technology Stack / 技术栈

| Component | Choice | Reason |
|-----------|--------|--------|
| Language | Rust | Performance + Memory safety |
| Storage | Sled (Embedded) + JSON files | High performance, portable |
| Git | git2-rs (Optional) | Mature and stable |
| CLI | Clap | Type-safe |
| Compression | Zstd | High compression ratio, fast |
| Async | Tokio | Production-grade async runtime |
| DateTime | Chrono | Complete time handling |
| Hashing | SHA-256, BLAKE3 | Fast, secure |
| UUID | uuid | Session ID generation |
| Path | walkdir, parking_lot | Efficient traversal, concurrency-safe |

---

## 7. Implementation Status / 实现状态

### Phase 1: MVP (v0.1.0) - ✅ COMPLETE

- [x] Project structure setup
- [x] Repository initialization (`giv init`)
- [x] Basic branch operations (create, list, switch)
- [x] File staging and commit
- [x] Persistent storage (JSON files)

### Phase 2: Virtual Branch Basics (v0.2.0) - ✅ COMPLETE

- [x] Content-addressable object storage
- [x] Snapshot system
- [x] Branch diff (`giv diff`)
- [x] Fast-forward merge
- [x] Three-way merge detection
- [x] Conflict detection

### Phase 3: Smart Merging (v0.3.0) - ✅ COMPLETE

- [x] Three-way merge algorithm implementation
- [x] Conflict resolution (ours/theirs selection)
- [x] Conflict visualization
- [x] Undo/redo operations
- [x] Merge state persistence
- [x] Gitignore support

### Phase 4: Virtual Branch + CLI (v0.4.0) - ✅ COMPLETE

- [x] CLI `-b/--branch` parameter support
- [x] Virtual branch commit isolation
- [x] Cross-branch merge (`--source` and `--into`)
- [x] Branch commit history tracking
- [x] Auto-create branch when specified
- [x] `--cwd` working directory option

### Phase 5: Worktree System (v0.5.0) - ✅ COMPLETE

- [x] `giv worktree start` creates isolated workspace
- [x] `giv worktree list` lists worktrees
- [x] `giv worktree finish` completes and merges
- [x] `giv worktree clean` cleans orphaned directories
- [x] Each worktree has independent `.giv` storage
- [x] Complete file isolation between worktrees

### Phase 6: AI Session Management (v0.6.0) - ✅ COMPLETE

- [x] `giv ai new` creates new session
- [x] `giv ai list` lists all sessions
- [x] `giv ai submit` submits session
- [x] `giv ai abort` aborts session
- [x] `giv ai sync` syncs session
- [x] Session state tracking

### Phase 7: Stabilization & Optimization (v0.7.0) - IN PROGRESS

- [ ] Performance optimization
- [ ] Error handling improvement
- [ ] More test coverage
- [ ] Git import/export improvement

---

## Feature Comparison / 功能对比

### Virtual Branch vs Worktree

| Feature | Virtual Branch | Worktree |
|---------|---------------|----------|
| Isolation Level | File-level (independent staging) | Directory-level (independent .giv) |
| Storage | Shared .giv | Independent .giv |
| Switching | `-b` parameter | `cd` to worktree |
| Multi-terminal | ✅ Native support | ✅ Native support |
| Use Case | Single-terminal multi-branch | Multi-terminal complete isolation |
| Creation Speed | Fast (auto-create) | Slower (needs .giv init) |
| Complexity | Low | Medium |

### Version History

| Version | Date | Main Features |
|---------|------|---------------|
| v0.1.0 | 2026-04-24 | MVP basic features |
| v0.2.0 | 2026-04-24 | Snapshot system, merge |
| v0.3.0 | 2026-04-27 | Conflict resolution, undo/redo |
| v0.4.0 | 2026-04-28 | CLI virtual branches |
| v0.5.0 | 2026-04-29 | Worktree system |
| v0.6.0 | 2026-04-29 | AI session management |

---

*Document Version: v0.6.1*
*Last Updated: 2026-04-30*
*Update Note: Updated virtual branch description to CLI parameter approach*
