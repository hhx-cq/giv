# 虚拟分支与工作树隔离测试流程

## 测试目标

验证 Giv 的两种隔离机制：
1. **虚拟分支 (Virtual Branches)**：通过 CLI `-b/--branch` 参数指定
2. **工作树 (Worktrees)**：通过物理目录实现完全隔离

---

## 核心概念

### 虚拟分支隔离
通过 `-b/--branch` 参数，使不同命令操作不同的分支，实现文件级隔离。

```
命令 1:                    命令 2:
giv -b session-a ...      giv -b session-b ...
├── README.md             ├── README.md
├── feature_a.txt         └── feature_b.txt
└── (session-a 文件)        └── (session-b 文件)
```

### 工作树隔离
通过物理目录实现完全隔离，每个工作树有独立的 `.giv` 存储。

```
repository/
├── worktrees/
│   ├── session-a/        # 独立工作树
│   │   ├── .giv/         # 独立存储
│   │   └── ...
│   └── session-b/        # 另一个工作树
│       ├── .giv/
│       └── ...
└── .giv/                 # 主仓库存储
```

---

## 第一部分：虚拟分支隔离测试

### 测试 1.1：基础设置

```powershell
# 创建测试目录并初始化
mkdir giv-virtual-test
cd giv-virtual-test
giv init
```

### 测试 1.2：创建初始提交

```powershell
echo "# Giv Virtual Branch Test" > README.md
giv commit -m "Initial commit"
```

### 测试 1.3：session-a 操作

```powershell
# 添加文件到 session-a
echo "Feature A" > feature_a.txt
giv -b session-a commit -m "Add feature_a.txt"

# 验证 session-a 状态
giv -b session-a status
# 预期：显示 feature_a.txt 已提交

Get-ChildItem
# 预期：README.md + feature_a.txt
```

### 测试 1.4：session-b 验证隔离

```powershell
# 验证 session-b 看不到 session-a 的文件
giv -b session-b status
# 预期：工作区干净

Get-ChildItem
# 预期：只有 README.md，没有 feature_a.txt
```

### 测试 1.5：session-b 添加文件

```powershell
echo "Feature B" > feature_b.txt
giv -b session-b commit -m "Add feature_b.txt"

# 验证 session-b
giv -b session-b status
Get-ChildItem
# 预期：README.md + feature_b.txt
```

### 测试 1.6：往返验证隔离

```powershell
# 验证 session-a 未受影响
giv -b session-a status
Get-ChildItem
# 预期：README.md + feature_a.txt（没有 feature_b.txt）

# 验证 session-b 未受影响
giv -b session-b status
Get-ChildItem
# 预期：README.md + feature_b.txt（没有 feature_a.txt）
```

### 测试 1.7：跨分支合并

```powershell
# 在 session-b 中合并 session-a
giv -b session-b merge --source session-a

# 验证合并结果
giv -b session-b log
Get-ChildItem
# 预期：session-a 的 2 个提交 + README.md + feature_a.txt + feature_b.txt
```

---

## 第二部分：工作树隔离测试

### 测试 2.1：基础设置

```powershell
# 创建测试目录并初始化
mkdir giv-worktree-test
cd giv-worktree-test
giv init
echo "# Main Project" > README.md
giv commit -m "Initial commit"
```

### 测试 2.2：创建第一个工作树

```powershell
# 创建 session-a 工作树
giv worktree start session-a

# 查看工作树列表
giv worktree list
# 预期：显示 session-a -> worktrees/session-a
```

### 测试 2.3：在工作树中操作

```powershell
# 进入工作树目录
cd worktrees/session-a

# 验证独立存储
Test-Path .giv
# 预期：True（工作树有独立的 .giv 目录）

# 添加文件
echo "Session A Feature" > session_a_feature.txt
giv commit -m "Add session-a feature"

# 验证文件
Get-ChildItem
# 预期：README.md + session_a_feature.txt
```

### 测试 2.4：创建第二个工作树

```powershell
# 返回主仓库（PowerShell）
cd ..\..

# 创建另一个工作树
giv worktree start session-b

# 进入工作树
cd worktrees/session-b

# 验证隔离
Test-Path .giv
Get-ChildItem
# 预期：只有 README.md（没有 session-a 的文件）
```

