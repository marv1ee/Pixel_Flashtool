use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::Command,
};

type Result<T> = std::result::Result<T, String>;

fn ask(prompt: &str) -> Result<String> {
    print!("{prompt} › ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    if io::stdin()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?
        == 0
    {
        std::process::exit(0);
    }
    Ok(line.trim().to_owned())
}

fn tool(name: &str) -> Command {
    let exe = format!("{name}{}", env::consts::EXE_SUFFIX);
    let dir = env::var_os("ANDROID_PLATFORM_TOOLS")
        .map(PathBuf::from)
        .or_else(|| {
            env::current_exe()
                .ok()?
                .parent()
                .map(|p| p.join("platform-tools"))
                .filter(|p| p.join(&exe).is_file())
        });
    Command::new(dir.map_or_else(|| PathBuf::from(&exe), |p| p.join(&exe)))
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status().map_err(|e| {
        format!(
            "无法启动 {:?}，请检查安装路径和权限。{e}",
            cmd.get_program()
        )
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("命令失败 ({status})，已停止"))
    }
}

fn target(list: &str, state: &str) -> Result<String> {
    let mut rows = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("List of devices attached"));
    let row = rows.next().ok_or("没有设备，请检查 USB、驱动与设备模式")?;
    if rows.next().is_some() {
        return Err("请只连接一台设备".into());
    }
    let mut fields = row.split_whitespace();
    let serial = fields.next().unwrap_or_default();
    if fields.next() != Some(state) || serial.contains('?') || serial.is_empty() {
        return Err(format!("需要 {state} 状态，当前为 {row}"));
    }
    Ok(serial.into())
}

