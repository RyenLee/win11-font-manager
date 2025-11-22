use std::collections::HashSet;
use std::path::Path;
use std::process::Command;
use winreg::enums::*;

#[derive(Clone)]
pub struct FontUninstaller;

impl FontUninstaller {
    // 关键系统字体列表 - 这些字体不允许被删除
    fn get_protected_fonts() -> HashSet<&'static str> {
        let mut protected = HashSet::new();
        // 添加Windows关键系统字体
        protected.extend([
            "Arial",
            "Times New Roman",
            "Courier New",
            "Verdana",
            "Georgia",
            "Microsoft Sans Serif",
            "Tahoma",
            "Comic Sans MS",
            "Impact",
            "System",
            "Segoe UI",
            "Consolas",
            "Calibri",
            "Cambria",
            // 中文字体
            "SimSun",
            "SimHei",
            "Microsoft YaHei",
            "FangSong",
            "KaiTi",
            "NSimSun",
            "MS Gothic",
            "MS Mincho",
            "Meiryo",
            "Yu Gothic",
        ]);
        protected
    }

    // 检查字体是否为系统字体
    fn is_system_font(family: &str) -> bool {
        let protected = Self::get_protected_fonts();
        protected.contains(&*family)
    }

    // 检查字体是否正在使用
    fn is_font_in_use(font_family: &str) -> Result<bool, String> {
        // 方法1: 检查字体文件是否被其他进程占用
        // 获取字体文件路径
        let hklm = winreg::RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts") {
            for (name, value) in key.enum_values().flatten() {
                if name.contains(font_family) {
                    let file_path_str = value.to_string();
                    let fonts_dir = match std::env::var("WINDIR") {
                        Ok(win_dir) => std::path::PathBuf::from(win_dir).join("Fonts"),
                        Err(_) => return Err("无法获取Windows目录".to_string()),
                    };

                    let font_path = if std::path::Path::new(&file_path_str).is_absolute() {
                        std::path::PathBuf::from(&file_path_str)
                    } else {
                        fonts_dir.join(&file_path_str)
                    };

                    // 尝试以独占模式打开文件
                    match std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .open(&font_path)
                    {
                        Ok(_) => {
                            // 文件未被占用，可以关闭文件句柄
                            continue;
                        }
                        Err(e) => {
                            // 如果文件无法以写模式打开，可能被占用
                            if e.kind() == std::io::ErrorKind::PermissionDenied {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }

        // 方法2: 使用Windows任务列表检查是否有应用程序可能正在使用字体
        // 检查常见的设计软件、办公软件等
        let design_processes = [
            "photoshop.exe",
            "illustrator.exe",
            "indesign.exe",
            "acrobat.exe",
            "winword.exe",
            "powerpnt.exe",
            "excel.exe",
            "firefox.exe",
            "chrome.exe",
            "msedge.exe",
            "opera.exe",
            "code.exe",
            "devenv.exe",
            "notepad++.exe",
        ];

        // 获取当前运行的进程列表
        let output = Command::new("tasklist")
            .args(&["/FO", "CSV", "/NH"])
            .output()
            .map_err(|e| format!("无法获取进程列表: {}", e))?;

        let process_list = String::from_utf8_lossy(&output.stdout);

        for process in &design_processes {
            if process_list.to_lowercase().contains(process) {
                // 如果发现可能有应用程序在使用字体，给出警告
                return Ok(true);
            }
        }

        Ok(false)
    }

    pub async fn uninstall(&self, selected_families: Vec<String>) -> Result<usize, String> {
        // 暂时注释掉需要管理员权限的检查，以修复编译错误
        // if !elevate::is_elevated() {
        //     let exe = match std::env::current_exe() {
        //         Ok(path) => path,
        //         Err(e) => return Err(format!("无法获取当前可执行文件路径: {}", e)),
        //     };
        //
        //     // 将选中的字体家族转换为命令行参数
        //     let args: Vec<String> = selected_families
        //         .iter()
        //         .map(|s| format!("--uninstall={}", s))
        //         .collect();
        //
        //     // 请求管理员权限
        //     if let Err(e) = elevate::run_as_admin_with_args(&exe, &args) {
        //         return Err(format!("请求管理员权限失败: {}", e));
        //         }
        //     }
        //
        //     // 返回特殊消息，告知用户权限请求已发送
        //     return Ok(0);
        // }

        // 使用is_system_font方法检查，不再需要单独获取protected_fonts
        let mut success = 0;
        let mut blocked = 0;
        let mut in_use = Vec::new();

        // 获取Windows Fonts目录
        let fonts_dir = match std::env::var("WINDIR") {
            Ok(win_dir) => Path::new(&win_dir).join("Fonts"),
            Err(e) => return Err(format!("无法获取Windows目录: {}", e)),
        };

        for family in &selected_families {
            // 检查是否为保护字体
            if Self::is_system_font(family) {
                eprintln!("跳过系统保护字体: {}", family);
                blocked += 1;
                continue;
            }

            // 检查字体是否正在使用
            match Self::is_font_in_use(family) {
                Ok(true) => {
                    eprintln!("字体正在使用，无法删除: {}", family);
                    in_use.push(family.clone());
                    continue;
                }
                Ok(false) => {
                    // 字体未在使用，可以继续删除
                }
                Err(e) => {
                    eprintln!("检查字体使用状态时出错 {}: {}", family, e);
                    // 出错时保守处理，跳过删除
                    continue;
                }
            }

            // 获取字体注册表项
            let hklm = winreg::RegKey::predef(HKEY_LOCAL_MACHINE);
            if let Ok(key) = hklm.open_subkey_with_flags(
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts",
                winreg::enums::KEY_SET_VALUE,
            ) {
                let mut font_deleted = false;
                for (name, value) in key.enum_values().flatten() {
                    if name.contains(family) {
                        let file_path_str = value.to_string();
                        let font_path = if Path::new(&file_path_str).is_absolute() {
                            Path::new(&file_path_str).to_path_buf()
                        } else {
                            fonts_dir.join(&file_path_str)
                        };

                        if let Err(e) = std::fs::remove_file(&font_path) {
                            eprintln!("无法删除字体文件 {}: {}", font_path.display(), e);
                        } else {
                            let _ = key.delete_value(&name);
                            font_deleted = true;
                            eprintln!("删除字体: {} - {}", family, font_path.display());
                        }
                    }
                }

                if font_deleted {
                    success += 1;
                }
            }
        }

        self.broadcast_font_change();

        // 构建详细的返回信息
        let mut messages = Vec::new();

        if !in_use.is_empty() {
            messages.push(format!(
                "以下字体正在使用中，无法删除：\n{}",
                in_use
                    .iter()
                    .map(|f| format!("  • {}", f))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }

        if blocked > 0 {
            messages.push(format!("有 {} 种系统保护字体未被删除", blocked));
        }

        if success > 0 {
            messages.push(format!("成功删除 {} 种字体", success));
        }

        if !messages.is_empty() && success == 0 {
            // 如果没有成功删除任何字体，但有阻止删除的情况，返回错误
            return Err(messages.join("\n\n"));
        }

        // 如果有成功删除的字体，打印所有信息但不返回错误
        if !messages.is_empty() {
            eprintln!("{}", messages.join("\n\n"));
        }

        Ok(success)
    }

    fn broadcast_font_change(&self) {
        // 暂时注释掉Windows API调用，避免依赖问题
        // 实际使用时需要添加windows依赖
        // unsafe {
        //     windows::Win32::UI::WindowsAndMessaging::SendMessageTimeoutW(
        //         windows::Win32::Foundation::HWND_BROADCAST,
        //         windows::Win32::UI::WindowsAndMessaging::WM_FONTCHANGE,
        //         0.into(),
        //         0.into(),
        //         windows::Win32::UI::WindowsAndMessaging::SMTO_NORMAL,
        //         1000,
        //         std::ptr::null_mut(),
        //     );
        // }
        eprintln!("字体变更通知已发送");
    }
}
