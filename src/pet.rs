use crate::win32::*;
use core::ptr;

const REG_SUBKEY: &str = "Software\\MarioPetWidget";
const REG_CONFIG_VALUE: &str = "Config";
const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "MarioPetWidget";
const CONFIG_MAGIC: u64 = 0x5A;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Behavior {
    Patrol = 0,
    Chill = 1,
    Follow = 2,
}

/// Preferences and persistent coin count packed into a single `u64`.
///
/// Layout:
/// - `0..16`  : `last_x: i16`
/// - `16..19` : `costume: u8` (`0..=4`)
/// - `19..21` : `size_idx: u8` (`0`=2x, `1`=3x, `2`=4x)
/// - `21..23` : `behavior: u8` (`0`=Patrol, `1`=Chill, `2`=Follow)
/// - `23`     : `topmost: bool`
/// - `24`     : reserved
/// - `25..57` : `coins: u32`
/// - `57..64` : `magic: 0x5A`
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Settings(pub u64);

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

impl Settings {
    pub const AUTO_X: i16 = i16::MIN;

    pub const fn new() -> Self {
        let x = (Self::AUTO_X as u16) as u64;
        let size = 1u64 << 19; // 3x default
        let topmost = 1u64 << 23;
        let magic = CONFIG_MAGIC << 57;
        Self(x | size | topmost | magic)
    }

    pub const fn last_x(self) -> i16 {
        (self.0 & 0xFFFF) as u16 as i16
    }

    pub fn set_last_x(&mut self, x: i32) {
        let cx = x.clamp((i16::MIN + 1) as i32, i16::MAX as i32) as i16 as u16 as u64;
        self.0 = (self.0 & !0xFFFF) | cx;
    }

    pub const fn costume(self) -> u8 {
        let c = ((self.0 >> 16) & 0x7) as u8;
        if c < 5 { c } else { 0 }
    }

    pub fn set_costume(&mut self, c: u8) {
        self.0 = (self.0 & !(0x7 << 16)) | (((c.min(4)) as u64) << 16);
    }

    pub const fn size_idx(self) -> u8 {
        let s = ((self.0 >> 19) & 0x3) as u8;
        if s <= 2 { s } else { 1 }
    }

    pub fn set_size_idx(&mut self, s: u8) {
        self.0 = (self.0 & !(0x3 << 19)) | (((s.min(2)) as u64) << 19);
    }

    pub const fn pixel_scale(self) -> i32 {
        match self.size_idx() {
            0 => 2,
            2 => 4,
            _ => 3,
        }
    }

    pub const fn behavior(self) -> Behavior {
        match (self.0 >> 21) & 0x3 {
            1 => Behavior::Chill,
            2 => Behavior::Follow,
            _ => Behavior::Patrol,
        }
    }

    pub fn set_behavior(&mut self, b: Behavior) {
        self.0 = (self.0 & !(0x3 << 21)) | (((b as u8) as u64) << 21);
    }

    pub const fn topmost(self) -> bool {
        ((self.0 >> 23) & 1) != 0
    }

    pub fn set_topmost(&mut self, v: bool) {
        self.0 = (self.0 & !(1 << 23)) | ((v as u64) << 23);
    }

    pub const fn coins(self) -> u32 {
        ((self.0 >> 25) & 0xFFFF_FFFF) as u32
    }

    pub fn add_coin(&mut self) {
        let next = self.coins().saturating_add(1) as u64;
        self.0 = (self.0 & !(0xFFFF_FFFF << 25)) | (next << 25);
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PetAction {
    Idle,
    Walk,
    Jump,
    BlockRun,
    Sit,
    Sleep,
    Wave,
    Hold,
    Fall,
}

pub struct MarioPet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing_right: bool,
    pub action: PetAction,
    pub ticks_in_action: u16,
    pub action_duration: u16,
    pub frame_counter: u32,
    pub dragging: bool,
    pub rng_state: u32,

    // ? Block & Coin mini-event inside the sprite window
    pub block_active: bool,
    pub block_used: bool,
    pub block_bump_ticks: u8,
    pub block_ttl: u16,
    pub coin_ticks: u8, // >0 while spinning coin floats up
}

impl MarioPet {
    pub fn new(init_x: i32, ground_y: i32) -> Self {
        Self {
            x: init_x as f32,
            y: ground_y as f32,
            vx: 1.8,
            vy: 0.0,
            facing_right: true,
            action: PetAction::Wave,
            ticks_in_action: 0,
            action_duration: 24,
            frame_counter: 0,
            dragging: false,
            rng_state: 0x9E37_79B9,
            block_active: false,
            block_used: false,
            block_bump_ticks: 0,
            block_ttl: 0,
            coin_ticks: 0,
        }
    }

