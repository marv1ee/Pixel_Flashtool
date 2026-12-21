# Pixel Flashtool 2.0

面向 Windows、Linux 与 macOS 的中文终端刷机助手。基于酷安 [@铭灏MarvL05](https://www.coolapk.com/u/1925252) 的 Python 版重写，Rust 版不需要 Python 或 Tk。旧版见 [1.9.4](https://github.com/marv1ee/Pixel_Flashtool/tree/1.9.4)。

**解锁会清除用户数据，刷错镜像可能导致设备无法启动。** 先备份，只连接一台设备。工具检查设备状态与序列号，无法判断文件是否匹配机型、版本、分区或当前槽位。

## 安装和启动

1. 从 [Releases](https://github.com/marv1ee/Pixel_Flashtool/releases) 下载对应压缩包。Windows 和 Linux 选择 x86_64，Mac 的 M 系列选择 arm64，Intel 选择 x86_64。用 SHA256SUMS 校验压缩包，解压到可信目录。程序未经商业代码签名或 Apple 公证。
2. 安装 Google 官方 [SDK Platform-Tools](https://developer.android.com/tools/releases/platform-tools)。将包含 adb 和 fastboot 的 platform-tools 文件夹放在程序旁边，或加入 PATH。也可以设置 ANDROID_PLATFORM_TOOLS 为该文件夹的绝对路径，优先级最高。程序不会修改系统环境变量。
3. Windows 安装厂商 USB 驱动，Linux 配置 udev 权限。系统模式开启 USB 调试并在手机上授权。进入解压目录，用终端运行以下命令。

| 平台 | 只读检测 | 交互菜单 |
| --- | --- | --- |
| Windows PowerShell | `.\pixel-flashtool.exe --check` | `.\pixel-flashtool.exe` |
| Linux / macOS | `./pixel-flashtool --check` | `./pixel-flashtool` |

检测成功表示两个工具可运行。列表为空表示没有检测到设备。ADB 与 Fastboot 对应不同模式。出现 unauthorized 时请在手机上授权。

## 操作

- **1 设备命令** 支持检测、重启、关机、进入 Bootloader 或 Recovery、安装本地 APK 和修改网络检测设置。自定义命令只接受 adb 或 fastboot 开头的指令，按空白分词，不解析引号。请勿执行不明指令。含空格的文件路径请使用专用菜单。
- **3 解锁** 先确认厂商允许 OEM 解锁。Pixel 使用 flashing unlock，Sony 需要官方解锁码。请核对手机上的提示。
- **4 ROM** 遵循具体 ROM 的安装说明。可从系统或 Bootloader 开始写入 boot，也可直接进入 Recovery 的 Apply update from ADB 后选择第 3 项跳过 boot。切换模式后序列号变化会中止流程。
- **5 Boot** 仅写入 boot 分区，支持本地修补镜像。需要 init_boot、vendor_boot 或 recovery 分区的设备请勿使用此流程。
- 文件路径直接粘贴，无需转义空格。执行设备操作前核对序列号和参数，仅输入大写 YES 确认。失败后先检查手机实际状态，已写入内容不会自动回滚。

2.0 移除了旧 HTTP 站点的自动下载、群聊和赞赏跳转。菜单 a 提供官方资源链接。请自行校验 APK、镜像和 ZIP 的来源及完整性。

## 开发

安装稳定版 Rust（已用 1.90 验证）。在仓库根目录运行以下命令，生成的程序位于 target/release。模拟设备集成测试使用 Unix shell，只在 Linux 和 macOS 运行。

```sh
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
```
