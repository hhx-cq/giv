# Giv 使用指南 / Giv User Guide

> 本文档提供 Giv 版本控制系统的完整使用说明。

## 目录 / Table of Contents

1. [快速开始](#1-快速开始)
2. [基础命令](#2-基础命令)
3. [分支操作](#3-分支操作)
4. [合并操作](#4-合并操作)
5. [冲突解决](#5-冲突解决)
6. [虚拟分支](#6-虚拟分支)
7. [撤销与重做](#7-撤销与重做)

---

## 1. 快速开始 / Quick Start

### 1.1 初始化仓库 / Initialize Repository

```bash
# 在当前目录初始化
giv init

# 在指定目录初始化
giv init /path/to/project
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
giv merge feature-branch

# 指定目标分支
giv merge feature-branch --into main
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
# 使用 "ours"（当前分支）版本解决
giv merge feature-branch --resolve conflicting-file.txt --strategy ours

# 使用 "theirs"（合并来源分支）版本解决
giv merge feature-branch --resolve conflicting-file.txt --strategy theirs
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

## 6. 虚拟分支 / Virtual Branches

### 6.1 虚拟分支概念 / Virtual Branch Concept

虚拟分支在不创建真实 Git 分支的情况下实现文件级隔离。每个虚拟分支维护独立的提交历史和工作目录状态。

### 6.2 使用虚拟分支 / Using Virtual Branches

```bash
# 使用 -b/--branch 参数指定虚拟分支
giv -b session-a commit -m "Add feature A"

# 查看指定虚拟分支的状态
giv -b session-a status

# 查看虚拟分支的日志
giv -b session-a log
```

### 6.3 跨分支合并 / Cross-branch Merge

```bash
# 在 session-b 中合并 session-a 的提交
giv -b session-b merge --source session-a
```

### 6.4 虚拟分支工作流 / Virtual Branch Workflow

```bash
# 终端 1: 在 session-a 中工作
giv -b session-a add feature_a.txt
giv -b session-a commit -m "Add feature A"

# 终端 2: 在 session-b 中工作（隔离）
giv -b session-b add feature_b.txt
giv -b session-b commit -m "Add feature B"

# 将 session-a 合并到 session-b
giv -b session-b merge --source session-a
```

### 6.5 分支隔离 / Branch Isolation

每个虚拟分支维护：
- **独立的暂存区**：在一个分支暂存的文件不会出现在其他分支
- **独立的提交历史**：每个分支有自己独立的提交链
- **文件级隔离**：不同分支可以修改同一文件的不同部分

---

## 7. 撤销与重做 / Undo and Redo

### 7.1 撤销 / Undo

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

### 7.2 重做 / Redo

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

### Q: 如何使用虚拟分支？
使用 `-b` 或 `--branch` 参数指定虚拟分支：
```bash
giv -b session-a commit -m "message"
```

### Q: Giv 是否兼容 Git？
是的，Giv 提供了 Git 兼容层，可以导入和导出标准 Git 仓库。

### Q: 分支切换需要多长时间？
Giv 使用虚拟分支技术，分支切换是即时完成的，无需磁盘操作。

---

## 命令速查表 / Command Cheat Sheet

| 命令 | 说明 |
|------|------|
| `giv init` | 初始化仓库 |
| `giv status` | 查看状态 |
| `giv log` | 查看日志 |
| `giv commit -m <msg>` | 提交更改 |
| `giv branch list` | 列出分支 |
| `giv branch create <name>` | 创建分支 |
| `giv branch switch <name>` | 切换分支 |
| `giv branch delete <name>` | 删除分支 |
| `giv diff <b1> <b2>` | 对比分支 |
| `giv merge <branch>` | 合并分支 |
| `giv merge --source <branch>` | 从虚拟分支合并 |
| `giv conflict` | 查看冲突 |
| `giv abort` | 放弃合并 |
| `giv undo` | 撤销操作 |
| `giv redo` | 重做操作 |
| `giv -b <name> <cmd>` | 使用虚拟分支 |

### 虚拟分支示例 / Virtual Branch Examples

| 命令 | 说明 |
|------|------|
| `giv -b session-a status` | 查看 session-a 的状态 |
| `giv -b session-a commit -m "msg"` | 提交到 session-a |
| `giv -b session-b merge --source session-a` | 将 session-a 合并到 session-b |

---

*文档版本: v0.4.0*
*最后更新: 2026-04-28*
