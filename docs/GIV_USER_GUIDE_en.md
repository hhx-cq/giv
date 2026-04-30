# Giv User Guide / Giv 使用指南

> This document provides complete usage instructions for the Giv version control system.

## Table of Contents / 目录

1. [Quick Start](#1-quick-start)
2. [Basic Commands](#2-basic-commands)
3. [Branch Operations](#3-branch-operations)
4. [Merge Operations](#4-merge-operations)
5. [Conflict Resolution](#5-conflict-resolution)
6. [Worktree](#6-worktree)
7. [AI Session Management](#7-ai-session-management)
8. [Virtual Branches](#8-virtual-branches)
9. [Undo and Redo](#9-undo-and-redo)

---

## 1. Quick Start / 快速开始

### 1.1 Initialize Repository / 初始化仓库

```bash
# Initialize in current directory
giv init

# Initialize in specific directory
giv init /path/to/project

# Specify working directory (from anywhere)
giv --cwd /path/to/repo status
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

# View status from another directory
giv --cwd /path/to/repo status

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
giv merge --source feature-branch

# Specify target branch (cross-branch merge)
giv merge --source feature-branch --into main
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
# Resolve all conflicts using "ours" (current branch) version
giv merge --resolve ours --source feature-branch --into main

# Resolve all conflicts using "theirs" (source branch) version
giv merge --resolve theirs --source feature-branch --into main

# Resolve specific file conflict
giv merge --resolve-file conflicting-file.txt --strategy ours --source feature-branch --into main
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

## 6. Worktree

### 6.1 Worktree Concept / 工作树概念

Worktree is Giv's physical isolation mechanism that creates completely independent working directories for each AI terminal. Unlike virtual branches, worktrees:
- Each worktree has its own `.giv` storage
- Complete file isolation (physical directory separation)
- Support true multi-terminal concurrent operations
- Based on Git Worktree concept but more powerful

### 6.2 Create Worktree / 创建工作树

```bash
# Create worktree based on main branch
giv worktree start session-a

# Create worktree based on specified branch
giv worktree start session-b --base feature-branch

# Enter worktree directory
cd worktrees/session-a
```

### 6.3 List Worktrees / 列出工作树

```bash
# List all worktrees
giv worktree list

# Example output:
# Giv Worktrees in /path/to/repo:
#
#   session-a -> "/path/to/repo/worktrees/session-a" [main]
#   session-b -> "/path/to/repo/worktrees/session-b" [feature-branch]
```

### 6.4 Finish Worktree / 完成工作树

```bash
# Finish worktree and merge into main repository
giv worktree finish session-a

# This will:
# - Automatically detect conflicts
# - Copy worktree files to main repository
# - Stage all changes
# - Clean up worktree metadata
```

### 6.5 Clean Orphaned Worktrees / 清理孤立工作树

```bash
# Clean orphaned worktree directories
giv worktree clean
```

### 6.6 Worktree Workflow / 工作树工作流

```bash
# Terminal A: Create and enter worktree
giv worktree start session-a
cd worktrees/session-a
echo "Feature A" > feature_a.txt
giv commit -m "Add feature A"

# Terminal B: Create another worktree
giv worktree start session-b
cd worktrees/session-b
echo "Feature B" > feature_b.txt
giv commit -m "Add feature B"

# Finish session-a and merge
cd /path/to/main-repo
giv worktree finish session-a
giv commit -m "Merge feature A"
```

### 6.7 Worktree vs Virtual Branch

| Feature | Worktree | Virtual Branch (-b) |
|---------|----------|---------------------|
| Isolation | Physical directory | Command line parameter |
| Storage | Independent .giv | Shared .giv |
| Multi-terminal | ✅ Perfect support | ⚠️ Needs env vars |
| Switching speed | Requires cd | Millisecond |
| Complexity | Higher (dir mgmt) | Lower (pure CLI) |
| Use case | Multi-terminal concurrent | Single-terminal multi-branch |

---

## 7. AI Session Management / AI 会话管理

### 7.1 Create New Session / 创建新会话

```bash
# Create new AI session
giv ai new "Implement user login feature"

# Specify base branch
giv ai new "Implement payment feature" --base feature-branch

# Example output:
# Created AI session: abc12345
#   Description: Implement user login feature
#   Branch: abc12345
#   Worktree: .giv/worktrees/abc12345
#
# To start working:
#   cd /path/to/repo
#   giv branch switch abc12345
#   # Make your changes, then:
#   giv commit -m 'your changes'
```

### 7.2 List All Sessions / 列出所有会话

```bash
# List all active AI sessions
giv ai list

# Example output:
# Active AI Sessions:
# ID       Description          Branch          Status
# ----------------------------------------------------------------------
# abc1234  Implement login      abc12345        active
# def5678  Implement payment    def56789        active
```

### 7.3 Submit Session / 提交会话

```bash
# Submit session changes to parent branch
giv ai submit abc12345 -m "Implement user login feature"

# This operation:
# - Merges current branch commits to parent branch
# - Updates main repository working directory
# - Records operation history
```

### 7.4 Abort Session / 中止会话

```bash
# Abort and discard session
giv ai abort abc12345

# This operation:
# - Discards all uncommitted changes
# - Deletes session branch
# - Can be restored with giv undo
```

### 7.5 Sync Session / 同步会话

```bash
# Sync session with parent branch
giv ai sync abc12345

# This operation:
# - Gets latest changes from parent branch
# - Merges into current session branch
# - Resolves possible conflicts
```

### 7.6 AI Session Workflow / AI 会话工作流

```bash
# 1. Create new session
giv ai new "Implement search feature"

# 2. Start working (auto-switch to session branch)
giv branch switch <session-id>

# 3. Write code
echo "search logic" > search.rs
giv commit -m "Add search functionality"

# 4. Submit to main branch
giv ai submit <session-id> -m "Implement search feature"

# Or abort session (discard changes)
giv ai abort <session-id>
```

---

## 8. Virtual Branches / 虚拟分支

### 8.1 Virtual Branch Concept / 虚拟分支概念

Virtual branches enable file-level isolation using the `-b/--branch` parameter. Each virtual branch has its own independent staging area and commit history, suitable for multi-branch development scenarios.

### 8.2 Using Virtual Branches / 使用虚拟分支

```bash
# Specify virtual branch with -b/--branch flag
giv -b session-a commit -m "Add feature A"

# View status in specific virtual branch
giv -b session-a status

# View log for virtual branch
giv -b session-a log
```

### 8.3 Cross-branch Merge / 跨分支合并

```bash
# In session-b, merge commits from session-a
giv -b session-b merge --source session-a --into session-b
```

### 8.4 Virtual Branch Workflow / 虚拟分支工作流

```bash
# Terminal 1: Work on session-a
giv -b session-a commit -m "Add feature A"

# Terminal 2: Work on session-b (isolated)
giv -b session-b commit -m "Add feature B"

# Merge session-a into session-b
giv -b session-b merge --source session-a --into session-b
```

### 8.5 Branch Isolation / 分支隔离

Each virtual branch maintains:
- **Independent staging area**: Files added in one branch don't appear in others
- **Separate commit history**: Each branch has its own commit chain
- **File-level isolation**: Different branches can modify different parts of the same file

---

## 9. Undo and Redo / 撤销与重做

### 9.1 Undo / 撤销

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
- Abort session

### 9.2 Redo / 重做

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

### Q: How to use worktrees?
```bash
giv worktree start <name>
cd worktrees/<name>
```

### Q: How to use virtual branches?
Use the `-b` or `--branch` flag to specify which virtual branch to use:
```bash
giv -b session-a commit -m "message"
```

### Q: What's the difference between worktree and virtual branch?
- **Worktree**: Physical isolation, each terminal has independent directory
- **Virtual Branch**: Command line isolation, suitable for single-terminal multi-branch

### Q: Is Giv Git-compatible?
Yes, Giv provides a Git compatibility layer for importing and exporting standard Git repositories.

### Q: How long does branch switching take?
Giv uses virtual branch technology, branch switching is instantaneous with no disk operations.

---

## Command Cheat Sheet / 命令速查表

### Basic Commands / 基础命令

| Command | Description |
|---------|-------------|
| `giv init` | Initialize repository |
| `giv status` | View status |
| `giv log` | View log |
| `giv commit -m <msg>` | Commit changes |
| `giv --cwd <path>` | Specify working directory |

### Branch Commands / 分支命令

| Command | Description |
|---------|-------------|
| `giv branch list` | List branches |
| `giv branch create <name>` | Create branch |
| `giv branch switch <name>` | Switch branch |
| `giv branch delete <name>` | Delete branch |
| `giv diff <b1> <b2>` | Compare branches |

### Merge Commands / 合并命令

| Command | Description |
|---------|-------------|
| `giv merge --source <branch>` | Merge from source branch |
| `giv merge --source <src> --into <target>` | Cross-branch merge |
| `giv merge --resolve ours/theirs` | Resolve all conflicts |
| `giv abort` | Abort merge |

### Worktree Commands / 工作树命令

| Command | Description |
|---------|-------------|
| `giv worktree start <name>` | Create worktree |
| `giv worktree list` | List worktrees |
| `giv worktree finish <name>` | Finish worktree |
| `giv worktree clean` | Clean orphaned worktrees |

### AI Session Commands / AI 会话命令

| Command | Description |
|---------|-------------|
| `giv ai new <desc>` | Create new session |
| `giv ai list` | List all sessions |
| `giv ai submit <id> -m <msg>` | Submit session |
| `giv ai abort <id>` | Abort session |
| `giv ai sync <id>` | Sync session |

### Virtual Branch Commands / 虚拟分支命令

| Command | Description |
|---------|-------------|
| `giv -b <name> status` | View branch status |
| `giv -b <name> commit -m <msg>` | Commit to branch |
| `giv -b <name> merge --source <src> --into <target>` | Merge branch |

### Other Commands / 其他命令

| Command | Description |
|---------|-------------|
| `giv undo` | Undo operation |
| `giv redo` | Redo operation |

---

*Document Version: v0.5.1*
*Last Updated: 2026-04-30*
