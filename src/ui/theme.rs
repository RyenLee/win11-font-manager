//! Win11 Fluent Design 主题系统
//! 提供符合Windows 11设计规范的样式和布局

/// Win11 Fluent Design 色彩系统
pub mod colors {
    use iced::Color;

    // 主要色彩
    pub const BLUE_PRIMARY: Color = Color::from_rgb(0.0, 0.5176, 1.0); // #0083FF
    pub const BLUE_LIGHT: Color = Color::from_rgb(0.8863, 0.9490, 1.0); // #E2F2FF
    
    // 中性色彩
    pub const GRAY_50: Color = Color::from_rgb(0.9804, 0.9804, 0.9804); // #FAFAFA
    pub const GRAY_100: Color = Color::from_rgb(0.9490, 0.9490, 0.9490); // #F2F2F2
    pub const GRAY_200: Color = Color::from_rgb(0.8863, 0.8863, 0.8863); // #E2E2E2
    pub const GRAY_300: Color = Color::from_rgb(0.7961, 0.7961, 0.7961); // #CBCBCB
    pub const GRAY_400: Color = Color::from_rgb(0.6588, 0.6588, 0.6588); // #A8A8A8
    pub const GRAY_500: Color = Color::from_rgb(0.4863, 0.4863, 0.4863); // #7C7C7C
    pub const GRAY_600: Color = Color::from_rgb(0.3294, 0.3294, 0.3294); // #545454
    pub const GRAY_700: Color = Color::from_rgb(0.2000, 0.2000, 0.2000); // #333333
    pub const GRAY_800: Color = Color::from_rgb(0.1098, 0.1098, 0.1098); // #1C1C1C
    pub const GRAY_900: Color = Color::from_rgb(0.0471, 0.0471, 0.0471); // #0C0C0C

    // 状态色彩
    pub const SUCCESS: Color = Color::from_rgb(0.1333, 0.7098, 0.3294); // #22B554
    pub const WARNING: Color = Color::from_rgb(1.0, 0.6510, 0.0); // #FFA600
    pub const ERROR: Color = Color::from_rgb(0.9451, 0.2392, 0.2392); // #F13D3D

    // 表面色彩
    pub const SURFACE_LIGHT: Color = Color::from_rgb(1.0, 1.0, 1.0); // #FFFFFF
    pub const SURFACE_DARK: Color = Color::from_rgb(0.1098, 0.1098, 0.1098); // #1C1C1C
    
    // 文本色彩
    pub const TEXT_PRIMARY_LIGHT: Color = Color::from_rgb(0.0471, 0.0471, 0.0471); // #0C0C0C
    pub const TEXT_SECONDARY_LIGHT: Color = Color::from_rgb(0.4863, 0.4863, 0.4863); // #7C7C7C
    pub const TEXT_PRIMARY_DARK: Color = Color::from_rgb(1.0, 1.0, 1.0); // #FFFFFF
    pub const TEXT_SECONDARY_DARK: Color = Color::from_rgb(0.8863, 0.8863, 0.8863); // #E2E2E2
}

/// Fluent Design 圆角半径
pub mod radius {
    pub const SMALL: f32 = 4.0;   // 小圆角 (按钮、输入框)
    pub const MEDIUM: f32 = 8.0;  // 中圆角 (卡片、面板)
    pub const LARGE: f32 = 12.0;  // 大圆角 (容器)
    pub const XLARGE: f32 = 16.0; // 超大圆角 (主要容器)
}

/// Fluent Design 间距系统
pub mod spacing {
    pub const XS: f32 = 4.0;   // 极小间距
    pub const SM: f32 = 8.0;   // 小间距
    pub const MD: f32 = 16.0;  // 中等间距
    pub const LG: f32 = 24.0;  // 大间距
    pub const XL: f32 = 32.0;  // 超大间距
    pub const XXL: f32 = 48.0; // 极大间距
}

/// 简化的阴影函数，返回阴影参数
pub mod shadow {
    use crate::ui::theme::colors::GRAY_900;

    pub fn small() -> iced::Shadow {
        iced::Shadow {
            color: GRAY_900,
            offset: iced::Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        }
    }

    pub fn medium() -> iced::Shadow {
        iced::Shadow {
            color: GRAY_900,
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 8.0,
        }
    }

    pub fn large() -> iced::Shadow {
        iced::Shadow {
            color: GRAY_900,
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 16.0,
        }
    }
}

/// Fluent Design 边框样式
pub mod borders {
    use iced::Border;
    use super::colors::GRAY_200;
    
    /// 细边框 (1px)
    pub fn thin() -> Border {
        Border {
            width: 1.0,
            color: GRAY_200,
            radius: super::radius::SMALL.into(),
        }
    }
    
    /// 中等边框 (2px)
    pub fn medium() -> Border {
        Border {
            width: 2.0,
            color: GRAY_200,
            radius: super::radius::MEDIUM.into(),
        }
    }
    
    /// 厚边框 (3px)
    pub fn thick() -> Border {
        Border {
            width: 3.0,
            color: GRAY_200,
            radius: super::radius::LARGE.into(),
        }
    }
    
    /// 强调边框 (蓝色主题)
    pub fn accent() -> Border {
        Border {
            width: 2.0,
            color: super::colors::BLUE_PRIMARY,
            radius: super::radius::MEDIUM.into(),
        }
    }
    
    /// 卡片边框 (带阴影效果)
    pub fn card() -> Border {
        Border {
            width: 1.0,
            color: GRAY_200,
            radius: super::radius::MEDIUM.into(),
        }
    }
}

/// 按钮样式枚举（简化版，用于标识）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Danger,
    Text,
}

/// 阴影样式
pub mod shadows {
    use iced::Shadow;
    
    /// 小阴影
    pub fn small() -> Shadow {
        Shadow {
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 8.0,
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        }
    }
    
    /// 中等阴影
    pub fn medium() -> Shadow {
        Shadow {
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 12.0,
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.15),
        }
    }
    
    /// 大阴影
    pub fn large() -> Shadow {
        Shadow {
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 24.0,
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.2),
        }
    }
}

/// 容器样式枚举（简化版，用于标识）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerStyle {
    Primary,
    Card,
    Surface,
    Sidebar,
    Transparent,
}