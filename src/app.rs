use gigabyte_rgb_studio::device::AcpiDevice;
use gigabyte_rgb_studio::effects;
use gigabyte_rgb_studio::keyboard::{
    Capabilities, EffectKind, KeyboardKind, KeyboardState, Rgb, RgbMode, Zone,
};
use std::time::{Duration, Instant};

const FRAME_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Clone, Debug)]
pub struct AnimationState {
    pub active: bool,
    pub restore_needed: bool,
    pub started: Instant,
    pub last_frame: Instant,
    pub colors: [Rgb; 3],
    last_sent_colors: Option<[Rgb; 3]>,
}

impl Default for AnimationState {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            active: false,
            restore_needed: false,
            started: now,
            last_frame: now,
            colors: [Rgb::BLACK; 3],
            last_sent_colors: None,
        }
    }
}

impl AnimationState {
    fn start(&mut self, colors: [Rgb; 3]) {
        let now = Instant::now();
        self.active = true;
        self.restore_needed = true;
        self.started = now;
        self.last_frame = now;
        self.colors = colors;
        self.last_sent_colors = None;
    }

    fn stop(&mut self) {
        self.active = false;
        self.last_sent_colors = None;
    }

    fn mark_restored(&mut self) {
        self.active = false;
        self.restore_needed = false;
        self.last_sent_colors = None;
    }
}

