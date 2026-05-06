# 虚拟分支与工作树隔离测试流程

## 测试目标

验证 Giv 的两种隔离机制：
1. **虚拟分支 (Virtual Branches)**：通过独立工作目录实现隔离
2. **工作树 (Worktrees)**：通过物理目录实现完全隔离

---

## 核心概念

### 虚拟分支隔离（新方案）
每个虚拟分支有独立的工作目录，位于 `.giv/virtual-branches/<branch>/`。

```
仓库根目录/
├── .giv/
│   └── virtual-branches/
│       ├── session-a/        # session-a 的工作目录
│       │   ├── README.md
│       │   └── feature_a.txt
│       └── session-b/        # session-b 的工作目录
│           ├── README.md
│           └── feature_b.txt
├── README.md                  # 主工作区文件
└── ...
```

**使用方式**：
```powershell
# 方式1：cd 到虚拟分支目录（推荐）
cd .giv/virtual-branches/session-a
giv status
giv commit -m "session-a work"

# 方式2：使用 --cwd 参数（不切换当前目录）
giv --cwd .giv/virtual-branches/session-a status
```

**Shell 集成（自动 cd）**：

如果使用 PowerShell，可以配置一个 `giv` 函数来自动切换目录：

```powershell
# 将以下内容添加到 PowerShell profile (~/.config/powershell/Microsoft.PowerShell_profile.ps1)
function giv {
    $output = & D:\giv\target\release\giv.exe @args 2>&1
    $cdMatch = $output | Select-String -Pattern '## GIV_CD: (.+)' | ForEach-Object { $_.Matches.Groups[1].Value }
    if ($cdMatch) {
        Set-Location $cdMatch
    }
    $output | Select-String -Pattern '^((?!## GIV_CD:).)*$' | ForEach-Object { $_.Line }
}
```

配置后，`giv -b session-a status` 会自动切换到虚拟分支目录。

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

## 第一部分：虚拟分支隔离测试（新方案）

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

### 测试 1.3：创建并使用 session-a 虚拟分支

```powershell
# 使用 -b 参数创建虚拟分支（仅创建，不会自动切换目录）
giv -b session-a status
# 这会：
# 1. 创建 session-a 分支（基于当前分支）
# 2. 创建 .giv/virtual-branches/session-a/ 工作目录
# 3. 输出 GIV_CD 序列（需配置 shell 集成才能自动 cd）

# 手动 cd 进入虚拟分支工作目录
cd .giv/virtual-branches/session-a

# 添加文件到 session-a 工作目录
echo "Feature A" > feature_a.txt

# 查看状态（应该显示 On branch session-a）
giv status

# 提交
giv commit -m "Add feature_a.txt"

# 查看文件列表
Get-ChildItem
# 预期：README.md + feature_a.txt
```

**提示**：如果配置了 shell 集成函数，`giv -b session-a` 会自动 cd 到虚拟分支目录。

```powershell
# 如果已配置 shell 集成，可以直接使用：
giv -b session-a status
# 自动进入虚拟分支目录
```
```

### 测试 1.4：创建并使用 session-b 虚拟分支（验证隔离）

```powershell
# 返回仓库根目录（使用绝对路径或确保当前在仓库根目录）
# 方法1: 使用绝对路径
cd D:\giv-virtual-test

# 方法2: 如果当前在 .giv/virtual-branches/session-a/
cd ../../..

# 创建 session-b 虚拟分支（需要手动 cd 进入工作目录）
giv -b session-b status

# 手动 cd 进入虚拟分支工作目录
cd .giv/virtual-branches/session-b

# 查看状态（应该显示 On branch session-b，且工作区干净）
giv status

# 查看文件列表（应该只有 README.md，没有 feature_a.txt）
Get-ChildItem
# 预期：只有 README.md

# 添加 session-b 专属文件
echo "Feature B" > feature_b.txt
giv commit -m "Add feature_b.txt"

# 验证 session-b 文件
Get-ChildItem
# 预期：README.md + feature_b.txt（没有 feature_a.txt）
```

### 测试 1.5：往返验证隔离

```powershell
# 返回仓库根目录
cd D:\giv-virtual-test

# 切换到 session-a（需要手动 cd 进入虚拟分支目录）
cd .giv/virtual-branches/session-a
Get-ChildItem
# 预期：README.md + feature_a.txt（没有 feature_b.txt）

# 切换到 session-b（需要手动 cd）
cd D:/giv-virtual-test/.giv/virtual-branches/session-b
Get-ChildItem
# 预期：README.md + feature_b.txt（没有 feature_a.txt）

# 或从任意位置使用 --cwd 参数（无需切换目录）
cd D:\giv-virtual-test
giv --cwd .giv/virtual-branches/session-a status
giv --cwd .giv/virtual-branches/session-b status
```

### 测试 1.6：使用 --cwd 参数（不切换目录）

```powershell
# 返回仓库根目录
cd D:\giv-virtual-test

