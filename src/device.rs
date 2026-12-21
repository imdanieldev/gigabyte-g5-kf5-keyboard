//! Direct Win32 access to the GIGABYTE/Clevo ACPI backlight device.
//!
//! No vendor executable or vendor DLL is loaded by this module. The device
//! interface and IOCTL layouts were recovered from ControlCenter's keyboard
//! package and verified against the local G5 KF5 hardware.

use crate::keyboard::{
    brightness_command, color_command, led_commands, mode_commands, Capabilities, KeyboardKind,
    KeyboardState, Rgb,
};
use std::ffi::c_void;

type Handle = *mut c_void;
type Dword = u32;
type Bool = i32;

const INVALID_HANDLE: Handle = usize::MAX as Handle;
const GENERIC_READ_WRITE: Dword = 0xC000_0000;
const FILE_SHARE_READ_WRITE: Dword = 0x0000_0003;
const OPEN_EXISTING: Dword = 3;
const FILE_ATTRIBUTE_NORMAL: Dword = 0x80;
const IOCTL_SETTINGS: Dword = 0x0032_240c;
const IOCTL_DCHU: Dword = 0x0032_2400;
const SETTINGS_SIZE: usize = 0x1000;
const DCHU_PACKET_SIZE: usize = 0x420;
const DCHU_RESPONSE_SIZE: usize = 0x40c;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const DEVICE_GUID: Guid = Guid {
    data1: 0x8699_4c74,
    data2: 0xad43,
    data3: 0x4812,
    data4: [0xb7, 0xe7, 0x0c, 0x42, 0x0b, 0x5c, 0x5f, 0xd7],
};

// GUID stored in the WMI packet, in Windows GUID byte order.
const DCHU_WMI_GUID: [u8; 16] = [
    0xe4, 0x24, 0xf2, 0x93, 0xdc, 0xfb, 0xbf, 0x4b, 0xad, 0xd6, 0xdb, 0x71, 0xbd, 0xc0, 0xaf, 0xad,
];

#[link(name = "cfgmgr32")]
extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(
        length: *mut Dword,
        interface_guid: *const Guid,
        device_instance: *const u16,
        flags: Dword,
    ) -> Dword;
    fn CM_Get_Device_Interface_ListW(
        interface_guid: *const Guid,
        device_instance: *const u16,
        buffer: *mut c_void,
        buffer_length: Dword,
        flags: Dword,
    ) -> Dword;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        name: *const u16,
        desired_access: Dword,
        share_mode: Dword,
        security_attributes: *mut c_void,
        creation_disposition: Dword,
        flags_and_attributes: Dword,
        template_file: Handle,
    ) -> Handle;
    fn DeviceIoControl(
        device: Handle,
        io_control_code: Dword,
        input_buffer: *mut c_void,
        input_size: Dword,
        output_buffer: *mut c_void,
        output_size: Dword,
        bytes_returned: *mut Dword,
        overlapped: *mut c_void,
    ) -> Bool;
    fn CloseHandle(handle: Handle) -> Bool;
    fn GetLastError() -> Dword;
}

pub struct AcpiDevice {
    handle: Handle,
    path: String,
}

