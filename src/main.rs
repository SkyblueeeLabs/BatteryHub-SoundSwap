//! SoundSwap add-on for BatteryHub:
//! - Honest BatteryHub v3.0/v3.1+ settings (zero fake toggle buttons): real selection summary on
//!   the Settings page + 1-click taskbar right-click menu for Device Manager and Check for updates.
//! - Apple / macOS System Settings style live-apply audio device manager (`src/apple_ui.rs`) with
//!   separated Output (Sound) and Input (Microphone) module cards, Apple capsule toggle switches,
//!   inline remarks, and Speaker/Headphone/Monitor icon classification.
//! - Dedicated compact Apple mini update card when checking updates (never opens the full manager).
//! - True native-speed double-click detection + automatic settings backup/restore across reinstalls.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod apple_ui;
mod audio;
mod double_click;
mod logic;
mod policy_config;
mod updater;

use apple_ui::FilterTab;
use audio::{AudioEvent, TopologyWatcher};
use double_click::DoubleClickWatcher;
use logic::{
    AudioDevice, ClickAction, ClickGate, Flow, Settings, format_choices_txt, format_menu_json,
    format_widget_json, json_escape, next_device,
};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use updater::{CURRENT_VERSION, UpdateState};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

enum Event {
    StdinLine(String),
    StdinClosed,
    Audio(AudioEvent),
    ConfigSaved,
    CheckUpdateFromPanel,
    CheckUpdateStandalone,
    FastDoubleClick,
    UpdateCheckDone(UpdateState),
    ManagerClosed,
}

fn emit_line(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes());
    let _ = out.write_all(b"\n");
    let _ = out.flush();
}

fn log_msg(msg: &str) {
    emit_line(&format!(r#"{{"log":"{}"}}"#, json_escape(msg)));
}

fn default_is_zh() -> bool {
    (unsafe { GetUserDefaultUILanguage() } & 0x03FF) == 0x04
}

fn backup_settings_path() -> Option<PathBuf> {
    if std::env::var_os("SOUNDSWAP_NO_BACKUP").is_some() {
        return None;
    }
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("SoundSwap").join("settings.ini"))
}

fn load_settings() -> Settings {
    if let Ok(text) = std::fs::read_to_string("settings.ini")
        && !text.trim().is_empty()
    {
        return Settings::parse(&text);
    }
    if let Some(backup) = backup_settings_path()
        && let Ok(text) = std::fs::read_to_string(&backup)
        && !text.trim().is_empty()
    {
        let _ = std::fs::write("settings.ini", &text);
        return Settings::parse(&text);
    }
    Settings::default()
}

fn save_settings(settings: &Settings) {
    let serialized = settings.serialize();
    let _ = std::fs::write("settings.ini", &serialized);
    if let Some(backup) = backup_settings_path() {
        let mut clean = settings.clone();
        clean.set("UpdateCheck", "");
        clean.set("OpenManager", "");
        if let Some(parent) = backup.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&backup, clean.serialize());
    }
}

struct State {
    settings: Settings,
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
    current_out: Option<String>,
    current_in: Option<String>,
    last_widget: String,
    last_menu: String,
    last_choices: String,
    update_state: UpdateState,
    click_gate: ClickGate,
    dbl_watcher: DoubleClickWatcher,
    saved_tx: Sender<()>,
    panel_upd_tx: Sender<()>,
    mini_upd_tx: Sender<()>,
    update_tx: Sender<UpdateState>,
    closed_tx: Sender<()>,
    zh: bool,
}