fn device(name: &str, state: &str) -> Result<String> {
    let out = tool(name)
        .arg("devices")
        .output()
        .map_err(|e| format!("无法运行 {name}，请安装 Platform-Tools。{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{name} devices 失败：{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    target(&String::from_utf8_lossy(&out.stdout), state)
}

fn execute(name: &str, args: &[&str], expected: Option<&str>) -> Result<String> {
    let state = match (name, args.first()) {
        ("fastboot", _) => "fastboot",
        (_, Some(&"sideload")) => "sideload",
        _ => "device",
    };
    let id = device(name, state)?;
    if expected.is_some_and(|s| s != id) {
        return Err("设备序列号改变，流程已停止".into());
    }
    if args.starts_with(&["oem", "unlock"]) {
        println!("设备 {id}  |  fastboot oem unlock [已隐藏解锁码]");
    } else {
        println!("设备 {id}  |  {name} {args:?}");
    }
    if ask("确认执行请输入 YES，其他输入取消")? != "YES" {
        return Err("已取消".into());
    }
    run(tool(name).args(["-s", &id]).args(args))?;
    Ok(id)
}

fn file(ext: &str) -> Result<String> {
    let input = ask(&format!("输入 .{ext} 文件路径（空行取消）"))?;
    let path = PathBuf::from(input.trim_matches(['"', '\'']));
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
        || !path.is_file()
        || path.metadata().map_err(|e| e.to_string())?.len() == 0
    {
        return Err(format!("请选择非空 .{ext} 文件，操作已取消"));
    }
    let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
    absolute
        .into_os_string()
        .into_string()
        .map_err(|_| "路径需要有效 Unicode".into())
}

fn basic() -> Result<()> {
    loop {
        println!("\n1 · ADB / Fastboot\na 检测 ADB   b 检测 Fastboot\nADB       1 重启   2 Bootloader   3 Recovery   4 关机\nFastboot  5 重启   6 Bootloader   7 Recovery\nz 安装 APK   w 更改网络检测地址   9 自定义设备命令   0 返回");
        let key = ask("选择")?.to_ascii_lowercase();
        let result = match key.as_str() {
            "0" => return Ok(()),
            "a" | "b" => run(tool(if key == "a" { "adb" } else { "fastboot" }).arg("devices")),
            "1" | "2" | "3" | "4" | "5" | "6" | "7" => {
                let name = if matches!(key.as_str(), "5" | "6" | "7") {
                    "fastboot"
                } else {
                    "adb"
                };
                let args: &[&str] = match key.as_str() {
                    "1" | "5" => &["reboot"],
                    "2" | "6" => &["reboot", "bootloader"],
                    "3" | "7" => &["reboot", "recovery"],
                    _ => &["shell", "reboot", "-p"],
                };
                execute(name, args, None).map(drop)
            }
            "z" | "m" | "c" => execute("adb", &["install", &file("apk")?], None).map(drop),
            "w" => {
                println!("将使用小米 HTTP 网络检测服务并关闭 HTTPS 检测。");
                let id = execute(
                    "adb",
                    &[
                        "shell",
                        "settings",
                        "put",
                        "global",
                        "captive_portal_http_url",
                        "http://connect.rom.miui.com/generate_204",
                    ],
                    None,
                )?;
                execute(
                    "adb",
                    &[
                        "shell",
                        "settings",
                        "put",
                        "global",
                        "captive_portal_use_https",
                        "0",
                    ],
                    Some(&id),
                )
                .map(drop)
            }
            "9" => {
                let text =
                    ask("输入 adb 或 fastboot 命令，参数按空白分隔。可能清空数据，仅执行可信指令")?;
                let parts: Vec<_> = text.split_whitespace().collect();
                match parts.as_slice() {
                    [name @ ("adb" | "fastboot"), cmd, ..]
                        if !cmd.starts_with('-')
                            && !parts.iter().any(|arg| {
                                arg.starts_with("-s") || arg.starts_with("--serial")
                            }) =>
                    {
                        execute(name, &parts[1..], None).map(drop)
                    }
                    _ => Err("命令格式错误".into()),
                }
            }
            _ => Err("无效选项".into()),
        };
        if let Err(e) = result {
            eprintln!("{e}")
        }
    }
}

fn unlock() -> Result<()> {
    println!("解锁会清空用户数据！请先备份，打开 OEM 解锁并进入 Bootloader，在手机上确认。");
    match ask("1 Sony   2 Pixel   0 返回")?.as_str() {
        "1" => {
            let code = ask("Sony 官方解锁码（十六进制）")?;
            let hex = code.strip_prefix("0x").unwrap_or(&code);
            if hex.is_empty() || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("解锁码无效".into());
            }
            execute("fastboot", &["oem", "unlock", &format!("0x{hex}")], None)?;
        }
        "2" => {
            execute("fastboot", &["flashing", "unlock"], None)?;
        }
        "0" => (),
        _ => return Err("无效选项".into()),
    }
    Ok(())
}

fn flash(expected: Option<&str>) -> Result<String> {
    println!("仅写入 boot 分区。请核对机型、系统版本和分区，错误镜像可能导致无法启动。不要选择 init_boot 或专用 recovery 镜像。");
    execute("fastboot", &["flash", "boot", &file("img")?], expected)
}

fn rom() -> Result<()> {
    println!(
        "请先备份并按 ROM 文档核对底层版本。仅适用于 boot + ADB sideload 或直接 sideload 的流程。"
    );
    let mode =
        ask("1 从系统重启到 Bootloader   2 已在 Bootloader   3 已在 Recovery，跳过 boot   0 返回")?;
    let id = match mode.as_str() {
        "1" => {
            let id = execute("adb", &["reboot", "bootloader"], None)?;
            ask("进入 Bootloader 后按回车")?;
            Some(flash(Some(&id))?)
        }
        "2" => Some(flash(None)?),
        "3" => None,
        "0" => return Ok(()),
        _ => return Err("无效选项".into()),
    };
    println!("请在设备上进入 Recovery，选择 Apply update from ADB，再输入 OTA 包路径。");
    execute("adb", &["sideload", &file("zip")?], id.as_deref())?;
    Ok(())
}

fn menu(choice: &str) -> Result<()> {
    match choice{
        "1"=>basic()?,
        "2"=>println!("Windows 请安装设备厂商 USB 驱动，Linux 请配置 Android udev 规则及用户权限，macOS 通常无需驱动。\nhttps://developer.android.com/studio/run/device"),
        "3"=>unlock()?,
        "4"=>rom()?,
        "5"=>{
            let id=flash(None)?;
            if ask("是否重启到系统？[y/N]")?.eq_ignore_ascii_case("y"){execute("fastboot",&["reboot"],Some(&id))?;}
        }
        "6"=>println!("https://www.coolapk.com/u/1925252"),
        "7"=>println!("https://github.com/marv1ee/Pixel_Flashtool"),
        "9"=>println!("https://b23.tv/BV1Hq4y1Q76N"),
        "a"=>println!("https://developer.android.com/tools/releases/platform-tools\nhttps://developers.google.com/android/ota\nhttps://github.com/topjohnwu/Magisk/releases\nhttps://www.coolapk.com/"),
        _=>return Err("无效选项，请重新输入".into())
    }
    Ok(())
}

fn main() {
    println!(
        "Pixel Flashtool  {}  ·  {}",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS
    );
    if let Some(arg) = env::args().nth(1) {
        match arg.as_str() {
            "--version" => (),
            "--check" => {
                let a = run(tool("adb").arg("devices"));
                let b = run(tool("fastboot").arg("devices"));
                if let Err(e) = a.and(b) {
                    eprintln!("{e}");
                    std::process::exit(1)
                }
            }
            _ => println!("pixel-flashtool [--check | --version]"),
        }
        return;
    }
    loop {
        println!("\n1 设备命令与 APK   2 USB 驱动指南   3 解锁 Bootloader\n4 刷入 ROM         5 刷入 boot 镜像\n6 原作者   7 仓库   9 教程   a 下载链接   0 退出");
        let Ok(key) = ask("主菜单") else { break };
        if key == "0" {
            break;
        }
        if let Err(e) = menu(&key.to_ascii_lowercase()) {
            eprintln!("{e}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adb_states() {
        let list = "List of devices attached\r\nabc\tdevice\r\n";
        assert_eq!(target(list, "device").unwrap(), "abc");
        assert!(target(list, "sideload").is_err());
        assert_eq!(target("abc sideload", "sideload").unwrap(), "abc");
    }
    #[test]
    fn reject_ambiguous_devices() {
        for list in [
            "",
            "List of devices attached\n",
            "a device\nb offline",
            "a unauthorized",
            "a offline",
            "??? device",
        ] {
            assert!(target(list, "device").is_err())
        }
    }
    #[test]
    fn fastboot_devices() {
        assert_eq!(target("xyz\t fastboot\n", "fastboot").unwrap(), "xyz");
        assert!(target("x fastboot\ny fastboot", "fastboot").is_err());
    }
}