impl AcpiDevice {
    pub fn open() -> Result<Self, String> {
        let path = find_device_path()?;
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ_WRITE,
                FILE_SHARE_READ_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            )
        };
        if handle.is_null() || handle == INVALID_HANDLE {
            return Err(win_error("Could not open the ACPI keyboard device"));
        }
        Ok(Self { handle, path })
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn read_settings(&self, page: u8, offset: u16, length: usize) -> Result<Vec<u8>, String> {
        let start = page as usize * 256 + offset as usize;
        if start
            .checked_add(length)
            .map_or(true, |end| end > SETTINGS_SIZE)
        {
            return Err("Requested settings range is outside the ACPI page".into());
        }
        let mut input = [0u8; 12];
        input[4..8].copy_from_slice(&0x1000_0000u32.to_le_bytes());
        let mut output = vec![0u8; SETTINGS_SIZE];
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_SETTINGS,
                input.as_mut_ptr().cast(),
                input.len() as Dword,
                output.as_mut_ptr().cast(),
                output.len() as Dword,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(win_error("ACPI settings read failed"));
        }
        Ok(output[start..start + length].to_vec())
    }

    pub fn write_settings(&self, page: u8, offset: u16, data: &[u8]) -> Result<(), String> {
        let start = page as usize * 256 + offset as usize;
        if start
            .checked_add(data.len())
            .map_or(true, |end| end > SETTINGS_SIZE)
            || data.len() > u16::MAX as usize
        {
            return Err("Requested settings write is outside the ACPI page".into());
        }
        let mut input = vec![0u8; 0x1008];
        input[0..4].copy_from_slice(&1u32.to_le_bytes());
        input[4..6].copy_from_slice(&(start as u16).to_le_bytes());
        input[6..8].copy_from_slice(&(data.len() as u16).to_le_bytes());
        input[8..8 + data.len()].copy_from_slice(data);
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_SETTINGS,
                input.as_mut_ptr().cast(),
                input.len() as Dword,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(win_error("ACPI settings write failed"));
        }
        Ok(())
    }

    pub fn read_keyboard_state(&self) -> Result<KeyboardState, String> {
        let page = self.read_settings(2, 0, 256)?;
        KeyboardState::from_page2(&page)
    }

    pub fn read_capabilities(&self) -> Result<Capabilities, String> {
        let _capabilities_96 = self.get_dchu_integer(96).unwrap_or(0);
        let capabilities_122 = self.get_dchu_integer(122).unwrap_or(0);
        Ok(Capabilities {
            logo: capabilities_122 & (1 << 18) != 0,
            light_bar: capabilities_122 & (1 << 12) != 0,
        })
    }

    pub fn apply_keyboard_state(
        &self,
        state: &KeyboardState,
        capabilities: Capabilities,
    ) -> Result<KeyboardState, String> {
        match state.kind {
            KeyboardKind::Rgb => self.apply_rgb(state, capabilities)?,
            KeyboardKind::White => self.apply_white(state)?,
            KeyboardKind::PerKey => {
                return Err("Per-key RGB is detected, but this version currently supports zoned RGB and white backlights".into())
            }
            KeyboardKind::Unsupported => {
                return Err(format!("Keyboard type {} is not supported", state.raw_type))
            }
        }
        self.read_keyboard_state()
    }

    /// Send one host-rendered animation frame without changing the saved
    /// static color registers. This is the same color channel used by the
    /// vendor's SetColor method.
    pub fn set_software_colors(
        &self,
        state: &KeyboardState,
        colors: [Rgb; 3],
        single_zone: bool,
        _capabilities: Capabilities,
    ) -> Result<(), String> {
        if state.kind != KeyboardKind::Rgb {
            return Err("Software effects require a zoned RGB keyboard".into());
        }
        if !state.rgb.enabled {
            return Err("Turn on the backlight before starting an effect".into());
        }
        let colors = if single_zone { [colors[0]; 3] } else { colors };
        for (part, color) in [1u8, 2, 3].into_iter().zip(colors) {
            self.set_dchu_data(103, &color_command(state.rgb.keyboard_type, part, color))?;
        }
        Ok(())
    }

    fn apply_rgb(&self, state: &KeyboardState, capabilities: Capabilities) -> Result<(), String> {
        let rgb = &state.rgb;
        self.write_settings(2, 32, &[rgb.mode])?;
        if rgb.brightness > 0 {
            self.write_settings(2, 35, &[rgb.brightness])?;
        }
        self.write_settings(2, 80, &[rgb.enabled as u8])?;

        self.write_settings(2, 81, &rgb.all.to_array())?;
        self.write_settings(2, 84, &[rgb.left_enabled as u8])?;
        self.write_settings(2, 85, &rgb.left.to_array())?;
        self.write_settings(2, 88, &[rgb.middle_enabled as u8])?;
        self.write_settings(2, 89, &rgb.middle.to_array())?;
        self.write_settings(2, 92, &[rgb.right_enabled as u8])?;
        self.write_settings(2, 93, &rgb.right.to_array())?;
        self.write_settings(2, 96, &[rgb.touchpad_enabled as u8])?;
        self.write_settings(2, 97, &rgb.touchpad.to_array())?;
        self.write_settings(2, 100, &[rgb.logo_enabled as u8])?;
        self.write_settings(2, 101, &rgb.logo.to_array())?;
        self.write_settings(2, 104, &[rgb.light_bar_enabled as u8])?;
        self.write_settings(2, 105, &rgb.light_bar.to_array())?;

        if rgb.enabled {
            self.set_dchu_data(103, &brightness_command(rgb.brightness))?;
        }
        for command in mode_commands(rgb, capabilities) {
            self.set_dchu_data(103, &command)?;
        }
        let led = led_commands(rgb, capabilities);
        if let Some(command) = led.power_reset {
            self.set_dchu_data(103, &command)?;
        }
        self.set_dchu_data(103, &led.mask)
    }

    fn apply_white(&self, state: &KeyboardState) -> Result<(), String> {
        let white = &state.white;
        let level = if white.enabled { white.brightness } else { 0 };
        self.write_settings(2, 35, &[level])?;
        self.write_settings(2, 80, &[white.enabled as u8])?;
        // WhiteKB.SetBrightnessLevel writes a four-byte level when synchronizing state.
        self.set_dchu_data(39, &[level, 0, 0, 0])
    }

    fn get_dchu_integer(&self, command: u32) -> Result<u32, String> {
        let response = self.dchu_ioctl(command, &[])?;
        parse_dchu_integer(&response)
    }

    fn set_dchu_data(&self, command: u32, data: &[u8]) -> Result<(), String> {
        self.dchu_ioctl(command, data).map(|_| ())
    }

    fn dchu_ioctl(&self, command: u32, data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() > 256 {
            return Err("DCHU payload cannot exceed 256 bytes".into());
        }
        let mut input = vec![0u8; DCHU_PACKET_SIZE];
        input[0..16].copy_from_slice(&DCHU_WMI_GUID);
        input[20..24].copy_from_slice(b"_DSM");
        input[24..28].copy_from_slice(&command.to_le_bytes());
        input[28..30].copy_from_slice(&0x0104u16.to_le_bytes());
        input[30..34].copy_from_slice(&0x0100_0002u32.to_le_bytes());
        input[34..34 + data.len()].copy_from_slice(data);
        let mut output = vec![0u8; DCHU_RESPONSE_SIZE];
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_DCHU,
                input.as_mut_ptr().cast(),
                input.len() as Dword,
                output.as_mut_ptr().cast(),
                output.len() as Dword,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(win_error("ACPI DCHU command failed"));
        }
        Ok(output)
    }
}

