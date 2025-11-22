use crate::domain::font::Font;
use winreg::enums::*;
use winreg::RegKey;

pub struct FontLoader;

impl FontLoader {
    pub fn load_all(&self) -> Vec<Font> {
        let mut fonts = Vec::new();

        // 使用注册表方法获取字体（font-loader库不支持get_all_fonts）

        // 方法2: 注册表补充
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts") {
            for (name, value) in key.enum_values().flatten() {
                let file = value.to_string();
                let path = if file.contains('\\') {
                    std::path::PathBuf::from(file)
                } else {
                    let win = std::env::var("WINDIR").unwrap_or("C:\\Windows".to_string());
                    std::path::PathBuf::from(format!("{}\\Fonts\\{}", win, file))
                };
                if path.exists()
                    && !fonts
                        .iter()
                        .any(|f: &crate::domain::font::Font| f.path == path)
                {
                    let family = name.split(" (").next().unwrap_or(&name).to_string();
                    fonts.push(Font {
                        family,
                        path,
                    });
                }
            }
        }

        fonts.sort_by(|a, b| a.family.cmp(&b.family));
        fonts.dedup_by(|a, b| a.family == b.family);
        fonts
    }
}