    fn next_rand(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        x
    }

    pub fn trigger_block_event(&mut self, ground_y: i32, scale_factor: f32) {
        if self.dragging {
            return;
        }
        self.y = ground_y as f32;
        self.action = PetAction::BlockRun;
        self.ticks_in_action = 0;
        self.action_duration = 56;
        self.vy = -3.6 * scale_factor;
        self.vx = 0.0;
        self.block_active = true;
        self.block_used = false;
        self.block_bump_ticks = 0;
        self.block_ttl = 55;
    }

    pub fn trigger_happy_hop(&mut self, ground_y: i32, scale_factor: f32) {
        if self.dragging {
            return;
        }
        if (self.y - ground_y as f32).abs() < 2.0 {
            self.vy = -3.0 * scale_factor;
        }
        self.action = PetAction::Jump;
        self.ticks_in_action = 0;
        self.action_duration = 28;
        self.coin_ticks = 24;
    }

    pub fn force_nap(&mut self, ground_y: i32) {
        self.dragging = false;
        self.y = ground_y as f32;
        self.vy = 0.0;
        self.vx = 0.0;
        self.block_active = false;
        self.action = PetAction::Sleep;
        self.ticks_in_action = 0;
        self.action_duration = 120;
    }

    pub fn wake_up(&mut self, behavior: Behavior) {
        self.action = match behavior {
            Behavior::Chill => PetAction::Idle,
            _ => PetAction::Walk,
        };
        self.vx = if self.facing_right { 1.8 } else { -1.8 };
        self.ticks_in_action = 0;
        self.action_duration = 70;
    }

    /// Advances simulation by 1 tick. Returns `true` if a coin was collected this tick.
    pub fn step(
        &mut self,
        min_x: i32,
        max_x: i32,
        ground_y: i32,
        cursor_x: i32,
        behavior: Behavior,
        scale_factor: f32,
    ) -> bool {
        let mut earned_coin = false;
        self.frame_counter = self.frame_counter.wrapping_add(1);
        self.ticks_in_action = self.ticks_in_action.saturating_add(1);

        if self.coin_ticks > 0 {
            self.coin_ticks -= 1;
        }
        if self.block_bump_ticks > 0 {
            self.block_bump_ticks -= 1;
        }
        if self.block_active {
            if self.block_ttl > 0 {
                self.block_ttl -= 1;
            }
            if self.block_ttl == 0 {
                self.block_active = false;
            }
        }

        if self.dragging {
            self.action = PetAction::Hold;
            return false;
        }

        let g_y = ground_y as f32;

        match self.action {
            PetAction::Fall | PetAction::Jump => {
                self.vy += 0.45 * scale_factor;
                self.y += self.vy;
                if self.y >= g_y {
                    self.y = g_y;
                    self.vy = 0.0;
                    self.action = PetAction::Wave;
                    self.ticks_in_action = 0;
                    self.action_duration = 16;
                }
            }
            PetAction::BlockRun => {
                self.vy += 0.46 * scale_factor;
                self.y += self.vy;
                let apex = g_y - 10.5 * scale_factor;
                if !self.block_used && self.y <= apex && self.vy < 0.0 {
                    self.vy = 0.9 * scale_factor;
                    self.block_used = true;
                    self.block_bump_ticks = 8;
                    self.coin_ticks = 26;
                    earned_coin = true;
                }
                if self.y >= g_y {
                    self.y = g_y;
                    self.vy = 0.0;
                    self.action = PetAction::Wave;
                    self.ticks_in_action = 0;
                    self.action_duration = 20;
                }
            }
            PetAction::Walk => {
                if behavior == Behavior::Follow {
                    let target = (cursor_x as f32) - (24.0 * scale_factor);
                    let diff = target - self.x;
                    if diff.abs() > 14.0 * scale_factor {
                        self.facing_right = diff > 0.0;
                        let speed = 2.4 * scale_factor;
                        self.x += if self.facing_right { speed } else { -speed };
                    } else {
                        self.action = PetAction::Idle;
                        self.ticks_in_action = 0;
                        self.action_duration = 18;
                    }
                } else {
                    let speed = 1.7 * scale_factor;
                    self.x += if self.facing_right { speed } else { -speed };
                    if self.x <= min_x as f32 {
                        self.x = min_x as f32;
                        self.facing_right = true;
                    } else if self.x >= max_x as f32 {
                        self.x = max_x as f32;
                        self.facing_right = false;
                    }
                }
                if self.ticks_in_action >= self.action_duration {
                    self.choose_next_action(ground_y, behavior, scale_factor);
                }
            }
            PetAction::Idle | PetAction::Sit | PetAction::Sleep | PetAction::Wave => {
                if behavior == Behavior::Follow {
                    let target = (cursor_x as f32) - (24.0 * scale_factor);
                    if (target - self.x).abs() > 42.0 * scale_factor {
                        self.action = PetAction::Walk;
                        self.ticks_in_action = 0;
                        self.action_duration = 40;
                        return false;
                    }
                }
                if self.ticks_in_action >= self.action_duration {
                    self.choose_next_action(ground_y, behavior, scale_factor);
                }
            }
            PetAction::Hold => {
                self.action = PetAction::Fall;
            }
        }

        earned_coin
    }

