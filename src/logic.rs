//! Pure logic for SoundSwap: isolated playback/recording device cycle selection, per-device
//! remarks and Speaker/Headphone/Monitor icon classification, click gating, settings.ini
//! serialization, compact hover-card formatting, and BatteryHub JSON protocol.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Output,
    Input,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormKind {
    Speaker,
    Headphone,
    Monitor,
    Microphone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKindOverride {
    Auto,
    Speaker,
    Headphone,
    Monitor,
}

impl DeviceKindOverride {
    pub fn from_ini(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "speaker" => Self::Speaker,
            "headphone" | "headset" => Self::Headphone,
            "monitor" => Self::Monitor,
            _ => Self::Auto,
        }
    }

    pub fn to_ini(self) -> &'static str {
        match self {
            Self::Auto => "",
            Self::Speaker => "speaker",
            Self::Headphone => "headphone",
            Self::Monitor => "monitor",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub flow: Flow,
    pub form: FormKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickMode {
    SingleClick,
    DoubleClick,
    OpenConfig,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchRole {
    DefaultAndCommunications,
    DefaultOnly,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    raw: BTreeMap<String, String>,
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut raw = BTreeMap::new();
        for line in text.trim_start_matches('\u{FEFF}').lines() {
            if let Some((k, v)) = line.trim_end_matches('\r').split_once('=')
                && !k.is_empty()
            {
                raw.insert(k.to_owned(), v.to_owned());
            }
        }
        Self { raw }
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for (k, v) in &self.raw {
            out.push_str(k);
            out.push('=');
            out.push_str(v);
            out.push('\n');
        }
        out
    }

    pub fn set(&mut self, key: &str, value: &str) {
        if key.is_empty() {
            return;
        }
        let clean = value.replace(['\r', '\n'], " ");
        if clean.is_empty() {
            self.raw.remove(key);
        } else {
            self.raw.insert(key.to_owned(), clean);
        }
    }

    pub fn enable_output(&self) -> bool {
        self.raw.get("EnableOutput").and_then(|v| v.parse::<u32>().ok()).is_none_or(|v| v != 0)
    }

    pub fn enable_input(&self) -> bool {
        self.raw.get("EnableInput").and_then(|v| v.parse::<u32>().ok()).is_some_and(|v| v != 0)
    }

    pub fn set_enabled(&mut self, flow: Flow, enabled: bool) {
        let key = match flow {
            Flow::Output => "EnableOutput",
            Flow::Input => "EnableInput",
        };
        self.set(key, if enabled { "1" } else { "0" });
    }

    pub fn click_mode(&self) -> ClickMode {
        match self.raw.get("ClickMode").and_then(|v| v.parse::<u32>().ok()) {
            Some(0) => ClickMode::SingleClick,
            Some(2) => ClickMode::OpenConfig,
            Some(3) => ClickMode::Disabled,
            _ => ClickMode::DoubleClick,
        }
    }

    pub fn switch_role(&self) -> SwitchRole {
        match self.raw.get("SwitchRole").and_then(|v| v.parse::<u32>().ok()) {
            Some(1) => SwitchRole::DefaultOnly,
            _ => SwitchRole::DefaultAndCommunications,
        }
    }

    /// Selected device IDs for a flow (completely isolated: `OutputDevices` vs `InputDevices`).
    pub fn selected_for(&self, flow: Flow) -> Vec<String> {
        let key = match flow {
            Flow::Output => "OutputDevices",
            Flow::Input => "InputDevices",
        };
        self.raw
            .get(key)
            .map(|s| s.split(',').map(str::trim).filter(|id| !id.is_empty()).map(str::to_owned).collect())
            .unwrap_or_default()
    }

    pub fn set_selected(&mut self, flow: Flow, ids: &[String]) {
        let key = match flow {
            Flow::Output => "OutputDevices",
            Flow::Input => "InputDevices",
        };
        let joined: Vec<&str> = ids.iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
        self.set(key, &joined.join(","));
    }

    /// Custom user remark (`Note.<device_id>`).
    pub fn device_note(&self, id: &str) -> Option<&str> {
        let key = format!("Note.{id}");
        self.raw.get(&key).map(String::as_str).map(str::trim).filter(|s| !s.is_empty())
    }

    pub fn set_device_note(&mut self, id: &str, note: &str) {
        if id.is_empty() {
            return;
        }
        let key = format!("Note.{id}");
        self.set(&key, note.trim());
    }

    /// Manual icon/category override for an output device (`Kind.<device_id>`).
    pub fn kind_override(&self, id: &str) -> DeviceKindOverride {
        let key = format!("Kind.{id}");
        self.raw.get(&key).map(|s| DeviceKindOverride::from_ini(s)).unwrap_or(DeviceKindOverride::Auto)
    }

    pub fn set_kind_override(&mut self, id: &str, kind: DeviceKindOverride) {
        if id.is_empty() {
            return;
        }
        let key = format!("Kind.{id}");
        self.set(&key, kind.to_ini());
    }

    /// Display name for a device: prefers custom remark, otherwise cleaned Windows name.
    pub fn display_name(&self, dev: &AudioDevice) -> String {
        if let Some(note) = self.device_note(&dev.id) {
            return note.to_owned();
        }
        clean_device_name(&dev.name)
    }

    /// Effective icon/category for a device:
    /// 1. Explicit `Kind.<id>` override always wins.
    /// 2. Remark keywords (`耳机`/`音响`/`显示器`) if auto.
    /// 3. Fallback to WASAPI EndpointFormFactor + system name.
    pub fn effective_form(&self, dev: &AudioDevice) -> FormKind {
        if dev.flow == Flow::Input {
            return FormKind::Microphone;
        }
        match self.kind_override(&dev.id) {
            DeviceKindOverride::Speaker => FormKind::Speaker,
            DeviceKindOverride::Headphone => FormKind::Headphone,
            DeviceKindOverride::Monitor => FormKind::Monitor,
            DeviceKindOverride::Auto => {
                if let Some(note) = self.device_note(&dev.id)
                    && let Some(inferred) = infer_form_from_text(note)
                {
                    return inferred;
                }
                dev.form
            }
        }
    }
    /// Concise summary written to `DevicePicker` in `settings.ini`.
    pub fn device_picker_summary(&self, outputs: &[AudioDevice], inputs: &[AudioDevice], zh: bool) -> String {
        let out_sel = self.selected_for(Flow::Output).iter().filter(|id| outputs.iter().any(|d| d.id == **id)).count();
        let in_sel = if self.enable_input() {
            self.selected_for(Flow::Input).iter().filter(|id| inputs.iter().any(|d| d.id == **id)).count()
        } else {
            0
        };
        if out_sel == 0 && in_sel == 0 {
            return String::new();
        }
        if in_sel == 0 {
            if zh {
                format!("声音已选 {out_sel}/{} 个", outputs.len())
            } else {
                format!("Sound {out_sel}/{}", outputs.len())
            }
        } else if out_sel == 0 {
            if zh {
                format!("麦克风已选 {in_sel}/{} 个", inputs.len())
            } else {
                format!("Mic {in_sel}/{}", inputs.len())
            }
        } else if zh {
            format!("声音 {out_sel}/{} · 麦克风 {in_sel}/{}", outputs.len(), inputs.len())
        } else {
            format!("Sound {out_sel}/{} · Mic {in_sel}/{}", outputs.len(), inputs.len())
        }
    }
}

/// Builds `choices.txt` for BatteryHub's `DevicePicker` row.
pub fn format_choices_txt(zh: bool, version: &str) -> String {
    if zh {
        [
            "open_sound\t打开音频设备管理面板（输出 / 输入胶囊开关 · 备注 · 图标分类）\ticons/grp_out.png".to_owned(),
            format!("check_update\t检查更新（当前 v{version}）\ticons/grp_in.png"),
        ]
        .join("\n")
    } else {
        [
            "open_sound\tOpen Audio Device Manager (Output / Input capsule toggles & icons)\ticons/grp_out.png".to_owned(),
            format!("check_update\tCheck for updates (v{version})\ticons/grp_in.png"),
        ]
        .join("\n")
    }
}

/// Decides which device to switch to next for `flow`.
pub fn next_device<'a>(active: &'a [AudioDevice], selected_ids: &[String], current_id: Option<&str>) -> Option<&'a AudioDevice> {
    let mut pool: Vec<&AudioDevice> = if selected_ids.is_empty() {
        Vec::new()
    } else {
        selected_ids.iter().filter_map(|id| active.iter().find(|d| d.id == *id)).collect()
    };
    if pool.is_empty() {
        pool = active.iter().collect();
    }
    if pool.is_empty() {
        return None;
    }
    if pool.len() == 1 {
        let only = pool[0];
        return (current_id != Some(only.id.as_str())).then_some(only);
    }
    let idx = current_id.and_then(|cur| pool.iter().position(|d| d.id == cur));
    let next_idx = match idx {
        Some(i) => (i + 1) % pool.len(),
        None => 0,
    };
    Some(pool[next_idx])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickAction {
    None,
    SwitchOutput,
    ArmDoubleClick,
    OpenConfig,
}

#[derive(Debug, Default)]
pub struct ClickGate {
    suppress_until: Option<Instant>,
}

impl ClickGate {
    pub fn new() -> Self {
        Self { suppress_until: None }
    }

    pub fn suppress_for(&mut self, now: Instant, dur: Duration) {
        self.suppress_until = Some(now + dur);
    }

    pub fn on_click(&mut self, mode: ClickMode, now: Instant) -> ClickAction {
        if self.suppress_until.is_some_and(|until| now < until) {
            return ClickAction::None;
        }
        match mode {
            ClickMode::Disabled => ClickAction::None,
            ClickMode::OpenConfig => ClickAction::OpenConfig,
            ClickMode::SingleClick => ClickAction::SwitchOutput,
            ClickMode::DoubleClick => ClickAction::ArmDoubleClick,
        }
    }
}

pub fn infer_form_from_text(text: &str) -> Option<FormKind> {
    let lower = text.to_lowercase();
    if ["headphone", "headset", "earbud", "airpods", "buds", "耳机", "耳麦", "耳塞"].iter().any(|k| lower.contains(k)) {
        Some(FormKind::Headphone)
    } else if ["speaker", "soundbar", "音响", "音箱", "扬声器", "喇叭", "外放"].iter().any(|k| lower.contains(k)) {
        Some(FormKind::Speaker)
    } else if ["monitor", "hdmi", "displayport", "显示器", "屏幕"].iter().any(|k| lower.contains(k)) {
        Some(FormKind::Monitor)
    } else {
        None
    }
}

pub fn classify_form(flow: Flow, form_factor: Option<u32>, name: &str) -> FormKind {
    if flow == Flow::Input {
        return FormKind::Microphone;
    }
    match form_factor {
        Some(3 | 5 | 6) => return FormKind::Headphone,
        Some(9) => return FormKind::Monitor,
        _ => {}
    }
    infer_form_from_text(name).unwrap_or(FormKind::Speaker)
}

pub fn icon_hex(form: FormKind) -> &'static str {
    match form {
        FormKind::Headphone => "E7F6",
        FormKind::Monitor => "E7F4",
        FormKind::Microphone => "E720",
        FormKind::Speaker => "E7F5",
    }
}

