# 星布谷地 · 精简版启动器 · 锚点

**版本锚点定格：2026-12-04 22:40（构建 `StarryFps.exe` 287,744 字节，单文件，静态 CRT，自带 UAC 提权）**

## 只保留两个功能

| 功能 | 实现 | 验证方式 |
|---|---|---|
| 解帧 | 写 int32 到 `UnityPlayer.dll + 0x1E01E60`（`Application.targetFrameRate` 全局变量），300ms 检查一次 | 游戏内 FPS 从 60 升到 130-160 |
| FOV | 写 float 到每个 Camera 对象的 `+0x188`（`m_FieldOfView`），300ms 检查一次，只写 fov>35° 的相机（跳过 30° 角色预览相机） | 配置 fov=70 → 相机读回 70.000 |

其余功能（镜头偏移、自由镜头、无UI、钩子注入）全部移除。

## 环境锚点（本版本有效）

```
游戏       E:\yuanshen\miHoYo Launcher\games\PetitPlanet Game\PetitPlanet.exe
启动参数   -channel=1 -sub_channel=1 -cps=hyp_mihoyo --game_biz=hyg_cn
Unity      2022.3.43f1 IL2CPP，global-metadata.dat 加密（MHY\x01），Il2CppDumper 不可用

fps 变量   UnityPlayer + 0x1E01E60   (int32)
相机 vtable UnityPlayer + 0x1B07430  (每个版本需重新确认)
相机 fov   Camera + 0x188            (float)
相机 GameObject  Camera + 0x28
```

一次启动通常 3 台相机：UICamera(60°)、Reflect(60°)、角色预览(30°)。UI 画在 UICamera 上，所以
**改 FOV 会等比缩放 HUD**：60° 正常，>70° HUD 出画。这是引擎层的耦合，不是 bug。

## 配置

`%APPDATA%\StarryFps\config.ini`

```
dir=<游戏目录>
fps=240
fov=60
fov_on=0     # 0=不改 FOV（推荐），1=启用
```

## 便携性（新设备直接用）

- 单个 exe，静态 CRT（`-C target-feature=+crt-static`），只依赖 Win8+ x64 系统 DLL
- 启动时自动检测是否管理员，不是则 `ShellExecuteW("runas")` 自提权（游戏进程是提权的，不提权读不了内存）
- 游戏目录自动探测：卸载表 → `HKCU\Software\miHoYo\*` → 磁盘扫描；找不到可手动「浏览」
- 配置写在 `%APPDATA%\StarryFps\config.ini`，换机不需要带任何附加文件
- 界面：微软雅黑 UI，标题 22px 粗体，窗口 580×250（按 DPI 缩放）

## 已排除（不要再试）

- 注入 DLL：反作弊卸载模块 → BEX64 崩
- 外部跳板（私有 RWX 页 / GameAssembly 代码洞 +0x6C719）：执行即 AV
- 高频写 FOV：与游戏插值打架 → 闪烁
- 写相机 Transform 位置（+0x38 / +0x48 / 相机 +0xB8 矩阵）：无任何位移效果
- 相机 cullingMask 候选位清零（+0x38 的 0x0C3C0500、+0x30..0x90）：无效果
- 无UI：游戏自带 —— 按 **C** 即可隐藏 HUD，人物照常跑图，再按恢复

## 工具目录

`work\petitplanet\rust\`：`starryfps_ui`（启动器）、`camlist`（列相机/读 FOV）、`camobj`、`fovdiff`、`pagediff`、`camdiff`（差分，可用但未命中相机位置）