impl State {
    fn new(
        dbl_tx: Sender<()>,
        saved_tx: Sender<()>,
        panel_upd_tx: Sender<()>,
        mini_upd_tx: Sender<()>,
        update_tx: Sender<UpdateState>,
        closed_tx: Sender<()>,
    ) -> Self {
        // A fresh process never has the manager window open: clear any leftover switch state.
        let mut settings = load_settings();
        settings.set("OpenManager", "");
        save_settings(&settings);
        Self {
            settings,
            outputs: Vec::new(),
            inputs: Vec::new(),
            current_out: None,
            current_in: None,
            last_widget: String::new(),
            last_menu: String::new(),
            last_choices: String::new(),
            update_state: UpdateState::Idle,
            click_gate: ClickGate::new(),
            dbl_watcher: DoubleClickWatcher::new(dbl_tx),
            saved_tx,
            panel_upd_tx,
            mini_upd_tx,
            update_tx,
            closed_tx,
            zh: default_is_zh(),
        }
    }

    fn sync_device_picker(&mut self, force_save_ini: bool) {
        let choices = format_choices_txt(self.zh, CURRENT_VERSION);
        if choices != self.last_choices {
            let _ = std::fs::write("choices.txt", &choices);
            self.last_choices = choices;
        }
        let summary = self.settings.device_picker_summary(&self.outputs, &self.inputs, self.zh);
        let prev = self.settings.serialize();
        self.settings.set("DevicePicker", &summary);
        let next = self.settings.serialize();
        if force_save_ini || next != prev {
            save_settings(&self.settings);
        }
    }

    fn open_manager(&mut self, filter: FilterTab) {
        // The manager switch on the add-on page mirrors "is the panel open": ON while open.
        self.settings.set("OpenManager", "1");
        self.sync_device_picker(true);
        apple_ui::open(
            self.zh,
            filter,
            Some(self.saved_tx.clone()),
            Some(self.panel_upd_tx.clone()),
            Some(self.closed_tx.clone()),
        );
    }

    fn on_manager_closed(&mut self) {
        self.settings.set("OpenManager", "");
        self.sync_device_picker(true);
        self.publish();
    }

    fn reload_settings(&mut self) {
        self.settings = load_settings();
        self.sync_device_picker(true);
        self.publish();
    }

    fn refresh(&mut self) {
        self.outputs = audio::enumerate(Flow::Output).unwrap_or_default();
        self.inputs = audio::enumerate(Flow::Input).unwrap_or_default();
        self.current_out = audio::default_device_id(Flow::Output);
        self.current_in = audio::default_device_id(Flow::Input);
        self.sync_device_picker(false);
        self.publish();
    }

    fn publish(&mut self) {
        let cur_out = self.current_out.as_deref().and_then(|id| self.outputs.iter().find(|d| d.id == id));

        let widget = format_widget_json(cur_out, &self.settings);
        if widget != self.last_widget {
            emit_line(&widget);
            self.last_widget = widget;
        }

        let menu = format_menu_json(
            &self.outputs,
            self.current_out.as_deref(),
            &self.inputs,
            self.current_in.as_deref(),
            &self.settings,
        );
        if menu != self.last_menu {
            emit_line(&menu);
            self.last_menu = menu;
        }
    }

    fn cycle(&mut self, flow: Flow) {
        let enabled = match flow {
            Flow::Output => self.settings.enable_output(),
            Flow::Input => self.settings.enable_input(),
        };
        if !enabled {
            log_msg(&format!("cycle {:?}: disabled in settings", flow));
            return;
        }
        let selected = self.settings.selected_for(flow);
        let target = match flow {
            Flow::Output => next_device(&self.outputs, &selected, self.current_out.as_deref()).cloned(),
            Flow::Input => next_device(&self.inputs, &selected, self.current_in.as_deref()).cloned(),
        };
        let Some(dev) = target else {
            log_msg(&format!("cycle {:?}: need at least 2 active devices (or another selected device)", flow));
            return;
        };
        if let Err(err) = audio::switch_to(&dev.id, self.settings.switch_role()) {
            log_msg(&format!("failed to switch to {}: {err}", dev.name));
        } else {
            log_msg(&format!("switched {:?} to {}", flow, self.settings.display_name(&dev)));
            self.refresh();
        }
    }