/// Owns the desired keyboard state and serializes all device access on the
/// UI thread. The UI never reads the device in a repaint loop.
pub struct App {
    pub device: Option<AcpiDevice>,
    pub state: KeyboardState,
    pub capabilities: Capabilities,
    pub selected_zone: Zone,
    pub effect: EffectKind,
    pub animation: AnimationState,
    /// 25 = 0.25x, 100 = 1x, 200 = 2x.
    pub speed_percent: u8,
    pub auto_off_enabled: bool,
    pub auto_off_seconds: u32,
    pub auto_off_deadline: Option<Instant>,
    pub message: String,
    pub error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        match load_device() {
            Ok((device, state, capabilities)) => {
                let effect = effect_from_state(&state);
                Self {
                    device: Some(device),
                    state,
                    capabilities,
                    selected_zone: Zone::All,
                    effect,
                    animation: AnimationState::default(),
                    speed_percent: 100,
                    auto_off_enabled: false,
                    auto_off_seconds: 30,
                    auto_off_deadline: None,
                    message: "Device connected. Choose a look and apply it.".into(),
                    error: None,
                }
            }
            Err(error) => Self {
                device: None,
                state: offline_state(),
                capabilities: Capabilities::default(),
                selected_zone: Zone::All,
                effect: EffectKind::All,
                animation: AnimationState::default(),
                speed_percent: 100,
                auto_off_enabled: false,
                auto_off_seconds: 30,
                auto_off_deadline: None,
                message: String::new(),
                error: Some(error),
            },
        }
    }

    /// KB type 6/22 exposes one physical channel. Type 2 is the three-zone
    /// variant; keeping this distinction prevents misleading zone controls.
    pub fn is_single_zone(&self) -> bool {
        matches!(self.state.raw_type, 6 | 22)
    }

    pub fn available_zones(&self) -> Vec<Zone> {
        if self.is_single_zone() {
            return vec![Zone::All];
        }
        let mut zones = vec![Zone::All, Zone::Left, Zone::Middle, Zone::Right];
        if self.capabilities.logo {
            zones.push(Zone::Logo);
        }
        if self.capabilities.light_bar {
            zones.push(Zone::LightBar);
        }
        zones
    }

    pub fn available_effects(&self) -> Vec<EffectKind> {
        EffectKind::for_layout(self.is_single_zone()).to_vec()
    }

    pub fn selected_color(&self) -> Rgb {
        self.state.rgb.color_for_zone(self.selected_zone)
    }

    pub fn preview_colors(&self) -> [Rgb; 3] {
        if self.animation.active {
            self.animation.colors
        } else {
            self.base_colors()
        }
    }

    pub fn is_running(&self) -> bool {
        self.animation.active
    }

    pub fn select_zone(&mut self, zone: Zone) {
        if self.is_single_zone() {
            self.selected_zone = Zone::All;
        } else if self.available_zones().contains(&zone) {
            self.selected_zone = zone;
        }
    }

    pub fn set_color(&mut self, color: Rgb) {
        if self.state.kind != KeyboardKind::Rgb {
            return;
        }
        self.animation.stop();
        self.auto_off_deadline = None;
        let zone = if self.is_single_zone() {
            Zone::All
        } else {
            self.selected_zone
        };
        self.state.rgb.set_zone_color(zone, color);
        if zone == Zone::All {
            self.state.rgb.mode = RgbMode::All.as_u8();
            self.effect = EffectKind::All;
            self.selected_zone = Zone::All;
        } else {
            self.state.rgb.mode = RgbMode::Custom.as_u8();
            self.effect = EffectKind::Custom;
        }
        self.message = "Color ready. Apply to update the backlight.".into();
    }

    pub fn select_effect(&mut self, effect: EffectKind) {
        if self.state.kind != KeyboardKind::Rgb || !effect.is_available(self.is_single_zone()) {
            return;
        }
        self.effect = effect;
        self.animation.stop();
        self.auto_off_deadline = None;
        let single_zone = self.is_single_zone();
        self.state.rgb.mode = match effect {
            EffectKind::Custom => RgbMode::Custom,
            EffectKind::All => RgbMode::All,
            _ if single_zone => RgbMode::All,
            _ => RgbMode::Custom,
        }
        .as_u8();
        self.state.rgb.left_enabled = true;
        self.state.rgb.middle_enabled = true;
        self.state.rgb.right_enabled = true;
        if effect.is_software() && !self.state.rgb.enabled {
            self.state.rgb.enabled = true;
            if self.state.rgb.brightness == 0 {
                self.state.rgb.brightness = 2;
            }
        }
        if single_zone || effect == EffectKind::All {
            self.selected_zone = Zone::All;
        }
        self.message = format!("{} ready. Apply to start.", effect.label());
    }

    pub fn set_brightness(&mut self, value: u8) {
        self.animation.stop();
        self.auto_off_deadline = None;
        match self.state.kind {
            KeyboardKind::Rgb => self.state.rgb.set_display_brightness(value),
            KeyboardKind::White => self.state.white.set_display_brightness(value),
            _ => {}
        }
        self.message = "Brightness ready. Apply to update.".into();
    }

    pub fn toggle_power(&mut self) {
        self.animation.stop();
        self.auto_off_deadline = None;
        match self.state.kind {
            KeyboardKind::Rgb => {
                let rgb = &mut self.state.rgb;
                rgb.enabled = !rgb.enabled;
                if rgb.enabled && rgb.brightness == 0 {
                    rgb.brightness = 2;
                }
            }
            KeyboardKind::White => {
                let white = &mut self.state.white;
                white.enabled = !white.enabled;
                if white.enabled && white.brightness == 0 {
                    white.brightness = 2;
                }
            }
            _ => {}
        }
        self.message = "Power setting ready. Apply to update.".into();
    }

    pub fn set_speed_percent(&mut self, value: u8) {
        self.speed_percent = value.clamp(25, 200);
    }

    pub fn set_auto_off_enabled(&mut self, enabled: bool) {
        self.auto_off_enabled = enabled;
        if enabled && self.animation.active {
            self.auto_off_deadline =
                Some(Instant::now() + Duration::from_secs(self.auto_off_seconds.max(1) as u64));
            self.message = format!(
                "Auto-off will turn the backlight off after {} seconds.",
                self.auto_off_seconds
            );
        } else {
            self.auto_off_deadline = None;
            if !enabled {
                self.message = "Auto-off disabled.".into();
            }
        }
    }

    pub fn set_auto_off_seconds(&mut self, seconds: u32) {
        self.auto_off_seconds = seconds.clamp(5, 300);
        if self.animation.active && self.auto_off_enabled {
            self.auto_off_deadline =
                Some(Instant::now() + Duration::from_secs(self.auto_off_seconds as u64));
        }
    }

    pub fn apply(&mut self) {
        let software_effect = self.effect.is_software() && self.state.kind == KeyboardKind::Rgb;
        if software_effect {
            self.normalize_software_mode();
            if !self.state.rgb.enabled {
                self.state.rgb.enabled = true;
                if self.state.rgb.brightness == 0 {
                    self.state.rgb.brightness = 2;
                }
            }
        }
        let result = match self.device.as_ref() {
            Some(device) => device.apply_keyboard_state(&self.state, self.capabilities),
            None => Err("Connect the ACPI keyboard device first.".into()),
        };
        match result {
            Ok(state) => {
                self.state = state;
                self.error = None;
                if software_effect {
                    let colors = self.base_colors();
                    self.animation.start(colors);
                    self.auto_off_deadline = if self.auto_off_enabled {
                        Some(
                            Instant::now()
                                + Duration::from_secs(self.auto_off_seconds.max(1) as u64),
                        )
                    } else {
                        None
                    };
                    self.message = format!("{} is running.", self.effect.label());
                } else {
                    self.animation.mark_restored();
                    self.auto_off_deadline = None;
                    self.message = "Applied and read back successfully.".into();
                }
            }
            Err(error) => {
                self.animation.stop();
                self.error = Some(error);
                self.message.clear();
            }
        }
    }

    /// Stop a running host effect and restore the saved static state. This is
    /// also used when the window closes, so an effect never remains orphaned.
    pub fn stop(&mut self) {
        if !self.animation.active && !self.animation.restore_needed {
            return;
        }
        self.animation.stop();
        self.auto_off_deadline = None;
        if self.effect.is_software() {
            self.normalize_software_mode();
        }
        let result = match self.device.as_ref() {
            Some(device) => device.apply_keyboard_state(&self.state, self.capabilities),
            None => return,
        };
        match result {
            Ok(state) => {
                self.state = state;
                self.animation.mark_restored();
                self.effect = if self.is_single_zone() {
                    EffectKind::All
                } else {
                    EffectKind::Custom
                };
                self.message = "Effect stopped. Static lighting restored.".into();
                self.error = None;
            }
            Err(error) => {
                self.error = Some(error);
                self.message.clear();
            }
        }
    }

    /// Advance a running software effect. Device writes are throttled to 20
    /// FPS and duplicate frames are skipped; there is no readback on repaint.
    pub fn tick(&mut self) -> bool {
        if !self.animation.active || !self.effect.is_software() {
            return false;
        }
        if self.auto_off_enabled
            && self
                .auto_off_deadline
                .map_or(false, |deadline| Instant::now() >= deadline)
        {
            return self.auto_off();
        }

        let now = Instant::now();
        if now.duration_since(self.animation.last_frame) < FRAME_INTERVAL {
            return false;
        }
        self.animation.last_frame = now;
        let elapsed = now.duration_since(self.animation.started).as_secs_f32();
        let speed = self.speed_percent as f32 / 100.0;
        let single_zone = self.is_single_zone();
        let colors = effects::frame(self.effect, elapsed, speed, self.base_colors(), single_zone);
        if self.animation.last_sent_colors == Some(colors) {
            return false;
        }
        let result = match self.device.as_ref() {
            Some(device) => {
                device.set_software_colors(&self.state, colors, single_zone, self.capabilities)
            }
            None => Err("Connect the ACPI keyboard device first.".into()),
        };
        match result {
            Ok(()) => {
                self.animation.colors = colors;
                self.animation.last_sent_colors = Some(colors);
                true
            }
            Err(error) => {
                self.animation.stop();
                self.error = Some(error);
                self.message.clear();
                true
            }
        }
    }

    pub fn refresh(&mut self) {
        if self.animation.restore_needed {
            self.stop();
        }
        self.animation.stop();
        self.auto_off_deadline = None;
        match load_device() {
            Ok((device, state, capabilities)) => {
                self.effect = effect_from_state(&state);
                self.device = Some(device);
                self.state = state;
                self.capabilities = capabilities;
                if !self.available_zones().contains(&self.selected_zone) {
                    self.selected_zone = Zone::All;
                }
                self.error = None;
                self.message = "Device state refreshed.".into();
            }
            Err(error) => {
                self.device = None;
                self.state = offline_state();
                self.effect = EffectKind::All;
                self.animation.mark_restored();
                self.error = Some(error);
            }
        }
    }

    pub fn close(&mut self) {
        self.stop();
    }

    fn auto_off(&mut self) -> bool {
        self.animation.stop();
        self.auto_off_deadline = None;
        self.normalize_software_mode();
        self.state.rgb.enabled = false;
        let result = match self.device.as_ref() {
            Some(device) => device.apply_keyboard_state(&self.state, self.capabilities),
            None => return true,
        };
        match result {
            Ok(state) => {
                self.state = state;
                self.error = None;
                self.message = "Auto-off completed; the backlight is off.".into();
                self.animation.mark_restored();
            }
            Err(error) => {
                self.error = Some(error);
                self.message.clear();
            }
        }
        true
    }

    fn normalize_software_mode(&mut self) {
        self.state.rgb.mode = if self.is_single_zone() {
            RgbMode::All
        } else {
            RgbMode::Custom
        }
        .as_u8();
    }

    fn base_colors(&self) -> [Rgb; 3] {
        if self.is_single_zone() {
            [self.state.rgb.all; 3]
        } else {
            [
                self.state.rgb.left,
                self.state.rgb.middle,
                self.state.rgb.right,
            ]
        }
    }
}

fn effect_from_state(state: &KeyboardState) -> EffectKind {
    let effect = match state.rgb.mode() {
        Some(mode) => EffectKind::from_firmware(mode),
        None => EffectKind::All,
    };
    if matches!(state.raw_type, 6 | 22) && !effect.is_available(true) {
        EffectKind::All
    } else if state.kind != KeyboardKind::Rgb {
        EffectKind::All
    } else {
        effect
    }
}

fn offline_state() -> KeyboardState {
    KeyboardState {
        kind: KeyboardKind::Unsupported,
        raw_type: 0,
        ..KeyboardState::default()
    }
}

fn load_device() -> Result<(AcpiDevice, KeyboardState, Capabilities), String> {
    let device = AcpiDevice::open()?;
    let state = device.read_keyboard_state()?;
    let capabilities = device.read_capabilities()?;
    Ok((device, state, capabilities))
}
