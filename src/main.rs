#![cfg_attr(not(test), windows_subsystem = "windows")]

mod comments;
mod pet;
mod render;
mod sprites;
mod surfaces;
mod win32;

use comments::{AppMonitor, COMMENT_LANG_NAMES, CommentEvent, CommentLang, SpeechPriority};
use core::ffi::c_void;
use core::ptr;
use pet::{
    Behavior, MarioPet, PetAction, Settings, is_autostart_enabled, load_settings, save_settings,
    set_autostart,
};
use render::{BubbleCache, PetGeometry, compute_geometry, render_pet_window, update_speech_bubble};
use sprites::{COSTUMES, MARIO_IDLE, sample_sprite};
use surfaces::{
    choose_warp_surface, collect_warp_surfaces, find_drop_surface, validate_perched_surface,
};
use win32::*;

const WM_APP_TRAY: UINT = WM_APP + 1;
const TIMER_ANIM: usize = 1;
const TRAY_UID: UINT = 1;

const CMD_SURPRISE: usize = 3000;
const CMD_SPAWN_BLOCK: usize = 3001;
const CMD_NAP_WAKE: usize = 3002;
const CMD_TOPMOST: usize = 3003;
const CMD_SHOW_HIDE: usize = 3004;
const CMD_AUTOSTART: usize = 3005;
const CMD_RESET_COINS: usize = 3006;
const CMD_STAR_POWER: usize = 3007;
const CMD_PIPE_WARP: usize = 3008;
const CMD_DANCE: usize = 3009;
const CMD_DROP_TASKBAR: usize = 3010;
const CMD_COMMENTS: usize = 3011;
const CMD_EXIT: usize = 3099;

const CMD_COSTUME_BASE: usize = 3100;
const CMD_SIZE_BASE: usize = 3200;
const CMD_BEHAVIOR_BASE: usize = 3300;
const CMD_LANG_BASE: usize = 3400;

struct AppState {
    hwnd: HWND,
    bubble_hwnd: HWND,
    bubble_cache: BubbleCache,
    settings: Settings,
    pet: MarioPet,
    geom: PetGeometry,
    dpi: u32,
    work: RECT,
    drag_offset: POINT,
    moved_during_drag: bool,
    visible: bool,
    tray_icon: HICON,
    cur_timer_ms: u32,
    app_monitor: AppMonitor,
    last_app_poll_ms: u64,
}