    fn select_by_index(&mut self, flow: Flow, idx: usize) {
        let dev = match flow {
            Flow::Output => self.outputs.get(idx).cloned(),
            Flow::Input => self.inputs.get(idx).cloned(),
        };
        let Some(dev) = dev else { return };
        if let Err(err) = audio::switch_to(&dev.id, self.settings.switch_role()) {
            log_msg(&format!("failed to switch to {}: {err}", dev.name));
        } else {
            log_msg(&format!("selected {:?}: {}", flow, self.settings.display_name(&dev)));
            self.refresh();
        }
    }

    fn on_fast_double_click(&mut self) {
        self.click_gate.suppress_for(Instant::now(), Duration::from_millis(180));
        self.cycle(Flow::Output);
    }

    fn start_update_check(&mut self, open_mini_card: bool) {
        if self.update_state == UpdateState::Checking {
            if open_mini_card {
                apple_ui::open_update_card(self.zh, Some(self.mini_upd_tx.clone()));
            }
            return;
        }
        self.update_state = UpdateState::Checking;
        apple_ui::notify_update_state(UpdateState::Checking);
        if open_mini_card {
            apple_ui::open_update_card(self.zh, Some(self.mini_upd_tx.clone()));
        }
        let tx = self.update_tx.clone();
        std::thread::spawn(move || {
            let result = updater::check_now();
            let _ = tx.send(result);
        });
    }

    fn on_update_check_done(&mut self, result: UpdateState) {
        match &result {
            UpdateState::UpToDate => log_msg(&format!("update check: up to date (v{CURRENT_VERSION})")),
            UpdateState::UpdateAvailable(ver) => {
                log_msg(&format!("update check: v{ver} available (current v{CURRENT_VERSION})"))
            }
            UpdateState::Failed => log_msg("update check: failed to reach GitHub"),
            _ => {}
        }
        self.update_state = result.clone();
        apple_ui::notify_update_state(result);
    }

    fn handle_device_picker_set(&mut self, value: &str) {
        let trimmed = value.trim();
        match trimmed {
            "open_sound" | "open_config" => {
                self.sync_device_picker(true);
                self.open_manager(FilterTab::All);
            }
            "check_update" => {
                self.sync_device_picker(true);
                self.start_update_check(true);
            }
            "" => {
                self.settings.set_selected(Flow::Output, &[]);
                if self.settings.enable_input() {
                    self.settings.set_selected(Flow::Input, &[]);
                }
                self.sync_device_picker(true);
                self.publish();
            }
            _ => {
                self.sync_device_picker(true);
            }
        }
    }

    fn handle_command(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        let (word, rest) = trimmed.split_once(' ').unwrap_or((trimmed, ""));
        match word {
            "lang" => {
                self.zh = rest.trim().to_ascii_lowercase().starts_with("zh");
                self.sync_device_picker(false);
            }
            "set" => {
                let (key, value) = rest.split_once(' ').unwrap_or((rest, ""));
                if key == "DevicePicker" {
                    self.handle_device_picker_set(value);
                    return;
                }
                if key == "OpenManager" {
                    let on = matches!(value.trim(), "1" | "true");
                    if on {
                        self.open_manager(FilterTab::All);
                    } else {
                        self.settings.set("OpenManager", "");
                        self.sync_device_picker(true);
                        apple_ui::close_manager();
                    }
                    return;
                }
                if key == "ClickMode" {
                    self.dbl_watcher.cancel();
                }
                self.settings.set(key, value);
                self.sync_device_picker(true);
                self.publish();
            }
            "click" => match self.click_gate.on_click(self.settings.click_mode(), Instant::now()) {
                ClickAction::None => {}
                ClickAction::SwitchOutput => self.cycle(Flow::Output),
                ClickAction::ArmDoubleClick => self.dbl_watcher.arm(),
                ClickAction::OpenConfig => self.open_manager(FilterTab::All),
            },
            "open_config" => self.open_manager(FilterTab::All),
            "check_update" => self.start_update_check(true),
            "switch_output" => self.cycle(Flow::Output),
            "switch_input" => self.cycle(Flow::Input),
            "switch_both" => {
                if self.settings.enable_output() {
                    self.cycle(Flow::Output);
                }
                if self.settings.enable_input() {
                    self.cycle(Flow::Input);
                }
            }
            _ if trimmed.starts_with("out:") => {
                if let Ok(idx) = trimmed[4..].parse::<usize>() {
                    self.select_by_index(Flow::Output, idx);
                }
            }
            _ if trimmed.starts_with("in:") => {
                if let Ok(idx) = trimmed[3..].parse::<usize>() {
                    self.select_by_index(Flow::Input, idx);
                }
            }
            _ => {}
        }
    }
}