fn form_label(form: FormKind) -> &'static str {
    match form {
        FormKind::Headphone => "Headphones",
        FormKind::Monitor => "Monitor",
        FormKind::Microphone => "Microphone",
        FormKind::Speaker => "Speakers",
    }
}

pub fn clean_device_name(name: &str) -> String {
    let trimmed = name.trim();
    if let Some(start) = trimmed.find('(')
        && trimmed.ends_with(')')
    {
        let prefix = trimmed[..start].trim();
        let inner = trimmed[start + 1..trimmed.len() - 1].trim();
        let generic_prefix = ["speakers", "headphones", "headset earphone", "microphone", "microphone array", "扬声器", "耳机", "麦克风", "麦克风阵列"]
            .iter()
            .any(|g| prefix.eq_ignore_ascii_case(g));
        if generic_prefix && !inner.is_empty() {
            return inner.to_owned();
        }
    }
    trimmed.to_owned()
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn format_widget_json(output: Option<&AudioDevice>, settings: &Settings) -> String {
    let click_mode = settings.click_mode();
    let label = match click_mode {
        ClickMode::SingleClick => "Click · Right-click",
        ClickMode::DoubleClick => "2x click · Right-click",
        ClickMode::OpenConfig => "Click for config",
        ClickMode::Disabled => "Hotkey / Right-click",
    };
    let Some(out_dev) = output else {
        return format!(
            r#"{{"device":true,"name":"SoundSwap","kind":"speaker","icon":"E7F5","color":"808080","click":"click","label":"{}","hover":"No audio device"}}"#,
            json_escape(label)
        );
    };
    let form = settings.effective_form(out_dev);
    let icon = icon_hex(form);
    let kind = if form == FormKind::Headphone { "headset" } else { "speaker" };
    let header_name = json_escape(&shorten(&settings.display_name(out_dev), 22));
    let hover = form_label(form);
    let click_field = if click_mode == ClickMode::Disabled { "" } else { r#","click":"click""# };
    format!(
        r#"{{"device":true,"name":"{header_name}","kind":"{kind}","icon":"{icon}"{click_field},"label":"{}","hover":"{hover}"}}"#,
        json_escape(label)
    )
}

pub fn format_menu_json(
    outputs: &[AudioDevice],
    current_out: Option<&str>,
    inputs: &[AudioDevice],
    current_in: Option<&str>,
    settings: &Settings,
) -> String {
    let mut rows = Vec::new();
    rows.push(r#"{"command":"open_config","name":"Configure devices...","glyph":"E713","on":false}"#.to_owned());
    rows.push(r#"{"command":"check_update","name":"Check for updates","glyph":"E895","on":false}"#.to_owned());
    for (i, d) in outputs.iter().enumerate() {
        let on = current_out == Some(d.id.as_str());
        let form = settings.effective_form(d);
        let name = json_escape(&shorten(&format!("[Out] {}", settings.display_name(d)), 38));
        rows.push(format!(r#"{{"command":"out:{i}","name":"{name}","glyph":"{}","on":{on}}}"#, icon_hex(form)));
    }
    if settings.enable_input() {
        for (i, d) in inputs.iter().enumerate() {
            let on = current_in == Some(d.id.as_str());
            let name = json_escape(&shorten(&format!("[In] {}", settings.display_name(d)), 38));
            rows.push(format!(r#"{{"command":"in:{i}","name":"{name}","glyph":"E720","on":{on}}}"#));
        }
    }
    format!(r#"{{"menu":[{}]}}"#, rows.join(","))
}

pub fn shorten(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = trimmed.chars().take(keep).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, name: &str, flow: Flow, form: FormKind) -> AudioDevice {
        AudioDevice { id: id.into(), name: name.into(), flow, form }
    }

    #[test]
    fn cycles_any_subset_and_skips_unplugged_devices() {
        let active = vec![
            dev("spk", "Realtek Speakers", Flow::Output, FormKind::Speaker),
            dev("hdmi", "Monitor HDMI", Flow::Output, FormKind::Monitor),
            dev("hp", "USB Audio", Flow::Output, FormKind::Speaker),
            dev("bt", "AirPods", Flow::Output, FormKind::Headphone),
        ];
        let sel2 = vec!["spk".into(), "unplugged_bt".into(), "hp".into()];
        assert_eq!(next_device(&active, &sel2, Some("spk")).map(|d| d.id.as_str()), Some("hp"));
        assert_eq!(next_device(&active, &sel2, Some("hp")).map(|d| d.id.as_str()), Some("spk"));

        let sel3 = vec!["spk".into(), "hp".into(), "bt".into()];
        assert_eq!(next_device(&active, &sel3, Some("spk")).map(|d| d.id.as_str()), Some("hp"));
        assert_eq!(next_device(&active, &sel3, Some("hp")).map(|d| d.id.as_str()), Some("bt"));
        assert_eq!(next_device(&active, &sel3, Some("bt")).map(|d| d.id.as_str()), Some("spk"));
    }

    #[test]
    fn remarks_and_icon_overrides_work_across_widget_and_menu() {
        let usb_hp = dev("{0.0.0}.{111}", "扬声器 (USB Audio)", Flow::Output, FormKind::Speaker);
        let desk_spk = dev("{0.0.0}.{222}", "扬声器 (Realtek)", Flow::Output, FormKind::Speaker);
        let mut s = Settings::default();
        s.set_device_note(&usb_hp.id, "游戏耳机");
        s.set_kind_override(&usb_hp.id, DeviceKindOverride::Headphone);
        s.set_selected(Flow::Output, &[usb_hp.id.clone(), desk_spk.id.clone()]);
        assert_eq!(s.display_name(&usb_hp), "游戏耳机");
        assert_eq!(s.effective_form(&usb_hp), FormKind::Headphone);

        let w = format_widget_json(Some(&usb_hp), &s);
        assert!(w.contains(r#""name":"游戏耳机""#));
        assert!(w.contains(r#""icon":"E7F6""#));
        assert!(w.contains(r#""hover":"Headphones""#));
        assert!(!w.contains(r#""fill""#));

        let menu = format_menu_json(&[usb_hp, desk_spk], Some("{0.0.0}.{111}"), &[], None, &s);
        assert!(menu.contains(r#""command":"open_config""#));
        assert!(menu.contains(r#""command":"check_update""#));
        assert!(menu.contains(r#""name":"[Out] 游戏耳机","glyph":"E7F6","on":true"#));
    }

    #[test]
    fn click_gate_arms_double_click_and_suppresses_echo() {
        let mut gate = ClickGate::new();
        let t0 = Instant::now();
        assert_eq!(gate.on_click(ClickMode::SingleClick, t0), ClickAction::SwitchOutput);
        assert_eq!(gate.on_click(ClickMode::OpenConfig, t0), ClickAction::OpenConfig);
        assert_eq!(gate.on_click(ClickMode::Disabled, t0), ClickAction::None);
        assert_eq!(gate.on_click(ClickMode::DoubleClick, t0), ClickAction::ArmDoubleClick);
        gate.suppress_for(t0, Duration::from_millis(180));
        assert_eq!(gate.on_click(ClickMode::DoubleClick, t0 + Duration::from_millis(40)), ClickAction::None);
        assert_eq!(gate.on_click(ClickMode::DoubleClick, t0 + Duration::from_millis(200)), ClickAction::ArmDoubleClick);
    }

    #[test]
    fn manifest_is_clean_v30_compatible_and_matches_zh_cn() {
        let manifest = include_str!("../addon.json");
        let zh = include_str!("../lang/zh-CN.txt");
        let version_txt = include_str!("../version.txt").trim();
        let pkg_ver = env!("CARGO_PKG_VERSION");
        assert_eq!(version_txt, pkg_ver, "version.txt must match Cargo.toml version");
        assert!(!manifest.contains(r#""several""#));
        // The first row on the add-on page is a real switch: ON while the manager panel is open.
        assert!(manifest.contains(r#""kind": "toggle", "key": "OpenManager""#), "OpenManager must be a single-click toggle");
        assert!(!manifest.contains(r#""kind": "choose""#), "no drop-down between the page and the manager");
        assert!(!manifest.contains(r#""VolumeWheel""#));
        assert!(manifest.contains(r#""scroll": false"#));
        assert!(manifest.contains(r#""network": true"#));
        for q in ["settings", "shortcuts", "scroll", "show", "position", "lock", "hover", "click", "network"] {
            assert!(manifest.contains(&format!("\"{q}\"")), "missing offers question: {q}");
        }
        for key in [
            "SoundSwap",
            "Open audio device manager",
            "Switch playback device",
            "Switch recording device",
            "Switch playback and recording",
            "Configure audio devices",
            "Enable playback switching",
            "Enable recording switching",
            "Taskbar click",
            "Single-click",
            "Double-click",
            "Open device manager",
            "Disabled",
            "Configure devices...",
            "Check for updates",
            "Speakers",
            "Headphones",
            "Monitor",
        ] {
            assert!(zh.lines().any(|l| l.starts_with(&format!("{key} = "))), "missing zh-CN translation for: {key}");
        }
    }
}
