# StarryFps · 星布谷地 启动器

给《星布谷地》(PetitPlanet / miHoYo) 的轻量启动器：**解帧 240 + FOV 调节**。

## 功能

| 功能 | 说明 |
|---|---|
| 找目录 / 启动游戏 | 自动探测安装目录，直接拉起 `PetitPlanet.exe`，不经 miHoYo 启动器 |
| 解帧 | 写 `Application.targetFrameRate`，目标帧率 1–9999 |
| FOV | 参数级 hook `Camera::SetFieldOfView`，1–179（超限自动夹到 179），零闪烁 |

HUD 不受 FOV 影响：hook 只覆盖世界相机的 fov 参数，UI 相机不动。

## 使用

1. 下载 `StarryFps.exe`（单文件，无需安装）
2. 双击运行（会自动请求管理员权限，因为游戏进程是提权的）
3. 选游戏目录 → 设目标帧率 → 需要时勾选 FOV 并填数值

配置保存在 `%APPDATA%\StarryFps\config.ini`。

## 技术要点

- `Application.targetFrameRate` 全局：`UnityPlayer.dll + 0x1E01E60`（int32）
- `Camera::SetFieldOfView(this=RCX, fov=XMM1)`：`UnityPlayer.dll + 0x343DA0`
- 做法：在游戏进程里分配跳板，把入口写成 `FF 25`，跳板中 `movd xmm1, 目标值` 后执行原 20 字节再跳回
- 跳板里**不要**加任何"捕获指针"的写内存指令，是历次崩溃的根源

详见 `ANCHOR.md`。

## 构建

需要 Rust（stable，x86_64-pc-windows-msvc）：

```bash
set RUSTFLAGS=-C target-feature=+crt-static
cargo build --release
```

产物 `target/release/StarryFps.exe` 为单文件（静态 CRT）。

## 说明

仅用于本地学习与单机体验调整。游戏更新后偏移量可能变化，需重新定位。

## 已知问题

FOV 的跳板分配在私有可执行页上。实测该游戏的反作弊会周期性回收这类页，回收后游戏调用 Camera::SetFieldOfView 会跳进失效页导致崩溃（事件日志表现为 unknown 模块 + 页对齐地址）。

因此：
- 启动器默认不开启 FOV，需要时手动勾选
- 开启 FOV 后属于实验性使用，长时间挂机有崩溃概率
- 彻底解法是把跳板放进 GameAssembly 的 .text 代码洞（0x6C719），尚未验证通过

## FOV 稳定性结论（2026-12-05）

两种跳板位置都实测失败：

| 跳板位置 | 结果 |
|---|---|
| 私有可执行页（VirtualAllocEx） | 运行数分钟~数十分钟后被回收，执行时 AV（事件日志：unknown 模块 + 页对齐地址） |
| GameAssembly .text 代码洞（+0x6C719） | 能写入、能读回，但一执行就 AV（该页不可执行） |

结论：本作的 FOV 无法长期稳定。界面已在 FOV 输入框下方标注「不建议使用，实验功能容易崩」，且默认关闭。

解帧不受影响：写 Application.targetFrameRate，不涉及可执行页，长期稳定。