fn run_self_check() -> i32 {
    let outs = audio::enumerate(Flow::Output).unwrap_or_default();
    let ins = audio::enumerate(Flow::Input).unwrap_or_default();
    let cur_out = audio::default_device_id(Flow::Output);
    let cur_in = audio::default_device_id(Flow::Input);
    eprintln!("SoundSwap v{CURRENT_VERSION}");
    eprintln!("Outputs ({}):", outs.len());
    for d in &outs {
        let mark = if cur_out.as_deref() == Some(d.id.as_str()) { "*" } else { " " };
        eprintln!("  [{mark}] {:?} {} ({})", d.form, d.name, d.id);
    }
    eprintln!("Inputs ({}):", ins.len());
    for d in &ins {
        let mark = if cur_in.as_deref() == Some(d.id.as_str()) { "*" } else { " " };
        eprintln!("  [{mark}] {:?} {} ({})", d.form, d.name, d.id);
    }
    if let Some(id) = cur_out.as_deref() {
        match audio::switch_to(id, logic::SwitchRole::DefaultAndCommunications) {
            Ok(()) => eprintln!("IPolicyConfig::SetDefaultEndpoint(output) -> OK"),
            Err(e) => {
                eprintln!("IPolicyConfig::SetDefaultEndpoint(output) -> ERR: {e}");
                return 1;
            }
        }
    }
    if let Some(id) = cur_in.as_deref() {
        match audio::switch_to(id, logic::SwitchRole::DefaultAndCommunications) {
            Ok(()) => eprintln!("IPolicyConfig::SetDefaultEndpoint(input) -> OK"),
            Err(e) => {
                eprintln!("IPolicyConfig::SetDefaultEndpoint(input) -> ERR: {e}");
                return 1;
            }
        }
    }
    0
}