impl Drop for AcpiDevice {
    fn drop(&mut self) {
        if !self.handle.is_null() && self.handle != INVALID_HANDLE {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

fn find_device_path() -> Result<String, String> {
    let mut length = 0u32;
    let status = unsafe {
        CM_Get_Device_Interface_List_SizeW(&mut length, &DEVICE_GUID, std::ptr::null(), 0)
    };
    if status != 0 || length == 0 {
        return Err(format!(
            "ACPI keyboard interface was not found (CM error {status})"
        ));
    }
    let mut buffer = vec![0u16; length as usize];
    let status = unsafe {
        CM_Get_Device_Interface_ListW(
            &DEVICE_GUID,
            std::ptr::null(),
            buffer.as_mut_ptr().cast(),
            length,
            0,
        )
    };
    if status != 0 {
        return Err(format!(
            "Could not enumerate the ACPI keyboard interface (CM error {status})"
        ));
    }
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    if end == 0 {
        return Err("The ACPI keyboard interface returned an empty device path".into());
    }
    Ok(String::from_utf16_lossy(&buffer[..end]))
}

fn parse_dchu_integer(response: &[u8]) -> Result<u32, String> {
    if response.len() < 20 {
        return Err("DCHU response is too short".into());
    }
    let count = u32::from_le_bytes(response[8..12].try_into().unwrap()) as usize;
    let mut cursor = 12usize;
    for _ in 0..count {
        if cursor + 4 > response.len() {
            break;
        }
        let kind = u16::from_le_bytes([response[cursor], response[cursor + 1]]);
        let length = u16::from_le_bytes([response[cursor + 2], response[cursor + 3]]) as usize;
        if kind == 0 && length >= 4 && cursor + 8 <= response.len() {
            return Ok(u32::from_le_bytes(
                response[cursor + 4..cursor + 8].try_into().unwrap(),
            ));
        }
        cursor = cursor.saturating_add(4 + length);
    }
    Err("DCHU response did not contain an integer value".into())
}

fn win_error(context: &str) -> String {
    let code = unsafe { GetLastError() };
    format!("{context} (Windows error {code})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_codes_match_recovered_values() {
        assert_eq!(IOCTL_SETTINGS, 0x0032_240c);
        assert_eq!(IOCTL_DCHU, 0x0032_2400);
    }

    #[test]
    fn parses_integer_tlv_response() {
        let mut response = vec![0u8; 20];
        response[8..12].copy_from_slice(&1u32.to_le_bytes());
        response[14..16].copy_from_slice(&4u16.to_le_bytes());
        response[16..20].copy_from_slice(&0x7002_0053u32.to_le_bytes());
        assert_eq!(parse_dchu_integer(&response).unwrap(), 0x7002_0053);
    }
}
