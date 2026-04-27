# Giv Reference Projects Comparison / Giv 参考项目对比

> This document compares Giv with other related version control systems.

## Table of Contents / 目录

1. [Overview](#1-overview)
2. [Jujutsu (jj)](#2-jujutsu-jj)
3. [GitButler](#3-gitbutler)
4. [Git Worktree](#4-git-worktree)
5. [Feature Comparison](#5-feature-comparison)
6. [Summary](#6-summary)

---

## 1. Overview / 概述

Giv was not created from scratch; it draws design concepts from several excellent projects. This section compares three main reference projects:

- **Jujutsu (jj)** - Source of inspiration
- **GitButler** - Virtual branch concept
- **Git Worktree** - Base implementation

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
| AI-First | None | Designed for AI scenarios |
| Session Management | None | Native support |
| Git Compatibility | Import/Export | Deep integration |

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
| Use Case | Human developers | AI Agents |
| CLI | None (GUI primarily) | Native CLI |
| Working Directory | Single branch (virtual) | True isolation |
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
| Working Directory | Physical copy | Virtual mapping |
| Switching Speed | Slow (disk operations) | Millisecond |
| Space Usage | Large (full copy) | Zero overhead |
| Branch Isolation | Complete isolation | File-level isolation |
| AI Scenario | Not supported | Native support |

---

## 5. Feature Comparison / 功能对比

### 5.1 Core Features Comparison / 核心功能对比

| Feature | Git | Jujutsu | GitButler | Git Worktree | Giv |
|---------|-----|---------|-----------|--------------|-----|
| Branch Management | ✅ | ✅ | ✅ | ✅ | ✅ |
| Commit History | ✅ | ✅ | ✅ | ✅ | ✅ |
| Merge Function | ✅ | ✅ | ✅ | ✅ | ✅ |
| Conflict Resolution | ✅ | ✅ | ✅ | ✅ | ✅ |
| Undo/Redo | ❌ | ✅ | ✅ | ❌ | ✅ |
| Virtual Branches | ❌ | ❌ | ✅ | ❌ | ✅ |
| Instant Switching | ❌ | ❌ | ❌ | ❌ | ✅ |
| AI Sessions | ❌ | ❌ | ❌ | ❌ | ✅ |

### 5.2 Technical Features Comparison / 技术特性对比

| Feature | Git | Jujutsu | GitButler | Git Worktree | Giv |
|---------|-----|---------|-----------|--------------|-----|
| Language | C | Rust | TypeScript/Go | C | Rust |
| Storage | Files | Files | Database | Files | Files |
| CLI | ✅ | ✅ | ❌ | ✅ | ✅ |
| GUI | ✅ | ❌ | ✅ | ✅ | ❌ |
| Git Compatible | - | Import/Export | Sync | Fully compatible | Import/Export |
| Open Source | ✅ | ✅ | Partial | ✅ | ✅ |

### 5.3 Use Case Comparison / 使用场景对比

| Scenario | Git | Jujutsu | GitButler | Git Worktree | Giv |
|----------|-----|---------|-----------|--------------|-----|
| Single Developer | ✅ | ✅ | ✅ | ✅ | ✅ |
| Team Collaboration | ✅ | ✅ | ✅ | ✅ | ✅ |
| Multiple AI Sessions | ❌ | ❌ | ❌ | ❌ | ✅ |
| Large Codebase | ✅ | ✅ | ❌ | ✅ | ✅ |
| GUI Required | ✅ | ❌ | ✅ | ✅ | ❌ |
| Fast Branch Switching | ❌ | ✅ | ✅ | ❌ | ✅ |

---

## 6. Summary / 总结

### 6.1 Giv's Position / Giv 的定位

Giv is a version control system designed specifically for AI-assisted development scenarios:

1. **From Jujutsu**: Rust for performance, undo/redo
2. **From GitButler**: Virtual branch concept, instant switching
3. **From Git Worktree**: Branch mapping, state persistence
4. **Innovation**: AI-first, session management, file-level isolation

### 6.2 Advantages / 优势

- **AI-Specific**: First VCS optimized for AI Agent scenarios
- **Zero Overhead**: Virtual branch technology, no disk copying
- **Instant Switching**: Millisecond-level branch switching
- **Fully Open Source**: Community-driven development

### 6.3 Relationship with Existing Tools / 与现有工具的关系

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
                   └───────────────┘
```

### 6.4 Future Outlook / 未来展望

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

*Document Version: v0.3.0*
*Last Updated: 2026-04-24*
