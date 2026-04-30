# Giv 使用指南 / Giv User Guide

> 本文档提供 Giv 版本控制系统的完整使用说明。

## 目录 / Table of Contents

1. [快速开始](#1-快速开始)
2. [基础命令](#2-基础命令)
3. [分支操作](#3-分支操作)
4. [合并操作](#4-合并操作)
5. [冲突解决](#5-冲突解决)
6. [工作树 (Worktree)](#6-工作树-worktree)
7. [AI 会话管理](#7-ai-会话管理)
8. [虚拟分支](#8-虚拟分支)
9. [撤销与重做](#9-撤销与重做)

---

## 1. 快速开始 / Quick Start

### 1.1 初始化仓库 / Initialize Repository

```bash
# 在当前目录初始化
giv init

# 在指定目录初始化
giv init /path/to/project

# 指定工作目录（从任意位置指定仓库路径）
giv --cwd /path/to/repo status
```

### 1.2 基本工作流程 / Basic Workflow

```bash
# 1. 创建或修改文件
echo "Hello World" > readme.txt

# 2. 提交更改（自动暂存所有更改）
giv commit -m "Initial commit"

# 3. 查看提交历史
giv log

# 4. 查看当前状态
giv status
```

---

## 2. 基础命令 / Basic Commands

### 2.1 提交 / Commit

```bash
# 提交所有更改
giv commit -m "Your commit message"

# 提交历史会显示在终端
giv log
```

### 2.2 状态查看 / Status

```bash
# 查看工作目录状态
giv status

# 从其他目录查看状态
giv --cwd /path/to/repo status

# 输出示例：
# On branch main
#
# Untracked files:
#   readme.txt
#   src/main.rs
```

### 2.3 日志查看 / Log

```bash
# 查看所有提交历史
giv log

# 限制显示数量
giv log --limit 10
```

---

## 3. 分支操作 / Branch Operations

### 3.1 创建分支 / Create Branch

```bash
# 创建新分支（基于当前分支）
giv branch create feature-branch

# 创建并切换到新分支
giv branch create feature-branch --from main
```

### 3.2 切换分支 / Switch Branch

```bash
# 切换到已有分支
giv branch switch main
giv branch switch feature-branch
```

### 3.3 列出分支 / List Branches

```bash
# 列出所有分支
giv branch list

# 输出示例：
# * main
#   feature-branch
#   test-branch
# (当前分支标有 *)
```

### 3.4 分支对比 / Branch Diff

```bash
# 对比两个分支的差异
giv diff main feature-branch

# 使用分支子命令
giv branch diff main feature-branch
```

### 3.5 删除分支 / Delete Branch

```bash
# 删除分支（如果已合并）
giv branch delete old-branch

# 强制删除分支
giv branch delete feature-branch --force
```

---

## 4. 合并操作 / Merge Operations

### 4.1 基本合并 / Basic Merge

```bash
# 将分支合并到当前分支
giv merge --source feature-branch

# 指定目标分支（跨分支合并）
giv merge --source feature-branch --into main
```

### 4.2 合并类型 / Merge Types

**快速合并 (Fast-forward)**
- 当目标分支没有被修改时使用
- 直接移动分支指针，不创建新提交

**三路合并 (Three-way Merge)**
- 当两个分支都有修改时使用
- 自动检测冲突并报告

### 4.3 查看冲突 / View Conflicts

```bash
# 显示合并冲突
giv conflict --source feature-branch --target main

# 或使用 merge 命令
giv merge feature-branch --show-conflicts
```

---

## 5. 冲突解决 / Conflict Resolution

### 5.1 冲突检测 / Conflict Detection

当合并时出现冲突，Giv 会：
1. 停止合并操作
2. 显示冲突文件列表
3. 提供冲突内容的可视化

### 5.2 解决冲突 / Resolve Conflicts

```bash
# 使用 "ours"（当前分支）版本解决所有冲突
giv merge --resolve ours --source feature-branch --into main

# 使用 "theirs"（合并来源分支）版本解决所有冲突
giv merge --resolve theirs --source feature-branch --into main

# 解决特定文件的冲突
giv merge --resolve-file conflicting-file.txt --strategy ours --source feature-branch --into main
```

### 5.3 放弃合并 / Abort Merge

```bash
# 放弃当前合并操作，恢复到合并前的状态
giv abort
```

### 5.4 冲突标记格式 / Conflict Marker Format

冲突文件会显示如下格式：

```text
<<<<<<< main (ours)
当前分支的内容
=======
被合并分支的内容
>>>>>>> feature-branch (theirs)
```

---

## 6. 工作树 (Worktree)

### 6.1 工作树概念 / Worktree Concept

工作树是 Giv 的物理隔离机制，为每个 AI 终端创建完全独立的工作目录。与虚拟分支不同，工作树：
- 每个工作树有独立的 `.giv` 存储
- 完全的文件隔离（物理目录分离）
- 支持真正的多终端并发操作
- 基于 Git Worktree 理念但更加强大

### 6.2 创建工作树 / Create Worktree

```bash
# 创建基于 main 分支的工作树
giv worktree start session-a

# 创建基于指定分支的工作树
giv worktree start session-b --base feature-branch

# 进入工作树目录
cd worktrees/session-a
```

### 6.3 列出工作树 / List Worktrees

```bash
# 列出所有工作树
giv worktree list

# 输出示例：
# Giv Worktrees in /path/to/repo:
#
#   session-a -> "/path/to/repo/worktrees/session-a" [main]
#   session-b -> "/path/to/repo/worktrees/session-b" [feature-branch]
```

### 6.4 完成工作树 / Finish Worktree

```bash
# 完成工作树并合并到主仓库
giv worktree finish session-a

# 完成后：
# - 自动检测冲突
# - 复制工作树文件到主仓库
# - 暂存所有更改
# - 清理工作树元数据
```

### 6.5 清理孤立工作树 / Clean Orphaned Worktrees

```bash
# 清理孤立的工作树目录
giv worktree clean
```

### 6.6 工作树工作流 / Worktree Workflow

```bash
# 终端 A: 创建并进入工作树
giv worktree start session-a
cd worktrees/session-a
echo "Feature A" > feature_a.txt
giv commit -m "Add feature A"

# 终端 B: 创建另一个工作树
giv worktree start session-b
cd worktrees/session-b
echo "Feature B" > feature_b.txt
giv commit -m "Add feature B"

# 完成 session-a 并合并
cd /path/to/main-repo
giv worktree finish session-a
giv commit -m "Merge feature A"
```

### 6.7 工作树 vs 虚拟分支

| 特性 | 工作树 (Worktree) | 虚拟分支 (-b) |
|------|------------------|--------------|
| 隔离方式 | 物理目录分离 | 命令行参数隔离 |
| 存储 | 独立 .giv 目录 | 共享 .giv 目录 |
| 多终端支持 | ✅ 完美支持 | ⚠️ 需环境变量 |
| 切换速度 | 需 cd 命令 | 毫秒级 |
| 复杂度 | 较高（目录管理） | 较低（纯命令行） |
| 适用场景 | 多终端并发 | 单终端多分支 |

---

## 7. AI 会话管理 / AI Session Management

### 7.1 创建新会话 / Create New Session

```bash
# 创建新 AI 会话
giv ai new "实现用户登录功能"

# 指定基于的分支
giv ai new "实现支付功能" --base feature-branch

# 输出示例：
# Created AI session: abc12345
#   Description: 实现用户登录功能
#   Branch: abc12345
#   Worktree: .giv/worktrees/abc12345
#
# To start working:
#   cd /path/to/repo
#   giv branch switch abc12345
#   # Make your changes, then:
#   giv commit -m 'your changes'
```

### 7.2 列出所有会话 / List All Sessions

```bash
# 列出所有活动的 AI 会话
giv ai list

# 输出示例：
# Active AI Sessions:
# ID       Description          Branch          Status
# ----------------------------------------------------------------------
# abc1234  实现用户登录功能      abc12345        active
# def5678  实现支付功能          def56789        active
```

### 7.3 提交会话 / Submit Session

```bash
# 提交会话更改到父分支
giv ai submit abc12345 -m "实现用户登录功能"

# 此操作：
# - 将当前分支的提交合并到父分支
# - 更新主仓库的工作目录
# - 记录操作历史
```

### 7.4 中止会话 / Abort Session

```bash
# 中止并丢弃会话
giv ai abort abc12345

# 此操作：
# - 丢弃所有未提交的更改
# - 删除会话分支
# - 可通过 giv undo 恢复
```

### 7.5 同步会话 / Sync Session

```bash
# 同步会话与父分支
giv ai sync abc12345

# 此操作：
# - 获取父分支的最新更改
# - 合并到当前会话分支
# - 解决可能的冲突
```

### 7.6 AI 会话工作流 / AI Session Workflow

```bash
# 1. 创建新会话
giv ai new "实现搜索功能"

# 2. 开始工作（自动切换到会话分支）
giv branch switch <session-id>

# 3. 编写代码
echo "search logic" > search.rs
giv commit -m "Add search functionality"

# 4. 提交到主分支
giv ai submit <session-id> -m "实现搜索功能"

# 或者中止会话（放弃更改）
giv ai abort <session-id>
```

---

## 8. 虚拟分支 / Virtual Branches

### 8.1 虚拟分支概念 / Virtual Branch Concept

虚拟分支通过 `-b/--branch` 参数实现文件级隔离。每个虚拟分支拥有独立的暂存区和提交历史，适合多分支开发场景。

### 8.2 使用虚拟分支 / Using Virtual Branches

```bash
# 使用 -b/--branch 参数指定虚拟分支
giv -b session-a commit -m "Add feature A"

# 查看指定虚拟分支的状态
giv -b session-a status

# 查看虚拟分支的日志
giv -b session-a log
```

### 8.3 跨分支合并 / Cross-branch Merge

```bash
# 在 session-b 中合并 session-a 的提交
giv -b session-b merge --source session-a --into session-b
```

### 8.4 虚拟分支工作流 / Virtual Branch Workflow

```bash
# 终端 1: 在 session-a 中工作
giv -b session-a commit -m "Add feature A"

# 终端 2: 在 session-b 中工作（隔离）
giv -b session-b commit -m "Add feature B"

# 将 session-a 合并到 session-b
giv -b session-b merge --source session-a --into session-b
```

### 8.5 分支隔离 / Branch Isolation

每个虚拟分支维护：
- **独立的暂存区**：在一个分支暂存的文件不会出现在其他分支
- **独立的提交历史**：每个分支有自己独立的提交链
- **文件级隔离**：不同分支可以修改同一文件的不同部分

---

## 9. 撤销与重做 / Undo and Redo

### 9.1 撤销 / Undo

```bash
# 撤销上一个操作
giv undo
```

可撤销的操作：
- 创建提交
- 创建分支
- 切换分支
- 合并操作
- 解决冲突
- 中止会话

### 9.2 重做 / Redo

```bash
# 重做上一个撤销的操作
giv redo
```

---

## 常见问题 / FAQ

### Q: 如何查看帮助？
```bash
giv --help
giv <command> --help
```

### Q: 如何使用工作树？
```bash
giv worktree start <name>
cd worktrees/<name>
```

### Q: 如何使用虚拟分支？
使用 `-b` 或 `--branch` 参数指定虚拟分支：
```bash
giv -b session-a commit -m "message"
```

### Q: 工作树和虚拟分支有什么区别？
- **工作树**：物理隔离，每个终端有独立目录
- **虚拟分支**：命令行隔离，适合单终端多分支

### Q: Giv 是否兼容 Git？
是的，Giv 提供了 Git 兼容层，可以导入和导出标准 Git 仓库。

### Q: 分支切换需要多长时间？
Giv 使用虚拟分支技术，分支切换是即时完成的，无需磁盘操作。

---

## 命令速查表 / Command Cheat Sheet

### 基础命令

| 命令 | 说明 |
|------|------|
| `giv init` | 初始化仓库 |
| `giv status` | 查看状态 |
| `giv log` | 查看日志 |
| `giv commit -m <msg>` | 提交更改 |
| `giv --cwd <path>` | 指定工作目录 |

### 分支命令

| 命令 | 说明 |
|------|------|
| `giv branch list` | 列出分支 |
| `giv branch create <name>` | 创建分支 |
| `giv branch switch <name>` | 切换分支 |
| `giv branch delete <name>` | 删除分支 |
| `giv diff <b1> <b2>` | 对比分支 |

### 合并命令

| 命令 | 说明 |
|------|------|
| `giv merge --source <branch>` | 从源分支合并 |
| `giv merge --source <src> --into <target>` | 跨分支合并 |
| `giv merge --resolve ours/theirs` | 解决所有冲突 |
| `giv abort` | 放弃合并 |

### 工作树命令

| 命令 | 说明 |
|------|------|
| `giv worktree start <name>` | 创建工作树 |
| `giv worktree list` | 列出工作树 |
| `giv worktree finish <name>` | 完成工作树 |
| `giv worktree clean` | 清理孤立工作树 |

### AI 会话命令

| 命令 | 说明 |
|------|------|
| `giv ai new <desc>` | 创建新会话 |
| `giv ai list` | 列出所有会话 |
| `giv ai submit <id> -m <msg>` | 提交会话 |
| `giv ai abort <id>` | 中止会话 |
| `giv ai sync <id>` | 同步会话 |

### 虚拟分支命令

| 命令 | 说明 |
|------|------|
| `giv -b <name> status` | 查看分支状态 |
| `giv -b <name> commit -m <msg>` | 提交到分支 |
| `giv -b <name> merge --source <src> --into <target>` | 合并分支 |

### 其他命令

| 命令 | 说明 |
|------|------|
| `giv undo` | 撤销操作 |
| `giv redo` | 重做操作 |

---

*文档版本: v0.5.1*
*最后更新: 2026-04-30*
