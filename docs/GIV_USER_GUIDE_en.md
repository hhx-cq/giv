# Giv User Guide / Giv 使用指南

> This document provides complete usage instructions for the Giv version control system.

## Table of Contents / 目录

1. [Quick Start](#1-quick-start)
2. [Basic Commands](#2-basic-commands)
3. [Branch Operations](#3-branch-operations)
4. [Merge Operations](#4-merge-operations)
5. [Conflict Resolution](#5-conflict-resolution)
6. [Virtual Branches](#6-virtual-branches)
7. [Undo and Redo](#7-undo-and-redo)

---

## 1. Quick Start / 快速开始

### 1.1 Initialize Repository / 初始化仓库

```bash
# Initialize in current directory
giv init

# Initialize in specific directory
giv init /path/to/project
```

### 1.2 Basic Workflow / 基本工作流程

```bash
# 1. Create or modify files
echo "Hello World" > readme.txt

# 2. Commit changes (auto-stages all changes)
giv commit -m "Initial commit"

# 3. View commit history
giv log

# 4. View current status
giv status
```

---

## 2. Basic Commands / 基础命令

### 2.1 Commit / 提交

```bash
# Commit all changes
giv commit -m "Your commit message"

# Commit history displayed in terminal
giv log
```

### 2.2 Status / 状态查看

```bash
# View working directory status
giv status

# Example output:
# On branch main
#
# Untracked files:
#   readme.txt
#   src/main.rs
```

### 2.3 Log / 日志查看

```bash
# View all commit history
giv log

# Limit display count
giv log --limit 10
```

---

## 3. Branch Operations / 分支操作

### 3.1 Create Branch / 创建分支

```bash
# Create new branch (based on current branch)
giv branch create feature-branch

# Create and switch to new branch
giv branch create feature-branch --from main
```

### 3.2 Switch Branch / 切换分支

```bash
# Switch to existing branch
giv branch switch main
giv branch switch feature-branch
```

### 3.3 List Branches / 列出分支

```bash
# List all branches
giv branch list

# Example output:
# * main
#   feature-branch
#   test-branch
# (current branch marked with *)
```

### 3.4 Branch Diff / 分支对比

```bash
# Compare differences between two branches
giv diff main feature-branch

# Using branch subcommand
giv branch diff main feature-branch
```

### 3.5 Delete Branch / 删除分支

```bash
# Delete branch (if merged)
giv branch delete old-branch

# Force delete branch
giv branch delete feature-branch --force
```

---

## 4. Merge Operations / 合并操作

### 4.1 Basic Merge / 基本合并

```bash
# Merge branch into current branch
giv merge feature-branch

# Specify target branch
giv merge feature-branch --into main
```

### 4.2 Merge Types / 合并类型

**Fast-forward Merge / 快速合并**
- Used when target branch has no modifications
- Simply moves branch pointer, no new commit created

**Three-way Merge / 三路合并**
- Used when both branches have modifications
- Automatically detects conflicts and reports them

### 4.3 View Conflicts / 查看冲突

```bash
# Display merge conflicts
giv conflict --source feature-branch --target main

# Or use merge command
giv merge feature-branch --show-conflicts
```

---

## 5. Conflict Resolution / 冲突解决

### 5.1 Conflict Detection / 冲突检测

When conflicts occur during merge, Giv will:
1. Stop the merge operation
2. Display list of conflicting files
3. Provide visual representation of conflicts

### 5.2 Resolve Conflicts / 解决冲突

```bash
# Resolve using "ours" (current branch) version
giv merge feature-branch --resolve conflicting-file.txt --strategy ours

# Resolve using "theirs" (source branch) version
giv merge feature-branch --resolve conflicting-file.txt --strategy theirs
```

### 5.3 Abort Merge / 放弃合并

```bash
# Abort current merge and restore pre-merge state
giv abort
```

### 5.4 Conflict Marker Format / 冲突标记格式

Conflicting files display in this format:

```text
<<<<<<< main (ours)
Current branch content
=======
Source branch content
>>>>>>> feature-branch (theirs)
```

---

## 6. Virtual Branches / 虚拟分支

### 6.1 Virtual Branch Concept / 虚拟分支概念

Virtual branches enable file-level isolation without creating real Git branches. Each virtual branch maintains independent commit history and working directory state.

### 6.2 Using Virtual Branches / 使用虚拟分支

```bash
# Specify virtual branch with -b/--branch flag
giv -b session-a commit -m "Add feature A"

# View status in specific virtual branch
giv -b session-a status

# View log for virtual branch
giv -b session-a log
```

### 6.3 Cross-branch Merge / 跨分支合并

```bash
# In session-b, merge commits from session-a
giv -b session-b merge --source session-a
```

### 6.4 Virtual Branch Workflow / 虚拟分支工作流

```bash
# Terminal 1: Work on session-a
giv -b session-a add feature_a.txt
giv -b session-a commit -m "Add feature A"

# Terminal 2: Work on session-b (isolated)
giv -b session-b add feature_b.txt
giv -b session-b commit -m "Add feature B"

# Merge session-a into session-b
giv -b session-b merge --source session-a
```

### 6.5 Branch Isolation / 分支隔离

Each virtual branch maintains:
- **Independent staging area**: Files added in one branch don't appear in others
- **Separate commit history**: Each branch has its own commit chain
- **File-level isolation**: Different branches can modify different parts of the same file

---

## 7. Undo and Redo / 撤销与重做

### 7.1 Undo / 撤销

```bash
# Undo last operation
giv undo
```

Operations that can be undone:
- Create commit
- Create branch
- Switch branch
- Merge operation
- Resolve conflict

### 7.2 Redo / 重做

```bash
# Redo last undone operation
giv redo
```

---

## FAQ / 常见问题

### Q: How to view help?
```bash
giv --help
giv <command> --help
```

### Q: How to use virtual branches?
Use the `-b` or `--branch` flag to specify which virtual branch to use:
```bash
giv -b session-a commit -m "message"
```

### Q: Is Giv Git-compatible?
Yes, Giv provides a Git compatibility layer for importing and exporting standard Git repositories.

### Q: How long does branch switching take?
Giv uses virtual branch technology, branch switching is instantaneous with no disk operations.

---

## Command Cheat Sheet / 命令速查表

| Command | Description |
|---------|-------------|
| `giv init` | Initialize repository |
| `giv status` | View status |
| `giv log` | View log |
| `giv commit -m <msg>` | Commit changes |
| `giv branch list` | List branches |
| `giv branch create <name>` | Create branch |
| `giv branch switch <name>` | Switch branch |
| `giv branch delete <name>` | Delete branch |
| `giv diff <b1> <b2>` | Compare branches |
| `giv merge <branch>` | Merge branch |
| `giv conflict` | View conflicts |
| `giv abort` | Abort merge |
| `giv undo` | Undo operation |
| `giv redo` | Redo operation |
| `giv -b <name> <cmd>` | Use virtual branch |

### Virtual Branch Examples

| Command | Description |
|---------|-------------|
| `giv -b session-a status` | View status in session-a |
| `giv -b session-a commit -m "msg"` | Commit to session-a |
| `giv -b session-b merge --source session-a` | Merge session-a into session-b |

---

*Document Version: v0.4.0*
*Last Updated: 2026-04-28*