    fn choose_next_action(&mut self, ground_y: i32, behavior: Behavior, scale_factor: f32) {
        let roll = self.next_rand() % 100;
        self.ticks_in_action = 0;
        match behavior {
            Behavior::Patrol => {
                if roll < 52 {
                    self.action = PetAction::Walk;
                    if (self.next_rand() % 4) == 0 {
                        self.facing_right = !self.facing_right;
                    }
                    self.action_duration = 45 + (self.next_rand() % 65) as u16;
                } else if roll < 70 {
                    self.action = PetAction::Idle;
                    self.action_duration = 28 + (self.next_rand() % 30) as u16;
                } else if roll < 86 {
                    self.trigger_block_event(ground_y, scale_factor);
                } else {
                    self.action = PetAction::Sleep;
                    self.action_duration = 70 + (self.next_rand() % 60) as u16;
                }
            }
            Behavior::Chill => {
                if roll < 45 {
                    self.action = PetAction::Idle;
                    self.action_duration = 35 + (self.next_rand() % 35) as u16;
                } else if roll < 65 {
                    self.trigger_block_event(ground_y, scale_factor);
                } else if roll < 80 {
                    self.action = PetAction::Sit;
                    self.action_duration = 45;
                } else {
                    self.action = PetAction::Sleep;
                    self.action_duration = 75;
                }
            }
            Behavior::Follow => {
                if roll < 65 {
                    self.action = PetAction::Idle;
                    self.action_duration = 25;
                } else if roll < 85 {
                    self.action = PetAction::Wave;
                    self.action_duration = 22;
                } else {
                    self.trigger_block_event(ground_y, scale_factor);
                }
            }
        }
    }

    /// Adaptive timer interval in milliseconds to keep idle/sleeping CPU near zero.
    pub fn desired_timer_ms(&self) -> u32 {
        match self.action {
            PetAction::Sleep | PetAction::Sit if !self.block_active && self.coin_ticks == 0 => 320,
            PetAction::Idle if !self.block_active && self.coin_ticks == 0 => 180,
            _ => 42,
        }
    }
}

pub fn load_settings() -> Settings {
    let mut subkey_w = [0u16; 48];
    let mut val_w = [0u16; 16];
    encode_utf16(REG_SUBKEY, &mut subkey_w);
    encode_utf16(REG_CONFIG_VALUE, &mut val_w);

    let mut hkey: HKEY = 0;
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return Settings::new();
        }
        let mut raw: u64 = 0;
        let mut ty: DWORD = 0;
        let mut size: DWORD = 8;
        let status = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut ty,
            &mut raw as *mut u64 as *mut BYTE,
            &mut size,
        );
        RegCloseKey(hkey);
        if status == 0 && ty == REG_QWORD && size == 8 && ((raw >> 57) & 0x7F) == CONFIG_MAGIC {
            Settings(raw)
        } else {
            Settings::new()
        }
    }
}