fn main() {
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--check") {
        let code = run_self_check();
        if com {
            unsafe { CoUninitialize() };
        }
        std::process::exit(code);
    }

    if args.iter().any(|a| a == "--check-update") {
        let res = updater::check_now();
        eprintln!("local=v{CURRENT_VERSION} result={res:?}");
        if com {
            unsafe { CoUninitialize() };
        }
        std::process::exit(if matches!(res, UpdateState::Failed) { 1 } else { 0 });
    }

    if let Some(pos) = args.iter().position(|a| a == "--render-preview")
        && let Some(path) = args.get(pos + 1)
    {
        let dark = args.iter().any(|a| a == "--dark");
        let banner = args.iter().any(|a| a == "--banner");
        let hover = args.iter().position(|a| a == "--hover").and_then(|i| args.get(i + 1)).map(String::as_str);
        let code = match apple_ui::render_preview_bmp(std::path::Path::new(path), dark, hover, banner) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("render preview failed: {e}");
                1
            }
        };
        if com {
            unsafe { CoUninitialize() };
        }
        std::process::exit(code);
    }

    if let Some(pos) = args.iter().position(|a| a == "--render-update-preview")
        && let Some(path) = args.get(pos + 1)
    {
        let dark = args.iter().any(|a| a == "--dark");
        let code = match apple_ui::render_update_preview_bmp(std::path::Path::new(path), dark) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("render update preview failed: {e}");
                1
            }
        };
        if com {
            unsafe { CoUninitialize() };
        }
        std::process::exit(code);
    }

    if args.iter().any(|a| a == "--config") {
        let filter = if args.iter().any(|a| a == "--mic") {
            FilterTab::Input
        } else if args.iter().any(|a| a == "--sound") {
            FilterTab::Output
        } else {
            FilterTab::All
        };
        apple_ui::run_blocking(default_is_zh(), filter);
        if com {
            unsafe { CoUninitialize() };
        }
        return;
    }

    let (tx, rx): (Sender<Event>, Receiver<Event>) = mpsc::channel();
    let (audio_tx, audio_rx) = mpsc::channel::<AudioEvent>();
    let (dbl_tx, dbl_rx) = mpsc::channel::<()>();
    let (saved_tx, saved_rx) = mpsc::channel::<()>();
    let (panel_upd_tx, panel_upd_rx) = mpsc::channel::<()>();
    let (mini_upd_tx, mini_upd_rx) = mpsc::channel::<()>();
    let (update_tx, update_rx) = mpsc::channel::<UpdateState>();
    let (closed_tx, closed_rx) = mpsc::channel::<()>();

    let tx_audio = tx.clone();
    std::thread::spawn(move || {
        while let Ok(ev) = audio_rx.recv() {
            if tx_audio.send(Event::Audio(ev)).is_err() {
                break;
            }
        }
    });

    let tx_dbl = tx.clone();
    std::thread::spawn(move || {
        while dbl_rx.recv().is_ok() {
            if tx_dbl.send(Event::FastDoubleClick).is_err() {
                break;
            }
        }
    });

    let tx_saved = tx.clone();
    std::thread::spawn(move || {
        while saved_rx.recv().is_ok() {
            if tx_saved.send(Event::ConfigSaved).is_err() {
                break;
            }
        }
    });

    let tx_panel_upd = tx.clone();
    std::thread::spawn(move || {
        while panel_upd_rx.recv().is_ok() {
            if tx_panel_upd.send(Event::CheckUpdateFromPanel).is_err() {
                break;
            }
        }
    });

    let tx_mini_upd = tx.clone();
    std::thread::spawn(move || {
        while mini_upd_rx.recv().is_ok() {
            if tx_mini_upd.send(Event::CheckUpdateStandalone).is_err() {
                break;
            }
        }
    });

    let tx_upd = tx.clone();
    std::thread::spawn(move || {
        while let Ok(st) = update_rx.recv() {
            if tx_upd.send(Event::UpdateCheckDone(st)).is_err() {
                break;
            }
        }
    });

    let tx_closed = tx.clone();
    std::thread::spawn(move || {
        while closed_rx.recv().is_ok() {
            if tx_closed.send(Event::ManagerClosed).is_err() {
                break;
            }
        }
    });

    let tx_stdin = tx.clone();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            match line {
                Ok(l) => {
                    if tx_stdin.send(Event::StdinLine(l)).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = tx_stdin.send(Event::StdinClosed);
    });

    let _watcher = TopologyWatcher::start(audio_tx).ok();
    let mut state = State::new(dbl_tx, saved_tx, panel_upd_tx, mini_upd_tx, update_tx, closed_tx);
    state.refresh();

    loop {
        match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(Event::StdinLine(line)) => state.handle_command(&line),
            Ok(Event::StdinClosed) => break,
            Ok(Event::ConfigSaved) => state.reload_settings(),
            Ok(Event::CheckUpdateFromPanel) => state.start_update_check(false),
            Ok(Event::CheckUpdateStandalone) => state.start_update_check(true),
            Ok(Event::FastDoubleClick) => state.on_fast_double_click(),
            Ok(Event::UpdateCheckDone(st)) => state.on_update_check_done(st),
            Ok(Event::ManagerClosed) => state.on_manager_closed(),
            Ok(Event::Audio(AudioEvent::TopologyChanged)) => state.refresh(),
            Err(mpsc::RecvTimeoutError::Timeout) => state.refresh(),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    drop(state);
    drop(_watcher);
    if com {
        unsafe { CoUninitialize() };
    }
}
