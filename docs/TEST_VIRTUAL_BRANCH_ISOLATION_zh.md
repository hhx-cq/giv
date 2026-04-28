# 虚拟分支隔离测试流程

## 测试目标

验证 Giv 虚拟分支隔离功能是否正常工作，通过 CLI `-b/--branch` 参数指定虚拟分支，确保各分支的文件更改互不影响。

---

## 核心概念

**虚拟分支隔离**：通过 `-b/--branch` 参数，使不同命令操作不同的分支，实现文件级隔离。

```
命令 1:                    命令 2:
giv -b session-a ...      giv -b session-b ...
├── README.md             ├── README.md
├── feature_a.txt         └── feature_b.txt
└── (session-a 文件)        └── (session-b 文件)
```

---

## 测试步骤

### 第一阶段：基础设置

**步骤 1：创建测试目录并初始化**
```powershell
mkdir giv-isolation-test
cd giv-isolation-test
giv init
```

**步骤 2：创建初始提交**
```powershell
echo "# Giv Test Project" > README.md
giv add README.md
giv commit -m "Initial commit"
```

**步骤 3：创建两个分支**
```powershell
giv branch create session-a
giv branch create session-b
giv branch list
```

---

### 第二阶段：session-a 操作

**步骤 4：使用 `-b session-a` 添加文件**
```powershell
# 添加新文件到 session-a
echo "Feature A" > feature_a.txt
giv -b session-a add feature_a.txt
giv -b session-a commit -m "Add feature_a.txt"
```

**步骤 5：验证 session-a 的状态**
```powershell
giv -b session-a status
Get-ChildItem
```
**预期结果**:
- `giv status` 显示 `feature_a.txt` 已提交
- 文件系统中存在 `README.md` 和 `feature_a.txt`

---

### 第三阶段：session-b 操作

**步骤 6：使用 `-b session-b` 验证隔离**
```powershell
# 验证 session-b 看不到 session-a 的文件
giv -b session-b status
Get-ChildItem
```
**预期结果**:
- `giv status` 显示工作区干净（无更改）
- 文件系统中只有 `README.md`，**没有** `feature_a.txt`

**步骤 7：在 session-b 添加不同文件**
```powershell
echo "Feature B" > feature_b.txt
giv -b session-b add feature_b.txt
giv -b session-b commit -m "Add feature_b.txt"
```

**步骤 8：验证 session-b 的状态**
```powershell
giv -b session-b status
Get-ChildItem
```
**预期结果**:
- `giv status` 显示 `feature_b.txt` 已提交
- 文件系统中存在 `README.md` 和 `feature_b.txt`

---

### 第四阶段：往返验证隔离

**步骤 9：验证 session-a 文件完整**
```powershell
# 验证 session-a 的文件不受影响
giv -b session-a status
Get-ChildItem
```
**预期结果**:
- `README.md` + `feature_a.txt` 存在
- **没有** `feature_b.txt`（session-b 的文件）

**步骤 10：验证 session-b 文件完整**
```powershell
# 验证 session-b 的文件不受影响
giv -b session-b status
Get-ChildItem
```
**预期结果**:
- `README.md` + `feature_b.txt` 存在
- **没有** `feature_a.txt`（session-a 的文件）

---

### 第五阶段：跨分支合并测试

**步骤 11：将 session-a 合并到 session-b**
```powershell
# 在 session-b 中合并 session-a 的提交
giv -b session-b merge --source session-a
```

**步骤 12：验证合并结果**
```powershell
# session-b 应该同步了 session-a 的提交
giv -b session-b log

# 查看 session-a 的文件是否出现在 session-b
Get-ChildItem
```
**预期结果**:
- `giv log` 显示 session-a 的 2 个提交
- 文件系统中存在 `README.md`, `feature_a.txt`, `feature_b.txt`

**步骤 13：验证 session-a 未被修改**
```powershell
# session-a 的提交历史不应被 merge 影响
giv -b session-a log
```
**预期结果**:
- session-a 的提交历史保持不变

---

## 测试结果汇总表

| 操作 | session-a | session-b |
|------|-----------|-----------|
| 初始提交 | README.md | README.md |
| 添加 feature_a.txt | README.md, feature_a.txt | - |
| 添加 feature_b.txt | - | README.md, feature_b.txt |
| 验证 A 完整 | README.md, feature_a.txt ✅ | - |
| 验证 B 完整 | - | README.md, feature_b.txt ✅ |
| 合并 A → B | - | 同步 A 的提交 ✅ |
| 验证 A 未变 | 保持独立 ✅ | - |

---

## 预期测试结果

### 成功标准

如果虚拟分支隔离功能正常工作，你应该看到：

1. **命令结果隔离**
   - `giv -b session-a` 只显示 session-a 相关的文件
   - `giv -b session-b` 只显示 session-b 相关的文件

2. **文件内容不混淆**
   - session-a 只有 README.md + feature_a.txt
   - session-b 只有 README.md + feature_b.txt

3. **提交历史独立**
   - 每个分支的提交记录独立保存
   - 可以分别查看各分支的 log

4. **跨分支合并**
   - `merge --source` 可以同步其他分支的提交
   - 合并不影响源分支

### 失败表现

如果隔离功能有问题，你可能会看到：

1. **文件互相可见**：session-a 能看到 session-b 的文件
2. **提交混淆**：一个分支的提交包含了另一个分支的文件
3. **暂存区冲突**：一个分支 add 的文件出现在另一个分支

---

## 使用方法速查

### Windows PowerShell / Linux/macOS

```powershell
# 基本语法
giv -b <分支名> <命令>

# 常用命令示例
giv -b session-a status      # 查看状态
giv -b session-a add <文件>   # 暂存文件
giv -b session-a commit -m "" # 提交
giv -b session-a log          # 查看日志
giv -b session-a merge --source <源分支>  # 合并

# 不指定分支（使用默认分支）
giv status
giv commit -m ""
```

---

## 进阶测试

### 测试1：检查分支暂存区隔离

```powershell
# session-a 暂存文件
echo "Change A" > test.txt
giv -b session-a add test.txt
giv -b session-a status

# session-b 查看状态
giv -b session-b status
# 预期：不显示 test.txt（因为是 session-a 暂存的）
```

### 测试2：验证合并时不影响源分支

```powershell
# session-a 合并 session-b
giv -b session-a merge --source session-b

# 验证 session-b 未被修改
giv -b session-b log
# 预期：session-b 的历史未被 session-a 的 merge 影响
```

---

## 清理测试环境

```powershell
# 返回项目根目录
cd ..

# 删除测试目录（如果不需要保留）
Remove-Item -Recurse -Force giv-isolation-test
```

---

*测试文档版本: v2.0*
*创建日期: 2026-04-28*
*更新日期: 2026-04-28*