pub fn save_settings(settings: Settings) {
    let mut subkey_w = [0u16; 48];
    let mut val_w = [0u16; 16];
    encode_utf16(REG_SUBKEY, &mut subkey_w);
    encode_utf16(REG_CONFIG_VALUE, &mut val_w);

    let mut hkey: HKEY = 0;
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        ) == 0
        {
            let raw = settings.0;
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_QWORD,
                &raw as *const u64 as *const BYTE,
                8,
            );
            RegCloseKey(hkey);
        }
    }
}

pub fn is_autostart_enabled() -> bool {
    let mut subkey_w = [0u16; 64];
    let mut val_w = [0u16; 32];
    encode_utf16(RUN_SUBKEY, &mut subkey_w);
    encode_utf16(RUN_VALUE, &mut val_w);

    let mut hkey: HKEY = 0;
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let mut size: DWORD = 0;
        let mut ty: DWORD = 0;
        let ok = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut ty,
            ptr::null_mut(),
            &mut size,
        ) == 0;
        RegCloseKey(hkey);
        ok && size > 2
    }
}

pub fn set_autostart(enable: bool) -> bool {
    let mut subkey_w = [0u16; 64];
    let mut val_w = [0u16; 32];
    encode_utf16(RUN_SUBKEY, &mut subkey_w);
    encode_utf16(RUN_VALUE, &mut val_w);

    let mut hkey: HKEY = 0;
    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            KEY_WRITE,
            &mut hkey,
        ) != 0
        {
            return false;
        }
        let ok = if enable {
            let mut path = [0u16; 300];
            path[0] = b'"' as u16;
            let len = GetModuleFileNameW(0, path[1..].as_mut_ptr(), 296) as usize;
            if len == 0 || len >= 296 {
                RegCloseKey(hkey);
                return false;
            }
            path[1 + len] = b'"' as u16;
            path[2 + len] = 0;
            let bytes = ((len + 3) * 2) as DWORD;
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_SZ,
                path.as_ptr() as *const BYTE,
                bytes,
            ) == 0
        } else {
            RegDeleteValueW(hkey, val_w.as_ptr()) == 0
        };
        RegCloseKey(hkey);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_settings_and_coins_roundtrip() {
        let mut s = Settings::new();
        assert_eq!(s.costume(), 0);
        assert_eq!(s.size_idx(), 1);
        assert_eq!(s.pixel_scale(), 3);
        assert!(s.topmost());
        assert_eq!(s.coins(), 0);

        s.set_last_x(640);
        s.set_costume(1);
        s.set_size_idx(2);
        s.set_behavior(Behavior::Follow);
        s.set_topmost(false);
        s.add_coin();
        s.add_coin();

        assert_eq!(s.last_x(), 640);
        assert_eq!(s.costume(), 1);
        assert_eq!(s.size_idx(), 2);
        assert_eq!(s.pixel_scale(), 4);
        assert_eq!(s.behavior(), Behavior::Follow);
        assert!(!s.topmost());
        assert_eq!(s.coins(), 2);
    }

    #[test]
    fn mario_block_jump_earns_coin_and_lands() {
        let mut pet = MarioPet::new(200, 900);
        pet.trigger_block_event(900, 3.0);
        assert!(pet.block_active);

        let mut earned = false;
        for _ in 0..80 {
            if pet.step(0, 1000, 900, 500, Behavior::Patrol, 3.0) {
                earned = true;
            }
        }
        assert!(earned);
        assert!(pet.block_used);
        assert_eq!(pet.y, 900.0);
    }
}