impl AppState {
    fn new(dpi: u32, tray_icon: HICON) -> Self {
        let settings = load_settings();
        let geom = compute_geometry(settings.pixel_scale(), dpi);
        let mut work = RECT::default();
        unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0)
        };
        let ground_y = work.bottom - geom.ground_offset_y;
        let max_x = (work.right - geom.win_w).max(work.left);
        let init_x = if settings.last_x() == Settings::AUTO_X {
            (work.right - geom.win_w - 140).max(work.left)
        } else {
            (settings.last_x() as i32).clamp(work.left, max_x)
        };
        let pet = MarioPet::new_with_options(
            init_x,
            ground_y,
            settings.comments_enabled(),
            settings.comment_lang(),
        );
        let now_ms = unsafe { GetTickCount64() };
        let initial_fg = unsafe { GetForegroundWindow() };
        Self {
            hwnd: 0,
            bubble_hwnd: 0,
            bubble_cache: BubbleCache::default(),
            settings,
            pet,
            geom,
            dpi,
            work,
            drag_offset: POINT::default(),
            moved_during_drag: false,
            visible: true,
            tray_icon,
            cur_timer_ms: 42,
            app_monitor: AppMonitor::new(now_ms, initial_fg, 0, 0),
            last_app_poll_ms: now_ms,
        }
    }

    fn ground_y(&self) -> i32 {
        if self.pet.perched_hwnd != 0 {
            self.pet.surface_top - self.geom.ground_offset_y
        } else {
            self.work.bottom - self.geom.ground_offset_y
        }
    }

    fn min_perch_top(&self) -> i32 {
        self.work.top + 14 * self.geom.scale
    }

    fn bubble_bounds(&self) -> RECT {
        if self.hwnd != 0 {
            unsafe {
                let hmon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
                if hmon != 0 {
                    let mut mi = MONITORINFO {
                        cbSize: core::mem::size_of::<MONITORINFO>() as DWORD,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(hmon, &mut mi) != FALSE {
                        return mi.rcWork;
                    }
                }
            }
        }
        self.work
    }

    fn sync_active_surface(&mut self) -> (i32, i32, i32) {
        let taskbar_gy = self.work.bottom - self.geom.ground_offset_y;
        let min_top = self.min_perch_top();

        if self.pet.perched_hwnd != 0 {
            let center_x = self.pet.x as i32 + self.geom.win_w / 2;
            if let Some(surf) = validate_perched_surface(
                self.pet.perched_hwnd,
                &self.work,
                self.geom.win_w + 8,
                min_top,
                center_x,
                self.hwnd,
            ) {
                let dx = surf.left - self.pet.surface_left;
                self.pet.x += dx as f32;
                let gy = surf.top - self.geom.ground_offset_y;
                if !matches!(
                    self.pet.action,
                    PetAction::Jump | PetAction::BlockRun | PetAction::Fall
                ) {
                    self.pet.y = gy as f32;
                }
                self.pet.surface_left = surf.left;
                self.pet.surface_top = surf.top;
                let max_x = (surf.right - self.geom.win_w).max(surf.left);
                self.pet.x = self.pet.x.clamp(surf.left as f32, max_x as f32);
                return (surf.left, max_x, gy);
            }
            // Window closed, minimized, maximized, or occluded: drop smoothly.
            if !self.pet.dragging
                && !matches!(self.pet.action, PetAction::PipeEnter | PetAction::PipeExit)
            {
                self.pet.trigger_fall(true);
            } else {
                self.pet.perched_hwnd = 0;
            }
        }

        let max_x = (self.work.right - self.geom.win_w).max(self.work.left);
        (self.work.left, max_x, taskbar_gy)
    }

    fn refresh_work_area(&mut self) {
        unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut self.work as *mut RECT as *mut c_void,
                0,
            );
        }
    }

    fn render(&mut self) {
        let gy = self.ground_y();
        render_pet_window(
            self.hwnd,
            &self.pet,
            &self.geom,
            self.settings.costume(),
            gy,
        );
        let bounds = self.bubble_bounds();
        update_speech_bubble(
            self.bubble_hwnd,
            &mut self.bubble_cache,
            &self.pet,
            &self.geom,
            gy,
            &bounds,
            self.dpi,
            self.visible,
            self.settings.topmost(),
        );
    }
}

fn update_anim_timer(state: &mut AppState) {
    let desired = if state.visible {
        state.pet.desired_timer_ms()
    } else {
        1000
    };
    if desired != state.cur_timer_ms {
        state.cur_timer_ms = desired;
        unsafe {
            KillTimer(state.hwnd, TIMER_ANIM);
            SetTimer(state.hwnd, TIMER_ANIM, desired, ptr::null());
        }
    }
}

fn manage_tray_icon(hwnd: HWND, icon: HICON, msg: DWORD, coins: u32) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: core::mem::size_of::<NOTIFYICONDATAW>() as DWORD,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_APP_TRAY,
        hIcon: icon,
        szTip: [0; 128],
        dwState: 0,
        dwStateMask: 0,
        szInfo: [0; 256],
        uTimeoutOrVersion: NOTIFYICON_VERSION_4,
        szInfoTitle: [0; 64],
        dwInfoFlags: 0,
        guidItem: GUID::default(),
        hBalloonIcon: 0,
    };

    let mut tip_buf = [0u8; 64];
    let tip_s = format_label_u32(b"Mario Desktop Pet  (Coins: ", coins, b")", &mut tip_buf);
    encode_utf16(tip_s, &mut nid.szTip);

    unsafe {
        Shell_NotifyIconW(msg, &nid);
        if msg == NIM_ADD {
            Shell_NotifyIconW(NIM_SETVERSION, &nid);
        }
    }
}