# 使用 --cwd 参数操作 session-a（自动检测虚拟分支）
giv --cwd .giv/virtual-branches/session-a status
# 预期：On branch session-a，显示 feature_a.txt

# 使用 --cwd 参数操作 session-b（自动检测虚拟分支）
giv --cwd .giv/virtual-branches/session-b status
# 预期：On branch session-b，显示 feature_b.txt

# 验证根目录不受任何分支影响
Get-ChildItem
# 预期：只有 README.md 和 .giv/
```

### 测试 1.7：跨分支合并

```powershell
# 在 session-b 中合并 session-a
giv --cwd .giv/virtual-branches/session-b merge --source session-a --into session-b

# 验证合并结果
giv --cwd .giv/virtual-branches/session-b log
# 预期：session-a 的提交也出现在 session-b 的历史中

Get-ChildItem .giv/virtual-branches/session-b/
# 预期：README.md + feature_a.txt + feature_b.txt
```

### 测试 1.8：多终端并发测试与跨分支合并

**测试目标**：验证虚拟分支的多终端隔离和跨分支合并功能。

**场景描述**：
- 两个终端同时操作同一个仓库的不同虚拟分支
- 每个虚拟分支有独立的文件系统视图
- 分支 A 的修改通过 merge 合并到分支 B

#### 步骤 1：创建测试环境（终端1或终端2执行）

```powershell
# 创建测试目录
mkdir test
cd test

# 初始化仓库
giv init

# 创建初始文件
echo "initial content" > test.txt
giv commit -m "Initial commit with test.txt"

# 验证初始状态
Get-ChildItem
# 预期：test.txt
```

#### 步骤 2：终端1创建虚拟分支 a

```powershell
# 终端1：在仓库根目录使用 -b 参数创建虚拟分支 a
cd test
giv -b a status
# 这会：
# 1. 创建分支 a（基于 main）
# 2. 创建 .giv/virtual-branches/a/ 工作目录
# 3. 从 main 的快照填充文件（test.txt）

# 手动 cd 进入虚拟分支工作目录
cd .giv/virtual-branches/a

# 验证当前分支
giv status
# 预期：On branch a

# 验证文件列表（应该只有 test.txt）
Get-ChildItem
# 预期：test.txt

# 创建分支 a 的专属文件
echo "file from branch a" > a.txt
giv commit -m "Add a.txt in branch a"

# 验证文件列表
Get-ChildItem
# 预期：test.txt + a.txt
```

#### 步骤 3：终端2创建虚拟分支 b

```powershell
# 终端2：新开终端，进入同一仓库，使用 -b 参数创建虚拟分支 b
cd test
giv -b b status
# 这会创建分支 b

# 手动 cd 进入虚拟分支工作目录
cd .giv/virtual-branches/b

# 验证当前分支
giv status
# 预期：On branch b

# 验证文件列表（应该只有 test.txt，没有 a.txt）
Get-ChildItem
# 预期：test.txt（没有 a.txt！）

# 创建分支 b 的专属文件
echo "file from branch b" > b.txt
giv commit -m "Add b.txt in branch b"

# 验证文件列表
Get-ChildItem
# 预期：test.txt + b.txt（没有 a.txt！）
```

#### 步骤 4：验证文件级隔离

```powershell
# 终端1：验证分支 a 未受分支 b 影响
cd test
cd .giv/virtual-branches/a
Get-ChildItem
# 预期：test.txt + a.txt（没有 b.txt！）

# 终端2：验证分支 b 未受分支 a 影响
cd test
cd .giv/virtual-branches/b
Get-ChildItem
# 预期：test.txt + b.txt（没有 a.txt！）

# 或使用 --cwd 参数验证
giv --cwd .giv/virtual-branches/a status
giv --cwd .giv/virtual-branches/b status
```

#### 步骤 5：终端2将分支 a 的修改合并到分支 b

```powershell
# 终端2：在分支 b 中合并分支 a
cd test
cd .giv/virtual-branches/b
giv merge --source a --into b

# 验证合并结果
Get-ChildItem
# 预期：test.txt + a.txt + b.txt（三个文件都存在！）

# 查看提交历史
giv log
# 预期：包含分支 a 的提交 "Add a.txt in branch a"
```

#### 步骤 6：验证合并后分支 a 保持不变

```powershell
# 终端1：验证分支 a 仍然独立
cd test
cd .giv/virtual-branches/a
Get-ChildItem
# 预期：test.txt + a.txt（仍然没有 b.txt！）