### 测试 2.5：在 session-b 添加文件

```powershell
echo "Session B Feature" > session_b_feature.txt
giv commit -m "Add session-b feature"

Get-ChildItem
# 预期：README.md + session_b_feature.txt
```

### 测试 2.6：验证主仓库状态

```powershell
# 返回主仓库
cd ..\..

# 验证主仓库没有工作树的文件
Get-ChildItem
# 预期：只有 README.md + .giv + worktrees/

# 查看工作树列表
giv worktree list
# 预期：显示 session-a 和 session-b
```

### 测试 2.7：完成工作树

```powershell
# 完成 session-a 工作树
giv worktree finish session-a

# 验证文件已合并到主仓库
Get-ChildItem
# 预期：README.md + session_a_feature.txt

# 提交合并
giv commit -m "Merge session-a changes"
```

---

## 测试结果汇总表

### 虚拟分支测试结果

| 操作 | session-a | session-b |
|------|-----------|-----------|
| 初始提交 | README.md | README.md |
| 添加 feature_a.txt | README.md, feature_a.txt | - |
| 添加 feature_b.txt | - | README.md, feature_b.txt |
| 验证 A 完整 | README.md, feature_a.txt ✅ | - |
| 验证 B 完整 | - | README.md, feature_b.txt ✅ |
| 合并 A → B | - | 同步 A 的提交 ✅ |
| 验证 A 未变 | 保持独立 ✅ | - |

### 工作树测试结果

| 操作 | 主仓库 | session-a | session-b |
|------|--------|-----------|-----------|
| 初始提交 | README.md | - | - |
| session-a 工作 | - | README.md + session_a.txt | - |
| session-b 工作 | - | - | README.md + session_b.txt |
| 完成 session-a | README.md + session_a.txt | - | 保持独立 |
| 完成 session-b | 全部文件 | - | - |

---

## 使用方法速查

### 虚拟分支

```powershell
# 基本语法
giv -b <分支名> <命令>

# 常用命令
giv -b session-a status        # 查看状态
giv -b session-a commit -m "" # 自动暂存并提交
giv -b session-a log          # 查看日志
giv -b session-a merge --source <源分支>  # 合并
```

### 工作树

```powershell
# 创建工作树
giv worktree start <name>           # 基于 main
giv worktree start <name> --base <branch>  # 基于指定分支

# 列出工作树
giv worktree list

# 完成工作树
giv worktree finish <name>

# 清理孤立目录
giv worktree clean
```

### --cwd 选项

```powershell
# 从任意位置指定仓库
giv --cwd /path/to/repo status
giv --cwd /path/to/repo log
```

---

## 预期测试结果

### 成功标准

1. **虚拟分支隔离**
   - `giv -b session-a` 只显示 session-a 相关的文件
   - `giv -b session-b` 只显示 session-b 相关的文件
   - 合并操作不影响源分支

2. **工作树隔离**
   - 每个工作树有独立的 `.giv` 目录
   - 不同工作树的文件完全隔离
   - 完成工作树后文件合并到主仓库

### 失败表现

1. **虚拟分支**
   - 文件互相可见
   - 提交混淆
   - 暂存区冲突

2. **工作树**
   - 工作树共享主仓库存储
   - 文件未正确隔离
   - 完成操作失败

---

## 清理测试环境

```powershell
# 返回项目根目录
cd ..

# 删除测试目录
Remove-Item -Recurse -Force giv-virtual-test
Remove-Item -Recurse -Force giv-worktree-test
```

---

## 两种隔离机制对比

| 特性 | 虚拟分支 (-b) | 工作树 (worktree) |
|------|-------------|-----------------|
| 隔离级别 | 文件级 | 目录级 |
| 存储 | 共享 .giv | 独立 .giv |
| 切换速度 | 毫秒级 | 需 cd |
| 多终端支持 | ⚠️ 需配置 | ✅ 原生支持 |
| 适用场景 | 单终端多分支 | 多终端并发 |

---

*测试文档版本: v2.1*
*创建日期: 2026-04-28*
*更新日期: 2026-04-29*
