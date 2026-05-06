# Giv Reference Projects Comparison / Giv 参考项目对比

> This document compares Giv with other related version control systems.

## Table of Contents / 目录

1. [Overview](#1-overview)
2. [Jujutsu (jj)](#2-jujutsu-jj)
3. [GitButler](#3-gitbutler)
4. [Git Worktree](#4-git-worktree)
5. [Giv Worktree](#5-giv-worktree)
6. [Feature Comparison](#6-feature-comparison)
7. [Summary](#7-summary)

---

## 1. Overview / 概述

Giv was not created from scratch; it draws design concepts from several excellent projects. This section compares three main reference projects:

- **Jujutsu (jj)** - Source of inspiration
- **GitButler** - Virtual branch concept
- **Git Worktree** - Base implementation

Giv's unique value is providing both **Virtual Branches** and **Worktrees** isolation mechanisms to meet different scenario needs.

---

## 2. Jujutsu (jj)

### 2.1 Introduction / 简介

[Jujutsu (jj)](https://github.com/jj-vcs/jj) is a next-generation version control system written in Rust, designed to provide a better user experience.

### 2.2 Core Features / 核心特点

| Feature | Description |
|---------|-------------|
| Distributed Design | No local/remote branch distinction |
| Auto-tracking | Automatically tracks working directory changes |
| Undo Everything | Can undo any operation |
| Better Diff | User-friendly change display |

### 2.3 Giv's Takeaways / Giv 的借鉴

- ✅ Use Rust for performance and safety
- ✅ Implement undo/redo functionality
- ✅ Design better user interface
- ✅ Use snapshot system for repository state

### 2.4 Differences from Giv / 与 Giv 的区别

| Aspect | Jujutsu | Giv |
|--------|---------|-----|
| Virtual Branches | None | Core feature |
| Worktree Support | None | Complete implementation |
| AI-First | None | Designed for AI scenarios |
| Session Management | None | Native support |
| Git Compatibility | Import/Export | Import/Export |
| Multi-terminal Isolation | None | ✅ Supported |

---

## 3. GitButler

### 3.1 Introduction / 简介

[GitButler](https://gitbutler.com/) is an innovative Git client that introduced the concept of "virtual branches," allowing developers to work on multiple branches simultaneously.

### 3.2 Core Features / 核心特点

| Feature | Description |
|---------|-------------|
| Virtual Branches | Operate on multiple branches at once |
| Branchless Workflow | No manual branch switching needed |
| Smart Merge | Automatically handles branch combinations |
| GitHub Integration | Deep GitHub integration |

### 3.3 Giv's Takeaways / Giv 的借鉴

- ✅ Adopt "virtual branch" concept
- ✅ Design file-level isolation mechanism
- ✅ Implement instant branch switching
- ✅ Consider AI multi-session scenarios

### 3.4 Differences from Giv / 与 Giv 的区别

| Aspect | GitButler | Giv |
|--------|-----------|-----|
| Implementation | TypeScript/Go | Rust |
| Use Case | Human developers | AI Agent + Human |
| CLI | None (GUI primarily) | Native CLI |
| Working Directory | Single branch (virtual) | Virtual + Physical isolation |
| Multi-terminal | Needs GitButler | Native support |
| Open Source | Partially | Fully open source |

---

## 4. Git Worktree

### 4.1 Introduction / 简介

[Git Worktree](https://git-scm.com/docs/git-worktree) is a built-in Git feature that allows creating multiple working directories from the same repository.

### 4.2 Core Features / 核心特点

| Feature | Description |
|---------|-------------|
| Multiple Working Directories | Multiple working copies of the same repo |
| Independent Branches | Each worktree tied to different branch |
| Disk Operations | Requires file copying |
| Git Native | Built into Git |

### 4.3 Giv's Takeaways / Giv 的借鉴

- ✅ Understand multi-branch concurrency scenarios
- ✅ Design branch-to-working-directory mapping
- ✅ Implement branch switching mechanism
- ✅ Consider state persistence

### 4.4 Differences from Giv / 与 Giv 的区别

| Aspect | Git Worktree | Giv |
|--------|--------------|-----|
| Working Directory | Physical copy | Physical copy (from snapshot) |
| Storage | Shared `.git/` database | Independent `.giv/` storage |
| Switching | `git checkout` | `cd` command |
| Switching Speed | Slow (disk operations) | Slow (disk operations) |
| Space Usage | Large (full copy) | Large (full copy) |
| Commit History | Tied to branches | Each worktree independent |
| AI Scenario | Not supported | Native support |
| Initial Files | Tied to branch state | Copied from base branch snapshot |

---

## 5. Giv Worktree

### 5.1 Introduction / 简介

Giv Worktree is based on Git Worktree concept but more powerful, with each worktree having independent `.giv` storage.

### 5.2 Core Features / 核心特点

| Feature | Description |
|---------|-------------|
| Independent Storage | Each worktree has its own .giv database |
| Complete Isolation | Different worktrees are completely independent |
| No Conflicts | True concurrent work on multiple terminals |
| AI-Friendly | Designed for AI multi-session |

### 5.3 Differences from Git Worktree

| Aspect | Git Worktree | Giv Worktree |
|--------|--------------|--------------|
| Storage | `.git/` shared | `.giv/` independent |
| Commit History | Tied to branches | Each worktree independent |
| Switching | `git checkout` | `cd` command |
| Initial Content | Tied to branch state | Copied from base branch snapshot |
| Multi-terminal | Needs remote repo | Completely local isolation |
| AI Sessions | Not supported | Native integration |

### 5.4 Giv Worktree Use Cases

```bash
# Terminal A: Login feature development
giv worktree start login-feature
cd worktrees/login-feature
# Develop login feature...

# Terminal B: Payment feature development
giv worktree start payment-feature
cd worktrees/payment-feature
# Develop payment feature...

# Finish login feature
cd /path/to/main-repo
giv worktree finish login-feature
giv commit -m "Implement login"
```

---

## 6. Feature Comparison / 功能对比

### 6.1 Core Features Comparison / 核心功能对比

| Feature | Git | Jujutsu | GitButler | Git Worktree | Giv Virtual Branch | Giv Worktree |
|---------|-----|---------|-----------|--------------|--------------------|--------------|
| Branch Management | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Commit History | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Merge Function | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Conflict Resolution | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Undo/Redo | ❌ | ✅ | ✅ | ❌ | ✅ | ✅ |
| Virtual Branches | ❌ | ❌ | ✅ | ❌ | ✅ | ❌ |
| Worktrees | ❌ | ❌ | ❌ | ✅ | ❌ | ✅ |
| Instant Switching | ❌ | ✅ | ✅ | ❌ | ✅ | ❌ |
| AI Sessions | ❌ | ❌ | ❌ | ❌ | ✅ | ✅ |

### 6.2 Isolation Mechanism Comparison / 隔离机制对比

| Isolation Level | Git | Jujutsu | GitButler | Git Worktree | Giv Virtual Branch | Giv Worktree |
|----------------|-----|---------|-----------|--------------|--------------------|--------------|
| Branch-level | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| File-level | ❌ | ⚠️ | ✅ | ❌ | ✅ | ✅ |
| Directory-level | ❌ | ❌ | ❌ | ✅ | ❌ | ✅ |
| Multi-terminal | ❌ | ❌ | ⚠️ | ⚠️ | ❌ | ✅ |
| AI Session | ❌ | ❌ | ❌ | ❌ | ✅ | ✅ |

### 6.3 Technical Features Comparison / 技术特性对比

| Feature | Git | Jujutsu | GitButler | Giv |
|---------|-----|---------|-----------|-----|
| Language | C | Rust | TypeScript/Go | Rust |
| Storage | Files | Files | Database | Sled + JSON |
| CLI | ✅ | ✅ | ❌ | ✅ |
| GUI | ✅ | ❌ | ✅ | ❌ |
| Git Compatible | - | Import/Export | Sync | Import/Export |
| Open Source | ✅ | ✅ | Partial | ✅ |

### 6.4 Use Case Comparison / 使用场景对比

| Scenario | Git | Jujutsu | GitButler | Giv Virtual Branch | Giv Worktree |
|----------|-----|---------|-----------|---------------------|--------------|
| Single Developer | ✅ | ✅ | ✅ | ✅ | ✅ |
| Team Collaboration | ✅ | ✅ | ✅ | ✅ | ✅ |
| Multiple AI Sessions | ❌ | ❌ | ❌ | ✅ | ✅ |
| Multi-terminal Concurrent | ❌ | ❌ | ⚠️ | ❌ | ✅ |
| Large Codebase | ✅ | ✅ | ❌ | ✅ | ⚠️ |
| GUI Required | ✅ | ❌ | ✅ | ❌ | ❌ |
| Fast Branch Switching | ❌ | ✅ | ✅ | ✅ | ❌ |

---

## 7. Summary / 总结

### 7.1 Giv's Position / Giv 的定位

Giv is a version control system designed specifically for AI-assisted development scenarios, with two isolation mechanisms:

1. **Virtual Branches**: Lightweight, suitable for single-terminal multi-branch
2. **Worktrees**: Complete isolation, suitable for multi-terminal concurrent

### 7.2 Core Advantages / 核心优势

- **AI-Specific**: First VCS optimized for AI Agent scenarios
- **Dual Isolation**: Virtual branches + Worktrees for different scenarios
- **Virtual Branches**: Zero overhead, instant switching, suitable for single-terminal multi-branch
- **Worktrees**: Complete physical isolation, suitable for true multi-terminal concurrent
- **Fully Open Source**: Community-driven development

### 7.3 Relationship with Existing Tools / 与现有工具的关系

```
                    ┌─────────────────┐
                    │   Traditional   │
                    │       Git       │
                    └────────┬────────┘
                             │
          ┌──────────────────┼──────────────────┐
          │                  │                  │
          ▼                  ▼                  ▼
   ┌────────────┐    ┌────────────┐    ┌────────────┐
   │  Jujutsu   │    │ GitButler  │    │ GitWorktree│
   │  (Design)  │    │  (Concept)  │    │   (Base)   │
   └─────┬──────┘    └─────┬──────┘    └─────┬──────┘
         │                 │                 │
         └─────────────────┼─────────────────┘
                           ▼
                   ┌───────────────┐
                   │     Giv       │
                   │  (AI-First)   │
                   │ Dual Isolation│
                   └───────────────┘
```

### 7.4 Selection Guide / 选择指南

| Scenario | Recommended Tool |
|----------|-----------------|
| Single-person single-branch | Git |
| Better branch experience | Jujutsu |
| GUI-based multi-branch | GitButler |
| Multiple working directories | Git Worktree |
| AI Agent single-terminal multi-branch | **Giv (Virtual Branches)** |
| Multi-terminal true concurrent | **Giv (Worktrees)** |
| Large codebase multi-terminal | ⚠️ Caution (high space overhead) |

### 7.5 Future Outlook / 未来展望

Giv's design enables:

1. **Git Collaboration**: Use as a layer on top of Git
2. **Jujutsu Competition**: Provide more focused AI scenario support
3. **GitButler Complement**: Offer pure command-line solution
4. **Independent Development**: Become standard tool for AI development

---

## References / 参考链接

- [Jujutsu (jj)](https://github.com/jj-vcs/jj) - GitHub Repository
- [GitButler](https://gitbutler.com/) - Official Website
- [Git Worktree](https://git-scm.com/docs/git-worktree) - Official Documentation

---

*Document Version: v0.5.3*
*Last Updated: 2026-04-30*