giv log
# 预期：不包含分支 b 的提交
```

**预期结果汇总**：

| 步骤 | 分支 | 文件列表 | 说明 |
|------|------|----------|------|
| 初始 | main | test.txt | 基础文件 |
| 步骤2后 | a | test.txt, a.txt | 分支a添加文件 |
| 步骤3后 | b | test.txt, b.txt | 分支b看不到a.txt，创建b.txt |
| 步骤4 | a | test.txt, a.txt | 分支a看不到b.txt（隔离验证） |
| 步骤4 | b | test.txt, b.txt | 分支b看不到a.txt（隔离验证） |
| 步骤5后 | b | test.txt, a.txt, b.txt | 合并后分支b包含所有文件 |
| 步骤6 | a | test.txt, a.txt | 合并不影响源分支a |

**关键验证点**：
1. ✅ 文件级隔离：a.txt 和 b.txt 在各自分支创建时互不可见
2. ✅ 真实目录隔离：物理文件系统层面隔离，不是逻辑视图
3. ✅ 跨分支合并：`giv merge --source a --into b` 成功将 a.txt 带入分支 b
4. ✅ 源分支不变：合并后分支 a 保持独立，不受分支 b 影响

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
cd ../..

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
cd ../..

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

### 虚拟分支测试结果（新方案）

| 操作 | session-a 工作目录 | session-b 工作目录 |
|------|-------------------|-------------------|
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

### 虚拟分支（新方案）

```powershell
# 方式1：使用 -b 参数创建/进入虚拟分支（推荐）
giv -b session-a status          # 创建并进入 session-a
giv -b session-a commit -m "work" # 在 session-a 提交
giv -b session-a log             # 查看 session-a 历史

# 方式2：创建后通过 cd 进入（适用于已创建的虚拟分支）
cd .giv/virtual-branches/session-a
giv status
giv commit -m "session-a work"

# 方式3：使用 --cwd 参数（无需切换当前目录）
giv --cwd .giv/virtual-branches/session-a status
giv --cwd .giv/virtual-branches/session-a commit -m "work"

# 合并分支
giv -b session-b merge --source session-a --into session-b
# 或
giv --cwd .giv/virtual-branches/session-b merge --source session-a --into session-b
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

# 指定虚拟分支工作目录
giv --cwd .giv/virtual-branches/session-a status
```

---

## 预期测试结果

### 成功标准

1. **虚拟分支隔离（新方案）**
   - 每个虚拟分支有独立的工作目录（`.giv/virtual-branches/<branch>/`）
   - `cd` 到该目录后，`giv status` 自动显示正确的分支名
   - 不同分支的工作目录文件完全隔离
   - 合并操作不影响源分支
   - `--cwd` 参数可以替代 `cd`

2. **工作树隔离**
   - 每个工作树有独立的 `.giv` 目录
   - 不同工作树的文件完全隔离
   - 完成工作树后文件合并到主仓库

### 失败表现

1. **虚拟分支**
   - 文件互相可见
   - 提交混淆
   - 分支检测失败（显示错误的分支名）

2. **工作树**
   - 工作树共享主仓库存储
   - 文件未正确隔离
   - 完成操作失败

---

## 两种隔离机制对比

| 特性 | 虚拟分支 (独立工作目录) | 工作树 (worktree) |
|------|----------------------|-----------------|
| 隔离级别 | 目录级（独立工作目录） | 目录级（独立 .giv） |
| 存储 | 共享 .giv | 独立 .giv |
| 切换方式 | `cd` 或 `--cwd` | `cd` 到工作树目录 |
| 多终端支持 | ✅ 原生支持 | ✅ 原生支持 |
| 适用场景 | 多终端并发开发 | 需要完全独立存储的场景 |
| 创建速度 | 快（只需创建目录） | 较慢（需复制 .giv） |

---

## 清理测试环境

```powershell
# 返回项目根目录（PowerShell）
cd ..

# 删除测试目录
Remove-Item -Recurse -Force giv-virtual-test
Remove-Item -Recurse -Force giv-worktree-test
Remove-Item -Recurse -Force test

# 如果使用 cmd
cd ..
rmdir /s /q giv-virtual-test
rmdir /s /q giv-worktree-test
rmdir /s /q test
```

---

## 技术实现说明

### 虚拟分支自动检测原理

1. **`Repository::find()`** 检测当前目录是否在 `.giv/virtual-branches/<branch>/` 内
2. 如果检测到，自动设置：
   - `workdir` = 当前虚拟分支工作目录
   - `virtual_branch` = 分支名
3. 所有文件操作（status、commit、log 等）都基于该工作目录

### 关键代码改动

- `Repository` 新增 `workdir` 字段
- `find()` 自动检测虚拟分支目录
- `stage_all()` 等函数使用 `get_workdir()` 而非仓库根目录
- 修复 `.giv` 路径过滤，避免错误跳过虚拟分支工作目录

---

*测试文档版本: v3.4*
*创建日期: 2026-04-28*
*更新日期: 2026-05-06*
*更新说明:
- 更新为新的"独立工作目录"方案 (v3.0)
- 新增测试 1.9：文件级隔离与跨分支合并测试 (v3.1)
- 修正测试命令：使用 `-b <branch>` 参数创建/进入虚拟分支 (v3.2)
- 修正所有测试中的操作流程：明确 `giv -b` 不会自动切换目录，需要手动 cd (v3.3)
- 合并测试 1.8 和 1.9 为一个综合测试 (v3.4)*
