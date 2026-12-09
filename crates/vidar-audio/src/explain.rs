//! Plain-language explanations for start failures, from WASAPI error codes.

/// What went wrong, for the status line and a details popup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explained {
    pub kind: &'static str,
    pub title: &'static str,
    pub advice: &'static str,
    /// Raw error text for logs and the details view.
    pub technical: String,
}

const AUDCLNT_E_DEVICE_INVALIDATED: u32 = 0x8889_0004;
const AUDCLNT_E_UNSUPPORTED_FORMAT: u32 = 0x8889_0008;
const AUDCLNT_E_DEVICE_IN_USE: u32 = 0x8889_000A;
const AUDCLNT_E_ENDPOINT_CREATE_FAILED: u32 = 0x8889_000F;
const AUDCLNT_E_SERVICE_NOT_RUNNING: u32 = 0x8889_0010;
const AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED: u32 = 0x8889_000E;
const E_ACCESSDENIED: u32 = 0x8007_0005;
const E_NOTFOUND: u32 = 0x8007_0490;
const ERROR_SET_NOT_FOUND: u32 = 0x8007_0492;

/// Explain a failure. `code` is the HRESULT when known.
pub fn explain(code: Option<u32>, technical: impl Into<String>) -> Explained {
    let technical = technical.into();
    let make = |kind, title, advice| Explained {
        kind,
        title,
        advice,
        technical: technical.clone(),
    };
    match code {
        Some(ERROR_SET_NOT_FOUND) => make(
            "jack_unplugged",
            "该音频输入设备未连接",
            "请检查麦克风线是否接牢，或选择其他麦克风。如果耳麦的麦克风和耳机共用一个插头，可能需要 3.5 mm 一分二转接线。",
        ),
        Some(E_ACCESSDENIED) => make(
            "privacy",
            "Windows 拒绝了麦克风访问",
            "打开「设置 → 隐私和安全性 → 麦克风」，启用「允许桌面应用访问麦克风」。",
        ),
        Some(AUDCLNT_E_DEVICE_IN_USE) | Some(AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED) => make(
            "busy",
            "麦克风正被占用",
            "其他应用正在独占设备。请关闭可能占用设备的应用，或在 Windows 声音设置中关闭麦克风和虚拟设备的独占控制权限。",
        ),
        Some(AUDCLNT_E_DEVICE_INVALIDATED) | Some(E_NOTFOUND) => make(
            "gone",
            "所选音频设备已不可用",
            "确认麦克风已连接，然后重新选择。",
        ),
        Some(AUDCLNT_E_UNSUPPORTED_FORMAT) => make(
            "format",
            "设备不支持当前音频格式",
            "打开「Windows 声音设置 → 设备属性 → 高级」，将默认采样率设为 48000 Hz。",
        ),
        Some(AUDCLNT_E_SERVICE_NOT_RUNNING) => make(
            "service",
            "Windows 音频服务尚未启动",
            "请重启电脑，或启动 Windows Audio 服务。",
        ),
        Some(AUDCLNT_E_ENDPOINT_CREATE_FAILED) => make(
            "driver",
            "音频驱动无法打开设备",
            "请重新连接设备，或更新设备驱动。",
        ),
        _ => make("unknown", "无法启动麦克风", "请重新选择麦克风，或检查 Windows 声音设置。"),
    }
}

/// The cable is not installed or disabled.
pub fn cable_missing() -> Explained {
    Explained {
        kind: "no_cable",
        title: "尚未安装虚拟音频驱动",
        advice: "请通过 Vidar 安装内附的 VB-Audio Virtual Cable 驱动，然后重启 Vidar。",
        technical: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_codes_have_specific_advice() {
        assert_eq!(explain(Some(0x8007_0492), "x").kind, "jack_unplugged");
        assert_eq!(explain(Some(0x8889_000A), "x").kind, "busy");
        assert_eq!(explain(Some(0x8007_0005), "x").kind, "privacy");
        assert_eq!(explain(Some(0x8889_0004), "x").kind, "gone");
        assert_eq!(explain(None, "x").kind, "unknown");
        assert_eq!(explain(Some(1), "detail").technical, "detail");
    }
}
