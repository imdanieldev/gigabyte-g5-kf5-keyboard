//! Pure keyboard state and protocol encoding, independent of Win32.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_slice(bytes: &[u8]) -> Self {
        Self::new(
            bytes.first().copied().unwrap_or(0),
            bytes.get(1).copied().unwrap_or(0),
            bytes.get(2).copied().unwrap_or(0),
        )
    }

    pub fn to_array(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyboardKind {
    White,
    Rgb,
    PerKey,
    Unsupported,
}

impl KeyboardKind {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            1 => Self::White,
            2 | 6 | 22 => Self::Rgb,
            3 | 19 | 35 | 51 | 243 => Self::PerKey,
            _ => Self::Unsupported,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::White => "White backlight",
            Self::Rgb => "RGB backlight",
            Self::PerKey => "Per-key RGB",
            Self::Unsupported => "Unsupported keyboard",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RgbMode {
    Random,
    Custom,
    Breath,
    Cycle,
    Wave,
    Dance,
    Tempo,
    Flash,
    All,
}

impl RgbMode {
    pub const ALL: [Self; 9] = [
        Self::Custom,
        Self::All,
        Self::Breath,
        Self::Random,
        Self::Cycle,
        Self::Wave,
        Self::Dance,
        Self::Tempo,
        Self::Flash,
    ];

    pub fn from_u8(value: u8) -> Option<Self> {
        Some(match value {
            0 => Self::Random,
            1 => Self::Custom,
            2 => Self::Breath,
            3 => Self::Cycle,
            4 => Self::Wave,
            5 => Self::Dance,
            6 => Self::Tempo,
            7 => Self::Flash,
            8 => Self::All,
            _ => return None,
        })
    }

    pub fn as_u8(self) -> u8 {
        match self {
            Self::Random => 0,
            Self::Custom => 1,
            Self::Breath => 2,
            Self::Cycle => 3,
            Self::Wave => 4,
            Self::Dance => 5,
            Self::Tempo => 6,
            Self::Flash => 7,
            Self::All => 8,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Custom => "Custom zones",
            Self::All => "One color",
            Self::Breath => "Breathing",
            Self::Random => "Random",
            Self::Cycle => "Color cycle",
            Self::Wave => "Wave",
            Self::Dance => "Dance",
            Self::Tempo => "Tempo",
            Self::Flash => "Flash",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Custom => "Independent left, center and right colors",
            Self::All => "One color across the keyboard",
            Self::Breath => "A soft breathing pulse",
            Self::Random => "Random color effects",
            Self::Cycle => "Smooth color cycling",
            Self::Wave => "A moving light wave",
            Self::Dance => "Playful dancing colors",
            Self::Tempo => "Rhythmic light pulses",
            Self::Flash => "Sharp flashing effect",
        }
    }
}

/// User-visible lighting modes. Dynamic modes are rendered by the application
/// instead of relying on firmware animation commands, which are not consistent
/// across Clevo/Insyde keyboard revisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Custom,
    All,
    Smooth,
    Breath,
    Random,
    Wave,
    Dance,
    Tempo,
    Flash,
    Aurora,
    Ocean,
    Pulse,
}

impl EffectKind {
    pub const ALL: [Self; 12] = [
        Self::Custom,
        Self::All,
        Self::Smooth,
        Self::Breath,
        Self::Random,
        Self::Wave,
        Self::Dance,
        Self::Tempo,
        Self::Flash,
        Self::Aurora,
        Self::Ocean,
        Self::Pulse,
    ];

    /// A one-zone keyboard cannot show spatial waves or independent dancing
    /// zones. Keep the effects which remain meaningful when every key shares
    /// one color, and leave the more experimental modes to zoned hardware.
    pub const SINGLE_ZONE: [Self; 6] = [
        Self::All,
        Self::Smooth,
        Self::Breath,
        Self::Aurora,
        Self::Ocean,
        Self::Pulse,
    ];

    pub fn for_layout(single_zone: bool) -> &'static [Self] {
        if single_zone {
            &Self::SINGLE_ZONE
        } else {
            &Self::ALL
        }
    }

    pub fn is_available(self, single_zone: bool) -> bool {
        Self::for_layout(single_zone).contains(&self)
    }

    pub fn from_firmware(mode: RgbMode) -> Self {
        match mode {
            RgbMode::Custom => Self::Custom,
            RgbMode::All => Self::All,
            RgbMode::Breath => Self::Breath,
            RgbMode::Random => Self::Random,
            RgbMode::Cycle => Self::Smooth,
            RgbMode::Wave => Self::Wave,
            RgbMode::Dance => Self::Dance,
            RgbMode::Tempo => Self::Tempo,
            RgbMode::Flash => Self::Flash,
        }
    }

    pub fn is_software(self) -> bool {
        !matches!(self, Self::Custom | Self::All)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Custom => "Custom zones",
            Self::All => "Static",
            Self::Smooth => "Spectrum",
            Self::Breath => "Breathing",
            Self::Random => "Random",
            Self::Wave => "Wave",
            Self::Dance => "Dance",
            Self::Tempo => "Tempo",
            Self::Flash => "Flash",
            Self::Aurora => "Aurora",
            Self::Ocean => "Ocean",
            Self::Pulse => "Pulse",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Custom => "Independent colors for supported zones",
            Self::All => "A calm, single color",
            Self::Smooth => "A slow, continuous rainbow fade",
            Self::Breath => "A gentle breathing pulse in your color",
            Self::Random => "Changing random colors",
            Self::Wave => "A phase-shifted color wave",
            Self::Dance => "Playful color movement",
            Self::Tempo => "Rhythmic color pulses",
            Self::Flash => "Alternating color flashes",
            Self::Aurora => "Soft aurora palette drift",
            Self::Ocean => "Cool ocean-blue palette drift",
            Self::Pulse => "Soft repeating neon pulses",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    All,
    Left,
    Middle,
    Right,
    Logo,
    LightBar,
}

impl Zone {
    pub const ALL: [Self; 6] = [
        Self::All,
        Self::Left,
        Self::Middle,
        Self::Right,
        Self::Logo,
        Self::LightBar,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Left => "Left zone",
            Self::Middle => "Center zone",
            Self::Right => "Right zone",
            Self::Logo => "Logo",
            Self::LightBar => "Light bar",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbState {
    pub keyboard_type: u8,
    pub mode: u8,
    pub enabled: bool,
    /// Firmware brightness level: 1 (low) through 4 (maximum).
    pub brightness: u8,
    pub all: Rgb,
    pub left: Rgb,
    pub middle: Rgb,
    pub right: Rgb,
    pub touchpad: Rgb,
    pub logo: Rgb,
    pub light_bar: Rgb,
    pub left_enabled: bool,
    pub middle_enabled: bool,
    pub right_enabled: bool,
    pub touchpad_enabled: bool,
    pub logo_enabled: bool,
    pub light_bar_enabled: bool,
}

impl Default for RgbState {
    fn default() -> Self {
        Self {
            keyboard_type: 6,
            mode: RgbMode::All.as_u8(),
            enabled: true,
            brightness: 2,
            all: Rgb::new(0, 180, 255),
            left: Rgb::new(0, 120, 255),
            middle: Rgb::new(0, 180, 255),
            right: Rgb::new(120, 80, 255),
            touchpad: Rgb::BLACK,
            logo: Rgb::new(0, 255, 0),
            light_bar: Rgb::new(0, 0, 255),
            left_enabled: true,
            middle_enabled: true,
            right_enabled: true,
            touchpad_enabled: true,
            logo_enabled: true,
            light_bar_enabled: true,
        }
    }
}

impl RgbState {
    pub fn from_page2(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 108 {
            return Err("The ACPI settings page is shorter than expected".into());
        }
        Ok(Self {
            keyboard_type: bytes[4],
            mode: bytes[32],
            enabled: bytes[80] != 0,
            brightness: bytes[35].min(4),
            all: Rgb::from_slice(&bytes[81..84]),
            left_enabled: bytes[84] != 0,
            left: Rgb::from_slice(&bytes[85..88]),
            middle_enabled: bytes[88] != 0,
            middle: Rgb::from_slice(&bytes[89..92]),
            right_enabled: bytes[92] != 0,
            right: Rgb::from_slice(&bytes[93..96]),
            touchpad_enabled: bytes[96] != 0,
            touchpad: Rgb::from_slice(&bytes[97..100]),
            logo_enabled: bytes[100] != 0,
            logo: Rgb::from_slice(&bytes[101..104]),
            light_bar_enabled: bytes[104] != 0,
            light_bar: Rgb::from_slice(&bytes[105..108]),
        })
    }

    pub fn mode(&self) -> Option<RgbMode> {
        RgbMode::from_u8(self.mode)
    }

    pub fn color_for_zone(&self, zone: Zone) -> Rgb {
        match zone {
            Zone::All => self.all,
            Zone::Left => self.left,
            Zone::Middle => self.middle,
            Zone::Right => self.right,
            Zone::Logo => self.logo,
            Zone::LightBar => self.light_bar,
        }
    }

    pub fn set_zone_color(&mut self, zone: Zone, color: Rgb) {
        match zone {
            Zone::All => self.all = color,
            Zone::Left => self.left = color,
            Zone::Middle => self.middle = color,
            Zone::Right => self.right = color,
            Zone::Logo => self.logo = color,
            Zone::LightBar => self.light_bar = color,
        }
    }

    pub fn display_brightness(&self) -> u8 {
        if self.enabled {
            self.brightness.clamp(1, 4)
        } else {
            0
        }
    }

    pub fn set_display_brightness(&mut self, value: u8) {
        if value == 0 {
            self.enabled = false;
        } else {
            self.enabled = true;
            self.brightness = value.clamp(1, 4);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhiteState {
    pub brightness: u8,
    pub enabled: bool,
}

impl WhiteState {
    pub fn from_page2(bytes: &[u8]) -> Self {
        Self {
            brightness: bytes.get(35).copied().unwrap_or(2).min(5),
            enabled: bytes.get(80).copied().unwrap_or(0) != 0,
        }
    }

    pub fn display_brightness(&self) -> u8 {
        if self.enabled {
            self.brightness.clamp(1, 5)
        } else {
            0
        }
    }

    pub fn set_display_brightness(&mut self, value: u8) {
        if value == 0 {
            self.enabled = false;
        } else {
            self.enabled = true;
            self.brightness = value.clamp(1, 5);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardState {
    pub kind: KeyboardKind,
    pub raw_type: u8,
    pub rgb: RgbState,
    pub white: WhiteState,
}

impl KeyboardState {
    pub fn from_page2(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 108 {
            return Err("The ACPI settings page is shorter than expected".into());
        }
        let raw_type = bytes[4];
        Ok(Self {
            kind: KeyboardKind::from_raw(raw_type),
            raw_type,
            rgb: RgbState::from_page2(bytes)?,
            white: WhiteState::from_page2(bytes),
        })
    }
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self {
            kind: KeyboardKind::Rgb,
            raw_type: 6,
            rgb: RgbState::default(),
            white: WhiteState {
                brightness: 2,
                enabled: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub logo: bool,
    pub light_bar: bool,
}

pub fn brightness_command(level: u8) -> [u8; 4] {
    let value = match level {
        1 => 47,
        2 => 95,
        3 => 143,
        4 => 191,
        _ => 0,
    };
    (-201_326_592i32 + value).to_le_bytes()
}

pub fn effect_command(mode: RgbMode) -> Option<[u8; 4]> {
    let value: u32 = match mode {
        RgbMode::Random => 0x7000_0000,
        // RGBKB.SetBreathMode: 0xA000 | (2 << 16) | 0x10000000.
        RgbMode::Breath => 0x1002_a000,
        RgbMode::Cycle => 0x3301_0000,
        RgbMode::Wave => 0xb000_0000,
        RgbMode::Dance => 0x8000_0000,
        RgbMode::Tempo => 0x9000_0000,
        RgbMode::Flash => 0xa000_0000,
        RgbMode::Custom | RgbMode::All => return None,
    };
    Some(value.to_le_bytes())
}

pub fn color_command(keyboard_type: u8, part: u8, color: Rgb) -> [u8; 4] {
    let part_code = match part {
        1 => 0xf0,
        2 => 0xf1,
        3 => 0xf2,
        8 => 0xf3,
        7 => 0xf6,
        _ => 0,
    };
    let value = if keyboard_type == 6 || keyboard_type == 22 {
        let mut value = ((color.b as u32) << 16) | ((color.r as u32) << 8) | color.g as u32;
        if color.r == 0 && color.g == 255 && color.b == 127 {
            value = 0x46_0000 | ((color.r as u32) << 8) | color.g as u32;
        }
        value
    } else {
        let blue = (200.0 * color.b as f64 / 255.0 + 0.5).floor() as u32;
        (blue << 16) | ((color.r as u32) << 8) | color.g as u32
    };
    ((part_code as u32) << 24).wrapping_add(value).to_le_bytes()
}

/// Commands which apply colors and/or an effect for the current mode.
pub fn mode_commands(state: &RgbState, capabilities: Capabilities) -> Vec<[u8; 4]> {
    let mut commands = Vec::new();
    let mode = state.mode().unwrap_or(RgbMode::Wave);
    match mode {
        RgbMode::Custom | RgbMode::Breath => {
            commands.push(color_command(state.keyboard_type, 1, state.left));
            commands.push(color_command(state.keyboard_type, 2, state.middle));
            commands.push(color_command(state.keyboard_type, 3, state.right));
            if capabilities.logo {
                commands.push(color_command(state.keyboard_type, 7, state.logo));
            }
            if capabilities.light_bar {
                commands.push(color_command(state.keyboard_type, 8, state.light_bar));
            }
        }
        RgbMode::All => {
            for part in [1, 2, 3] {
                commands.push(color_command(state.keyboard_type, part, state.all));
            }
            if capabilities.logo {
                commands.push(color_command(state.keyboard_type, 7, state.logo));
            }
            if capabilities.light_bar {
                commands.push(color_command(state.keyboard_type, 8, state.light_bar));
            }
        }
        _ => {}
    }
    if let Some(command) = effect_command(mode) {
        commands.push(command);
    }
    commands
}

pub struct LedCommands {
    pub power_reset: Option<[u8; 4]>,
    pub mask: [u8; 4],
}

pub fn led_commands(state: &RgbState, capabilities: Capabilities) -> LedCommands {
    let touchpad_active = state.touchpad_enabled && state.touchpad != Rgb::BLACK;
    let base = if touchpad_active { 1 } else { 7 };
    if !state.enabled {
        return LedCommands {
            power_reset: Some(0xf400_0000u32.to_le_bytes()),
            mask: 0xe000_0000u32.wrapping_add(base).to_le_bytes(),
        };
    }

    let mut mask = base;
    mask |= 1 << 12;
    mask |= (state.logo_enabled as u32) << 13;
    if capabilities.light_bar {
        mask |= (state.light_bar_enabled as u32) << 15;
    } else {
        mask |= (state.touchpad_enabled as u32) << 15;
    }
    mask |= (state.left_enabled as u32) << 16;
    mask |= (state.middle_enabled as u32) << 17;
    mask |= (state.right_enabled as u32) << 18;
    LedCommands {
        power_reset: None,
        mask: 0xe000_0000u32.wrapping_add(mask).to_le_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rgb_register_layout() {
        let mut page = [0u8; 256];
        page[4] = 6;
        page[32] = 8;
        page[35] = 2;
        page[80] = 1;
        page[81..84].copy_from_slice(&[1, 2, 3]);
        page[85..88].copy_from_slice(&[4, 5, 6]);
        let state = RgbState::from_page2(&page).unwrap();
        assert_eq!(state.keyboard_type, 6);
        assert_eq!(state.mode(), Some(RgbMode::All));
        assert_eq!(state.all, Rgb::new(1, 2, 3));
        assert_eq!(state.left, Rgb::new(4, 5, 6));
        assert!(state.enabled);
    }

    #[test]
    fn brightness_matches_firmware_values() {
        assert_eq!(brightness_command(0), [0, 0, 0, 0xf4]);
        assert_eq!(brightness_command(2), [0x5f, 0, 0, 0xf4]);
        assert_eq!(brightness_command(4), [0xbf, 0, 0, 0xf4]);
    }

    #[test]
    fn effect_commands_match_recovered_constants() {
        assert_eq!(effect_command(RgbMode::Random), Some([0, 0, 0, 0x70]));
        assert_eq!(effect_command(RgbMode::Breath), Some([0, 0xa0, 2, 0x10]));
        assert_eq!(effect_command(RgbMode::Wave), Some([0, 0, 0, 0xb0]));
        assert_eq!(effect_command(RgbMode::Cycle), Some([0, 0, 1, 0x33]));
        assert_eq!(effect_command(RgbMode::Custom), None);
    }

    #[test]
    fn type_six_color_uses_bgr_layout() {
        assert_eq!(
            color_command(6, 1, Rgb::new(0x11, 0x22, 0x33)),
            [0x22, 0x11, 0x33, 0xf0]
        );
    }

    #[test]
    fn single_zone_layout_keeps_only_meaningful_effects() {
        let effects = EffectKind::for_layout(true);
        assert!(effects.contains(&EffectKind::Smooth));
        assert!(effects.contains(&EffectKind::Aurora));
        assert!(!effects.contains(&EffectKind::Wave));
        assert!(!effects.contains(&EffectKind::Dance));
        assert!(!effects.contains(&EffectKind::Flash));
        assert!(!effects.contains(&EffectKind::Custom));
    }
}