fn format_label_u32<'a>(prefix: &[u8], mut v: u32, suffix: &[u8], out: &'a mut [u8]) -> &'a str {
    let mut n = prefix.len().min(out.len());
    out[..n].copy_from_slice(&prefix[..n]);

    if v == 0 {
        if n < out.len() {
            out[n] = b'0';
            n += 1;
        }
    } else {
        let mut tmp = [0u8; 12];
        let mut i = 0;
        while v > 0 && i < tmp.len() {
            tmp[i] = b'0' + (v % 10) as u8;
            v /= 10;
            i += 1;
        }
        while i > 0 && n < out.len() {
            i -= 1;
            out[n] = tmp[i];
            n += 1;
        }
    }

    let rem = out.len().saturating_sub(n).min(suffix.len());
    out[n..n + rem].copy_from_slice(&suffix[..rem]);
    n += rem;
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

/// Builds a 16x16 tray icon directly from `MARIO_IDLE` without an external `.ico`.
fn create_mario_tray_icon() -> HICON {
    const SZ: i32 = 16;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = SZ;
    bmi.bmiHeader.biHeight = -SZ;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    unsafe {
        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let color_bm = CreateDIBSection(0, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
        let mask_bm = CreateBitmap(SZ, SZ, 1, 1, ptr::null());
        if color_bm == 0 || bits_ptr.is_null() || mask_bm == 0 {
            if color_bm != 0 {
                DeleteObject(color_bm);
            }
            if mask_bm != 0 {
                DeleteObject(mask_bm);
            }
            return 0;
        }

        let px = core::slice::from_raw_parts_mut(bits_ptr as *mut u32, (SZ * SZ) as usize);
        let colors = &COSTUMES[0].colors;
        for y in 0..16usize {
            for x in 0..16usize {
                let idx = sample_sprite(&MARIO_IDLE, x, y, false) as usize;
                px[y * 16 + x] = colors[idx];
            }
        }

        let mut ii = ICONINFO {
            fIcon: TRUE,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bm,
            hbmColor: color_bm,
        };
        let icon = CreateIconIndirect(&mut ii);
        DeleteObject(color_bm);
        DeleteObject(mask_bm);
        icon
    }
}

fn append_menu_str(menu: HMENU, flags: UINT, id: usize, label: &str) {
    let mut w = [0u16; 64];
    encode_utf16(label, &mut w);
    unsafe {
        AppendMenuW(menu, flags, id, w.as_ptr());
    }
}

fn show_context_menu(state: &mut AppState, screen_x: i32, screen_y: i32) {
    unsafe {
        let menu = CreatePopupMenu();
        let costume_menu = CreatePopupMenu();
        let size_menu = CreatePopupMenu();
        let behavior_menu = CreatePopupMenu();
        let lang_menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }

        let mut coin_buf = [0u8; 40];
        let coin_str = format_label_u32(
            b"Coins Collected: ",
            state.settings.coins(),
            b"",
            &mut coin_buf,
        );
        append_menu_str(menu, MF_STRING | MF_GRAYED, 0, coin_str);
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

        append_menu_str(menu, MF_STRING, CMD_SURPRISE, "Surprise Me! (Random)");
        append_menu_str(menu, MF_STRING, CMD_SPAWN_BLOCK, "Bonk ? Coin Block!");
        append_menu_str(menu, MF_STRING, CMD_STAR_POWER, "Star Power!");
        append_menu_str(
            menu,
            MF_STRING,
            CMD_PIPE_WARP,
            "Warp Pipe to Window / Taskbar!",
        );
        append_menu_str(menu, MF_STRING, CMD_DANCE, "Happy Dance!");
        if state.pet.perched_hwnd != 0 {
            append_menu_str(menu, MF_STRING, CMD_DROP_TASKBAR, "Drop to Taskbar");
        }
        append_menu_str(
            menu,
            MF_STRING,
            CMD_NAP_WAKE,
            if state.pet.action == pet::PetAction::Sleep {
                "Wake Up Mario"
            } else {
                "Take a Nap (Zzz)"
            },
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

        for (i, c) in COSTUMES.iter().enumerate() {
            let chk = if state.settings.costume() as usize == i {
                MF_CHECKED
            } else {
                0
            };
            append_menu_str(costume_menu, MF_STRING | chk, CMD_COSTUME_BASE + i, c.name);
        }
        append_menu_str(menu, MF_POPUP, costume_menu as usize, "Costume");

        for (i, label) in ["Small (2x)", "Medium (3x Default)", "Large (4x)"]
            .iter()
            .enumerate()
        {
            let chk = if state.settings.size_idx() as usize == i {
                MF_CHECKED
            } else {
                0
            };
            append_menu_str(size_menu, MF_STRING | chk, CMD_SIZE_BASE + i, label);
        }
        append_menu_str(menu, MF_POPUP, size_menu as usize, "Size");

        for (i, label) in ["Patrol Taskbar", "Stay & Chill", "Follow Cursor"]
            .iter()
            .enumerate()
        {
            let chk = if state.settings.behavior() as usize == i {
                MF_CHECKED
            } else {
                0
            };
            append_menu_str(behavior_menu, MF_STRING | chk, CMD_BEHAVIOR_BASE + i, label);
        }
        append_menu_str(menu, MF_POPUP, behavior_menu as usize, "Behavior");

        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        append_menu_str(
            menu,
            MF_STRING
                | if state.settings.comments_enabled() {
                    MF_CHECKED
                } else {
                    0
                },
            CMD_COMMENTS,
            "Show Comments",
        );
        for (i, label) in COMMENT_LANG_NAMES.iter().enumerate() {
            let chk = if state.settings.comment_lang() as usize == i {
                MF_CHECKED
            } else {
                0
            };
            append_menu_str(lang_menu, MF_STRING | chk, CMD_LANG_BASE + i, label);
        }
        append_menu_str(menu, MF_POPUP, lang_menu as usize, "Comment Language");
        append_menu_str(
            menu,
            MF_STRING
                | if state.settings.topmost() {
                    MF_CHECKED
                } else {
                    0
                },
            CMD_TOPMOST,
            "Always on Top",
        );
        append_menu_str(
            menu,
            MF_STRING | if state.visible { MF_CHECKED } else { 0 },
            CMD_SHOW_HIDE,
            "Show Mario",
        );
        append_menu_str(
            menu,
            MF_STRING
                | if is_autostart_enabled() {
                    MF_CHECKED
                } else {
                    0
                },
            CMD_AUTOSTART,
            "Launch at Windows Startup",
        );
        append_menu_str(menu, MF_STRING, CMD_RESET_COINS, "Reset Coin Counter");
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        append_menu_str(menu, MF_STRING, CMD_EXIT, "Exit");

        SetForegroundWindow(state.hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            screen_x,
            screen_y,
            0,
            state.hwnd,
            ptr::null(),
        ) as usize;
        DestroyMenu(menu);
        handle_command(state, cmd);
    }
}

fn handle_command(state: &mut AppState, cmd: usize) {
    let scale_f = state.geom.scale as f32;
    let gy = state.ground_y();
    match cmd {
        0 => {}
        CMD_SURPRISE => {
            state.pet.trigger_surprise(gy, scale_f);
            update_anim_timer(state);
            state.render();
        }
        CMD_SPAWN_BLOCK => {
            state.pet.trigger_block_kind(gy, scale_f, false);
            update_anim_timer(state);
            state.render();
        }
        CMD_STAR_POWER => {
            state.pet.trigger_star_power(gy, scale_f);
            update_anim_timer(state);
            state.render();
        }
        CMD_PIPE_WARP => {
            state.pet.trigger_pipe_warp(gy);
            update_anim_timer(state);
            state.render();
        }
        CMD_DANCE => {
            state.pet.trigger_dance(gy);
            update_anim_timer(state);
            state.render();
        }
        CMD_DROP_TASKBAR => {
            state.pet.trigger_fall(false);
            update_anim_timer(state);
            state.render();
        }
        CMD_NAP_WAKE => {
            if state.pet.action == pet::PetAction::Sleep {
                state.pet.wake_up(state.settings.behavior());
            } else {
                state.pet.force_nap(gy);
            }
            update_anim_timer(state);
            state.render();
        }
        CMD_COMMENTS => {
            let v = !state.settings.comments_enabled();
            state.settings.set_comments_enabled(v);
            save_settings(state.settings);
            state.pet.set_comments_enabled(v);
            if v {
                state.pet.say(CommentEvent::Startup, SpeechPriority::Interactive, 76);
            }
            update_anim_timer(state);
            state.render();
        }
        CMD_TOPMOST => {
            let v = !state.settings.topmost();
            state.settings.set_topmost(v);
            save_settings(state.settings);
            unsafe {
                let z = if v { HWND_TOPMOST } else { HWND_NOTOPMOST };
                SetWindowPos(
                    state.hwnd,
                    z,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                if state.bubble_hwnd != 0 {
                    SetWindowPos(
                        state.bubble_hwnd,
                        z,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
        CMD_SHOW_HIDE => {
            state.visible = !state.visible;
            unsafe {
                ShowWindow(state.hwnd, if state.visible { SW_SHOW } else { SW_HIDE });
            }
            state.render();
            update_anim_timer(state);
        }
        CMD_AUTOSTART => {
            let cur = is_autostart_enabled();
            set_autostart(!cur);
        }
        CMD_RESET_COINS => {
            // Re-pack settings with 0 coins while keeping preferences intact.
            let old = state.settings;
            let mut next = Settings::new();
            next.set_last_x(old.last_x() as i32);
            next.set_costume(old.costume());
            next.set_size_idx(old.size_idx());
            next.set_behavior(old.behavior());
            next.set_topmost(old.topmost());
            next.set_comments_enabled(old.comments_enabled());
            next.set_comment_lang(old.comment_lang());
            state.settings = next;
            save_settings(state.settings);
            manage_tray_icon(state.hwnd, state.tray_icon, NIM_MODIFY, 0);
            state
                .pet
                .say(CommentEvent::ResetCoins, SpeechPriority::Interactive, 76);
            update_anim_timer(state);
            state.render();
        }
        CMD_EXIT => {
            unsafe { DestroyWindow(state.hwnd) };
        }
        c if (CMD_COSTUME_BASE..CMD_COSTUME_BASE + COSTUMES.len()).contains(&c) => {
            let idx = (c - CMD_COSTUME_BASE) as u8;
            state.settings.set_costume(idx);
            save_settings(state.settings);
            state
                .pet
                .say(CommentEvent::CostumeChange(idx), SpeechPriority::Interactive, 76);
            update_anim_timer(state);
            state.render();
        }
        c if (CMD_SIZE_BASE..CMD_SIZE_BASE + 3).contains(&c) => {
            let idx = (c - CMD_SIZE_BASE) as u8;
            state.settings.set_size_idx(idx);
            save_settings(state.settings);
            state.geom = compute_geometry(state.settings.pixel_scale(), state.dpi);
            state.pet.y = state.ground_y() as f32;
            state
                .pet
                .say(CommentEvent::SizeChange(idx), SpeechPriority::Interactive, 72);
            update_anim_timer(state);
            state.render();
            trim_working_set();
        }
        c if (CMD_BEHAVIOR_BASE..CMD_BEHAVIOR_BASE + 3).contains(&c) => {
            let b = match c - CMD_BEHAVIOR_BASE {
                1 => Behavior::Chill,
                2 => Behavior::Follow,
                _ => Behavior::Patrol,
            };
            state.settings.set_behavior(b);
            save_settings(state.settings);
            state.pet.wake_up(b);
            update_anim_timer(state);
            state.render();
        }
        c if (CMD_LANG_BASE..CMD_LANG_BASE + COMMENT_LANG_NAMES.len()).contains(&c) => {
            let lang = match c - CMD_LANG_BASE {
                1 => CommentLang::English,
                _ => CommentLang::Hindi,
            };
            state.settings.set_comment_lang(lang);
            state.settings.set_comments_enabled(true);
            save_settings(state.settings);
            state.pet.set_comment_lang(lang);
            state.pet.set_comments_enabled(true);
            state.pet.say(CommentEvent::Startup, SpeechPriority::Interactive, 76);
            update_anim_timer(state);
            state.render();
        }
        _ => {}
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = unsafe { &*(lparam as *const CREATESTRUCTW) };
        let state_ptr = cs.lpCreateParams as *mut AppState;
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            (*state_ptr).hwnd = hwnd;
        }
        return 0;
    }

    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState };
    if state_ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let state = unsafe { &mut *state_ptr };

    match msg {
        WM_LBUTTONDOWN => {
            let mut pt = POINT::default();
            let mut rc = RECT::default();
            unsafe {
                GetCursorPos(&mut pt);
                GetWindowRect(hwnd, &mut rc);
                SetCapture(hwnd);
            }
            state.pet.dragging = true;
            state.moved_during_drag = false;
            state.drag_offset = POINT {
                x: pt.x - rc.left,
                y: pt.y - rc.top,
            };
            update_anim_timer(state);
            0
        }
        WM_MOUSEMOVE => {
            unsafe { SetCursor(LoadCursorW(0, IDC_HAND as *const u16)) };
            if state.pet.dragging {
                let mut pt = POINT::default();
                unsafe { GetCursorPos(&mut pt) };
                let nx = (pt.x - state.drag_offset.x) as f32;
                let ny = (pt.y - state.drag_offset.y) as f32;
                if (nx - state.pet.x).abs() > 3.0 || (ny - state.pet.y).abs() > 3.0 {
                    state.moved_during_drag = true;
                    state.pet.on_grab_moved();
                }
                state.pet.x = nx;
                state.pet.y = ny;
                state.render();
            }
            0
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            if state.pet.dragging {
                state.pet.release_grab();
                unsafe { ReleaseCapture() };
                let scale_f = state.geom.scale as f32;
                if !state.moved_during_drag {
                    let gy = state.ground_y();
                    state.pet.trigger_happy_hop(gy, scale_f);
                    state.settings.add_coin();
                    save_settings(state.settings);
                    manage_tray_icon(
                        state.hwnd,
                        state.tray_icon,
                        NIM_MODIFY,
                        state.settings.coins(),
                    );
                } else {
                    state.refresh_work_area();
                    state.pet.perched_hwnd = 0;
                    let feet_y = state.pet.y as i32 + state.geom.ground_offset_y;
                    let center_x = state.pet.x as i32 + state.geom.win_w / 2;
                    let min_top = state.min_perch_top();
                    if let Some(surf) = find_drop_surface(
                        state.hwnd,
                        &state.work,
                        center_x,
                        feet_y - 16 * state.geom.scale,
                        feet_y + 14 * state.geom.scale,
                        min_top,
                        state.geom.win_w,
                    ) {
                        let gy = surf.top - state.geom.ground_offset_y;
                        state.pet.x = state.pet.x.clamp(
                            surf.left as f32,
                            (surf.right - state.geom.win_w).max(surf.left) as f32,
                        );
                        state.pet.land_on(surf.hwnd, surf.left, surf.top, gy);
                    } else if feet_y >= state.work.bottom {
                        let gy = state.work.bottom - state.geom.ground_offset_y;
                        state.pet.land_on(0, state.work.left, state.work.bottom, gy);
                    } else {
                        state.pet.trigger_fall(false);
                    }
                    state.settings.set_last_x(state.pet.x as i32);
                    save_settings(state.settings);
                }
                update_anim_timer(state);
                state.render();
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            let gy = state.ground_y();
            let scale_f = state.geom.scale as f32;
            state.pet.trigger_block_event(gy, scale_f);
            update_anim_timer(state);
            state.render();
            0
        }
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            let mut pt = POINT::default();
            unsafe { GetCursorPos(&mut pt) };
            show_context_menu(state, pt.x, pt.y);
            0
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam & 0xFFFF) as u32;
            if new_dpi >= 72 {
                state.dpi = new_dpi;
                state.refresh_work_area();
                state.geom = compute_geometry(state.settings.pixel_scale(), new_dpi);
                state.pet.y = state.ground_y() as f32;
                state.render();
                trim_working_set();
            }
            0
        }
        WM_TIMER if wparam == TIMER_ANIM => {
            if !state.visible {
                return 0;
            }
            if state.pet.frame_counter % 40 == 0 {
                state.refresh_work_area();
            }
            let now_ms = unsafe { GetTickCount64() };
            if now_ms.saturating_sub(state.last_app_poll_ms) >= 350 {
                state.last_app_poll_ms = now_ms;
                if state.settings.comments_enabled()
                    && !state.pet.dragging
                    && state.pet.action != PetAction::Sleep
                {
                    let fg = unsafe { GetForegroundWindow() };
                    if let Some(kind) =
                        state
                            .app_monitor
                            .poll(now_ms, fg, state.hwnd, state.bubble_hwnd)
                    {
                        state.pet.say(
                            CommentEvent::AppOpened(kind),
                            SpeechPriority::Interactive,
                            88,
                        );
                    }
                }
            }

            let mut cur = POINT::default();
            unsafe { GetCursorPos(&mut cur) };
            let (min_x, max_x, gy) = state.sync_active_surface();
            let res = state.pet.step(
                min_x,
                max_x,
                gy,
                state.geom.ground_offset_y,
                cur.x,
                state.settings.behavior(),
                state.geom.scale as f32,
            );
            if let Some((prev_feet, next_feet)) = res.fall_sweep {
                let center_x = state.pet.x as i32 + state.geom.win_w / 2;
                let min_top = state.min_perch_top();
                if let Some(surf) = find_drop_surface(
                    state.hwnd,
                    &state.work,
                    center_x,
                    prev_feet as i32 - 8 * state.geom.scale,
                    next_feet as i32 + 4,
                    min_top,
                    state.geom.win_w,
                ) {
                    let new_gy = surf.top - state.geom.ground_offset_y;
                    state.pet.x = state.pet.x.clamp(
                        surf.left as f32,
                        (surf.right - state.geom.win_w).max(surf.left) as f32,
                    );
                    state.pet.land_on(surf.hwnd, surf.left, surf.top, new_gy);
                }
            }
            if res.pipe_warped {
                let mut warps = [surfaces::Surface::default(); 8];
                let min_top = state.min_perch_top();
                let count = collect_warp_surfaces(
                    state.hwnd,
                    &state.work,
                    state.geom.win_w,
                    min_top,
                    &mut warps,
                );
                let rng = state.pet.next_rand();
                let (target, spawn_x) = choose_warp_surface(
                    &warps[..count],
                    &state.work,
                    state.pet.perched_hwnd,
                    state.geom.win_w,
                    rng,
                );
                state.pet.perched_hwnd = target.hwnd;
                state.pet.surface_left = target.left;
                state.pet.surface_top = target.top;
                state.pet.x = spawn_x as f32;
                state.pet.y = (target.top - state.geom.ground_offset_y) as f32;
            }
            if res.coins > 0 {
                for _ in 0..res.coins {
                    state.settings.add_coin();
                }
                save_settings(state.settings);
                manage_tray_icon(
                    state.hwnd,
                    state.tray_icon,
                    NIM_MODIFY,
                    state.settings.coins(),
                );
            }
            state.render();
            update_anim_timer(state);
            0
        }
        WM_APP_TRAY => {
            let event = (lparam & 0xFFFF) as UINT;
            if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                let mut pt = POINT::default();
                unsafe { GetCursorPos(&mut pt) };
                show_context_menu(state, pt.x, pt.y);
            } else if event == NIN_SELECT || event == WM_LBUTTONDBLCLK || event == WM_LBUTTONDOWN {
                state.visible = !state.visible;
                unsafe {
                    ShowWindow(state.hwnd, if state.visible { SW_SHOW } else { SW_HIDE });
                }
                state.render();
                update_anim_timer(state);
            }
            0
        }
        WM_DESTROY => {
            state.settings.set_last_x(state.pet.x as i32);
            save_settings(state.settings);
            unsafe { KillTimer(hwnd, TIMER_ANIM) };
            if state.bubble_hwnd != 0 {
                unsafe { DestroyWindow(state.bubble_hwnd) };
                state.bubble_hwnd = 0;
            }
            manage_tray_icon(hwnd, 0, NIM_DELETE, 0);
            unsafe { PostQuitMessage(0) };
            0
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn main() {
    let mut mutex_w = [0u16; 48];
    encode_utf16("Local\\MarioPetWidget_SingleInstance", &mut mutex_w);
    let _mutex = unsafe { CreateMutexW(ptr::null(), TRUE, mutex_w.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }

    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let tray_icon = create_mario_tray_icon();
    let dpi = unsafe { GetDpiForSystem().max(96) };

    let mut cls_w = [0u16; 32];
    encode_utf16("MarioDesktopPetWindow", &mut cls_w);
    let wc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: CS_DBLCLKS,
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: tray_icon,
        hCursor: unsafe { LoadCursorW(0, IDC_ARROW as *const u16) },
        hbrBackground: 0,
        lpszMenuName: ptr::null(),
        lpszClassName: cls_w.as_ptr(),
        hIconSm: tray_icon,
    };
    unsafe { RegisterClassExW(&wc) };

    let mut bubble_cls_w = [0u16; 32];
    encode_utf16("MarioSpeechBubbleWindow", &mut bubble_cls_w);
    let bwc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: 0,
        lpfnWndProc: Some(DefWindowProcW),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: 0,
        hCursor: unsafe { LoadCursorW(0, IDC_ARROW as *const u16) },
        hbrBackground: 0,
        lpszMenuName: ptr::null(),
        lpszClassName: bubble_cls_w.as_ptr(),
        hIconSm: 0,
    };
    unsafe { RegisterClassExW(&bwc) };

    let mut state = Box::new(AppState::new(dpi, tray_icon));
    let mut title_w = [0u16; 32];
    encode_utf16("Mario Desktop Pet", &mut title_w);

    let ex_style = WS_EX_TOOLWINDOW
        | WS_EX_LAYERED
        | if state.settings.topmost() {
            WS_EX_TOPMOST
        } else {
            0
        };

    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            cls_w.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP,
            state.pet.x as i32,
            state.pet.y as i32,
            state.geom.win_w,
            state.geom.win_h,
            0,
            0,
            hinst,
            &mut *state as *mut AppState as *mut c_void,
        )
    };
    if hwnd == 0 {
        if tray_icon != 0 {
            unsafe { DestroyIcon(tray_icon) };
        }
        return;
    }

    let bubble_ex = WS_EX_TOOLWINDOW
        | WS_EX_LAYERED
        | WS_EX_TRANSPARENT
        | WS_EX_NOACTIVATE
        | if state.settings.topmost() {
            WS_EX_TOPMOST
        } else {
            0
        };
    let bubble_hwnd = unsafe {
        CreateWindowExW(
            bubble_ex,
            bubble_cls_w.as_ptr(),
            ptr::null(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            0,
            0,
            hinst,
            ptr::null_mut(),
        )
    };
    state.bubble_hwnd = bubble_hwnd;

    let win_dpi = unsafe { GetDpiForWindow(hwnd).max(96) };
    if win_dpi != state.dpi {
        state.dpi = win_dpi;
        state.geom = compute_geometry(state.settings.pixel_scale(), win_dpi);
        state.pet.y = state.ground_y() as f32;
    }

    manage_tray_icon(hwnd, tray_icon, NIM_ADD, state.settings.coins());
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        SetTimer(hwnd, TIMER_ANIM, state.cur_timer_ms, ptr::null());
    }
    state.render();
    trim_working_set();

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, 0, 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    if tray_icon != 0 {
        unsafe { DestroyIcon(tray_icon) };
    }
}
