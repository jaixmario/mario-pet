#![cfg_attr(not(test), windows_subsystem = "windows")]

mod ops;
mod win32;

use core::ffi::c_void;
use core::ptr;
use ops::{
    InstallOptions, UninstallOptions, default_install_dir, installed_dir_from_registry,
    run_install, run_uninstall, self_exe_path,
};
use std::path::PathBuf;
use win32::*;

const ID_OK: usize = 1;
const ID_CANCEL: usize = 2;
const ID_PATH_EDIT: usize = 101;
const ID_BROWSE: usize = 102;
const ID_CHK_STARTUP: usize = 103;
const ID_CHK_STARTMENU: usize = 104;
const ID_CHK_DESKTOP: usize = 105;
const ID_CHK_LAUNCH: usize = 106;
const ID_CHK_REMOVE_CFG: usize = 107;
const ID_CHK_COMMENTS: usize = 108;
const ID_RAD_HINDI: usize = 109;
const ID_RAD_ENGLISH: usize = 110;

struct SetupUiState {
    is_uninstall: bool,
    install_dir: PathBuf,
    hwnd_edit: HWND,
    hwnd_startup: HWND,
    hwnd_startmenu: HWND,
    hwnd_desktop: HWND,
    hwnd_launch: HWND,
    hwnd_comments: HWND,
    hwnd_rad_hindi: HWND,
    hwnd_rad_english: HWND,
    hwnd_remove_cfg: HWND,
}

fn create_mini_mario_icon() -> HICON {
    // 16x16 minimal Mario cap icon for the installer window titlebar.
    const SZ: i32 = 16;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = SZ;
    bmi.bmiHeader.biHeight = -SZ;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    const ROWS: [&str; 16] = [
        "....RRRRRR......",
        "...RRRRWWRR.....",
        "..RRRRRRRRRRR...",
        "..DDDSSSSS......",
        ".DSDSSSSSDSS....",
        ".DSDDSSSSSDSSS..",
        ".DDSSSSSDDDD....",
        "...SSSSSSSS.....",
        "..RRRBRRR.......",
        ".RRRRBRRBRRR....",
        "WRRBBBBBBBRRW...",
        "WW.BBGBBGBB.WW..",
        "...BBBBBBBB.....",
        "...BBB..BBB.....",
        "..DDD....DDD....",
        ".DDDD....DDDD...",
    ];

    unsafe {
        let mut bits: *mut c_void = ptr::null_mut();
        let color_bm = CreateDIBSection(0, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        let mask_bm = CreateBitmap(SZ, SZ, 1, 1, ptr::null());
        if color_bm == 0 || bits.is_null() || mask_bm == 0 {
            if color_bm != 0 {
                DeleteObject(color_bm);
            }
            if mask_bm != 0 {
                DeleteObject(mask_bm);
            }
            return 0;
        }
        let px = core::slice::from_raw_parts_mut(bits as *mut u32, 256);
        for (y, row) in ROWS.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                px[y * 16 + x] = match ch {
                    b'R' => 0xFFE5_2521,
                    b'S' => 0xFFFBD09C,
                    b'B' => 0xFF25_63EB,
                    b'D' => 0xFF1E_161A,
                    b'G' => 0xFFFA_CC15,
                    b'W' => 0xFFF8_FAFC,
                    _ => 0,
                };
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

fn read_edit_text(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), 512) } as usize;
    String::from_utf16_lossy(&buf[..len.min(512)])
        .trim()
        .to_string()
}

fn is_checked(hwnd: HWND) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) as usize == BST_CHECKED }
}

fn browse_folder(owner: HWND, current: &str) -> Option<String> {
    let mut title_w = [0u16; 64];
    encode_utf16("Choose install folder for Mario Desktop Pet:", &mut title_w);
    let mut disp = [0u16; 512];
    let mut bi = BROWSEINFOW {
        hwndOwner: owner,
        pidlRoot: ptr::null(),
        pszDisplayName: disp.as_mut_ptr(),
        lpszTitle: title_w.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        lpfn: ptr::null(),
        lParam: 0,
        iImage: 0,
    };
    let _ = current;
    unsafe {
        let pidl = SHBrowseForFolderW(&mut bi);
        if pidl.is_null() {
            return None;
        }
        let mut path_w = [0u16; 512];
        let ok = SHGetPathFromIDListW(pidl, path_w.as_mut_ptr()) != FALSE;
        CoTaskMemFree(pidl);
        if !ok {
            return None;
        }
        let nul = path_w.iter().position(|&c| c == 0).unwrap_or(512);
        let mut chosen = PathBuf::from(String::from_utf16_lossy(&path_w[..nul]));
        if chosen.file_name().map_or(true, |n| {
            !n.to_string_lossy().eq_ignore_ascii_case("MarioPet")
        }) {
            chosen = chosen.join("MarioPet");
        }
        Some(chosen.to_string_lossy().into_owned())
    }
}

fn show_msg(owner: HWND, title: &str, body: &str, flags: UINT) {
    let mut t_w = [0u16; 64];
    let mut b_w = [0u16; 256];
    encode_utf16(title, &mut t_w);
    encode_utf16(body, &mut b_w);
    unsafe {
        MessageBoxW(owner, b_w.as_ptr(), t_w.as_ptr(), MB_OK | flags);
    }
}

unsafe extern "system" fn setup_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = unsafe { &*(lparam as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize) };
        return 0;
    }

    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SetupUiState };
    if state_ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let state = unsafe { &mut *state_ptr };

    match msg {
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            match id {
                ID_BROWSE => {
                    let cur = read_edit_text(state.hwnd_edit);
                    if let Some(new_dir) = browse_folder(hwnd, &cur) {
                        let mut w = [0u16; 512];
                        encode_utf16(&new_dir, &mut w);
                        unsafe { SetWindowTextW(state.hwnd_edit, w.as_ptr()) };
                    }
                }
                ID_CHK_COMMENTS => {
                    let en = if is_checked(state.hwnd_comments) {
                        TRUE
                    } else {
                        FALSE
                    };
                    unsafe {
                        EnableWindow(state.hwnd_rad_hindi, en);
                        EnableWindow(state.hwnd_rad_english, en);
                    }
                }
                ID_OK => {
                    if state.is_uninstall {
                        let opts = UninstallOptions {
                            remove_settings: is_checked(state.hwnd_remove_cfg),
                        };
                        match run_uninstall(&state.install_dir, &opts) {
                            Ok(()) => {
                                show_msg(
                                    hwnd,
                                    "Mario Desktop Pet",
                                    "Mario Desktop Pet was uninstalled cleanly.",
                                    MB_ICONINFORMATION,
                                );
                                unsafe { DestroyWindow(hwnd) };
                            }
                            Err(e) => show_msg(hwnd, "Uninstall Error", &e, MB_ICONERROR),
                        }
                    } else {
                        let dir_str = read_edit_text(state.hwnd_edit);
                        let opts = InstallOptions {
                            install_dir: PathBuf::from(dir_str),
                            startup: is_checked(state.hwnd_startup),
                            start_menu: is_checked(state.hwnd_startmenu),
                            desktop_shortcut: is_checked(state.hwnd_desktop),
                            launch_after: is_checked(state.hwnd_launch),
                            comments_enabled: is_checked(state.hwnd_comments),
                            comment_english: is_checked(state.hwnd_rad_english),
                        };
                        let launched = opts.launch_after;
                        match run_install(&opts) {
                            Ok(()) => {
                                if !launched {
                                    show_msg(
                                        hwnd,
                                        "Mario Desktop Pet",
                                        "Installation complete!",
                                        MB_ICONINFORMATION,
                                    );
                                }
                                unsafe { DestroyWindow(hwnd) };
                            }
                            Err(e) => show_msg(hwnd, "Install Error", &e, MB_ICONERROR),
                        }
                    }
                }
                ID_CANCEL => {
                    unsafe { DestroyWindow(hwnd) };
                }
                _ => {}
            }
            0
        }
        WM_SETFOCUS => {
            if !state.is_uninstall && state.hwnd_edit != 0 {
                unsafe { SetFocus(state.hwnd_edit) };
            }
            0
        }
        WM_CLOSE => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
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

fn make_ctrl(
    cls: &str,
    text: &str,
    style: DWORD,
    ex_style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: usize,
    hinst: HINSTANCE,
    font: HFONT,
) -> HWND {
    let mut cls_w = [0u16; 32];
    let mut txt_w = [0u16; 512];
    encode_utf16(cls, &mut cls_w);
    encode_utf16(text, &mut txt_w);
    unsafe {
        let ctrl = CreateWindowExW(
            ex_style,
            cls_w.as_ptr(),
            txt_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            x,
            y,
            w,
            h,
            parent,
            id as HMENU,
            hinst,
            ptr::null_mut(),
        );
        if ctrl != 0 && font != 0 {
            SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
        }
        ctrl
    }
}

fn handle_cli() -> Option<(bool, bool, InstallOptions, UninstallOptions)> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let exe_name = self_exe_path()
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let mut is_uninstall = exe_name.contains("uninstall");
    let mut quiet = false;
    let mut install_dir = if is_uninstall {
        installed_dir_from_registry()
            .or_else(|| self_exe_path().parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(default_install_dir)
    } else {
        installed_dir_from_registry().unwrap_or_else(default_install_dir)
    };
    let mut startup = true;
    let mut start_menu = true;
    let mut desktop_shortcut = false;
    let mut launch_after = true;
    let mut comments_enabled = true;
    let mut comment_english = false;
    let mut remove_settings = true;
    let mut explicit_install = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--uninstall" => is_uninstall = true,
            "--install" => explicit_install = true,
            "--quiet" => quiet = true,
            "--no-startup" => startup = false,
            "--desktop-shortcut" => desktop_shortcut = true,
            "--no-start-menu" => start_menu = false,
            "--no-launch" => launch_after = false,
            "--no-comments" => comments_enabled = false,
            "--comments" => comments_enabled = true,
            "--lang" if i + 1 < args.len() => {
                i += 1;
                let v = args[i].to_ascii_lowercase();
                comment_english = v == "en" || v == "english";
            }
            "--keep-settings" => remove_settings = false,
            "--dir" if i + 1 < args.len() => {
                i += 1;
                install_dir = PathBuf::from(&args[i]);
            }
            _ => {}
        }
        i += 1;
    }

    if quiet && (is_uninstall || explicit_install) {
        return Some((
            true,
            is_uninstall,
            InstallOptions {
                install_dir,
                startup,
                start_menu,
                desktop_shortcut,
                launch_after,
                comments_enabled,
                comment_english,
            },
            UninstallOptions { remove_settings },
        ));
    }

    Some((
        false,
        is_uninstall,
        InstallOptions {
            install_dir,
            startup,
            start_menu,
            desktop_shortcut,
            launch_after,
            comments_enabled,
            comment_english,
        },
        UninstallOptions { remove_settings },
    ))
}

fn main() {
    let Some((quiet, is_uninstall, inst_opts, uninst_opts)) = handle_cli() else {
        return;
    };

    if quiet {
        let ok = if is_uninstall {
            run_uninstall(&inst_opts.install_dir, &uninst_opts).is_ok()
        } else {
            run_install(&inst_opts).is_ok()
        };
        std::process::exit(if ok { 0 } else { 1 });
    }

    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let icon = create_mini_mario_icon();
    let mut cls_w = [0u16; 32];
    encode_utf16("MarioPetSetupDialog", &mut cls_w);

    let wc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: 0,
        lpfnWndProc: Some(setup_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: icon,
        hCursor: unsafe { LoadCursorW(0, IDC_ARROW as *const u16) },
        hbrBackground: 16, // COLOR_BTNFACE + 1
        lpszMenuName: ptr::null(),
        lpszClassName: cls_w.as_ptr(),
        hIconSm: icon,
    };
    unsafe { RegisterClassExW(&wc) };

    let dpi = unsafe { GetDpiForSystem().max(96) };
    let s = |v: i32| ((v * dpi as i32) + 48) / 96;

    let mut work = RECT::default();
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0) };
    let win_w = s(456);
    let win_h = if is_uninstall { s(200) } else { s(362) };
    let win_x = work.left + (work.right - work.left - win_w) / 2;
    let win_y = work.top + (work.bottom - work.top - win_h) / 2;

    let mut state = Box::new(SetupUiState {
        is_uninstall,
        install_dir: inst_opts.install_dir.clone(),
        hwnd_edit: 0,
        hwnd_startup: 0,
        hwnd_startmenu: 0,
        hwnd_desktop: 0,
        hwnd_launch: 0,
        hwnd_comments: 0,
        hwnd_rad_hindi: 0,
        hwnd_rad_english: 0,
        hwnd_remove_cfg: 0,
    });

    let title = if is_uninstall {
        "Uninstall Mario Desktop Pet"
    } else {
        "Mario Desktop Pet Setup"
    };
    let mut title_w = [0u16; 64];
    encode_utf16(title, &mut title_w);

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            cls_w.as_ptr(),
            title_w.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
            win_x,
            win_y,
            win_w,
            win_h,
            0,
            0,
            hinst,
            &mut *state as *mut SetupUiState as *mut c_void,
        )
    };
    if hwnd == 0 {
        if icon != 0 {
            unsafe { DestroyIcon(icon) };
        }
        return;
    }

    let real_dpi = unsafe { GetDpiForWindow(hwnd).max(96) };
    let sd = |v: i32| ((v * real_dpi as i32) + 48) / 96;
    let mut font_w = [0u16; 16];
    encode_utf16("Segoe UI", &mut font_w);
    let font_title = unsafe {
        CreateFontW(
            -sd(16),
            0,
            0,
            0,
            FW_SEMIBOLD,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH | FF_DONTCARE,
            font_w.as_ptr(),
        )
    };
    let font_body = unsafe {
        CreateFontW(
            -sd(13),
            0,
            0,
            0,
            FW_NORMAL,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH | FF_DONTCARE,
            font_w.as_ptr(),
        )
    };

    if is_uninstall {
        make_ctrl(
            "STATIC",
            "Uninstall Mario Desktop Pet?",
            0,
            0,
            sd(18),
            sd(16),
            sd(400),
            sd(24),
            hwnd,
            0,
            hinst,
            font_title,
        );
        let msg_txt = format!("Remove files from: {}", inst_opts.install_dir.display());
        make_ctrl(
            "STATIC",
            &msg_txt,
            0,
            0,
            sd(18),
            sd(44),
            sd(410),
            sd(20),
            hwnd,
            0,
            hinst,
            font_body,
        );
        state.hwnd_remove_cfg = make_ctrl(
            "BUTTON",
            "Also remove saved coin counter and preferences",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            0,
            sd(18),
            sd(76),
            sd(360),
            sd(22),
            hwnd,
            ID_CHK_REMOVE_CFG,
            hinst,
            font_body,
        );
        unsafe { SendMessageW(state.hwnd_remove_cfg, BM_SETCHECK, BST_CHECKED, 0) };

        make_ctrl(
            "BUTTON",
            "Uninstall",
            BS_DEFPUSHBUTTON | WS_TABSTOP,
            0,
            sd(250),
            sd(116),
            sd(88),
            sd(28),
            hwnd,
            ID_OK,
            hinst,
            font_body,
        );
        make_ctrl(
            "BUTTON",
            "Cancel",
            WS_TABSTOP,
            0,
            sd(346),
            sd(116),
            sd(88),
            sd(28),
            hwnd,
            ID_CANCEL,
            hinst,
            font_body,
        );
    } else {
        make_ctrl(
            "STATIC",
            "Install Mario Desktop Pet",
            0,
            0,
            sd(18),
            sd(14),
            sd(380),
            sd(24),
            hwnd,
            0,
            hinst,
            font_title,
        );
        make_ctrl(
            "STATIC",
            "Choose install location (~150 KB, <1 MB RAM):",
            0,
            0,
            sd(18),
            sd(40),
            sd(410),
            sd(20),
            hwnd,
            0,
            hinst,
            font_body,
        );

        let dir_txt = inst_opts.install_dir.to_string_lossy();
        state.hwnd_edit = make_ctrl(
            "EDIT",
            &dir_txt,
            ES_AUTOHSCROLL | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            sd(18),
            sd(66),
            sd(326),
            sd(26),
            hwnd,
            ID_PATH_EDIT,
            hinst,
            font_body,
        );
        make_ctrl(
            "BUTTON",
            "Browse...",
            WS_TABSTOP,
            0,
            sd(352),
            sd(65),
            sd(82),
            sd(28),
            hwnd,
            ID_BROWSE,
            hinst,
            font_body,
        );

        state.hwnd_startup = make_ctrl(
            "BUTTON",
            "Launch automatically at Windows startup",
            BS_AUTOCHECKBOX | WS_TABSTOP | WS_GROUP,
            0,
            sd(18),
            sd(108),
            sd(340),
            sd(22),
            hwnd,
            ID_CHK_STARTUP,
            hinst,
            font_body,
        );
        state.hwnd_startmenu = make_ctrl(
            "BUTTON",
            "Create Start Menu shortcut",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            0,
            sd(18),
            sd(134),
            sd(340),
            sd(22),
            hwnd,
            ID_CHK_STARTMENU,
            hinst,
            font_body,
        );
        state.hwnd_desktop = make_ctrl(
            "BUTTON",
            "Create Desktop shortcut",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            0,
            sd(18),
            sd(160),
            sd(340),
            sd(22),
            hwnd,
            ID_CHK_DESKTOP,
            hinst,
            font_body,
        );
        state.hwnd_launch = make_ctrl(
            "BUTTON",
            "Launch Mario after installation",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            0,
            sd(18),
            sd(186),
            sd(340),
            sd(22),
            hwnd,
            ID_CHK_LAUNCH,
            hinst,
            font_body,
        );
        state.hwnd_comments = make_ctrl(
            "BUTTON",
            "Show funny speech comments",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            0,
            sd(18),
            sd(214),
            sd(340),
            sd(22),
            hwnd,
            ID_CHK_COMMENTS,
            hinst,
            font_body,
        );
        make_ctrl(
            "STATIC",
            "Comment language:",
            0,
            0,
            sd(36),
            sd(244),
            sd(122),
            sd(20),
            hwnd,
            0,
            hinst,
            font_body,
        );
        state.hwnd_rad_hindi = make_ctrl(
            "BUTTON",
            "Hindi (Default)",
            BS_AUTORADIOBUTTON | WS_TABSTOP | WS_GROUP,
            0,
            sd(162),
            sd(242),
            sd(132),
            sd(22),
            hwnd,
            ID_RAD_HINDI,
            hinst,
            font_body,
        );
        state.hwnd_rad_english = make_ctrl(
            "BUTTON",
            "English",
            BS_AUTORADIOBUTTON | WS_TABSTOP,
            0,
            sd(302),
            sd(242),
            sd(100),
            sd(22),
            hwnd,
            ID_RAD_ENGLISH,
            hinst,
            font_body,
        );

        unsafe {
            SendMessageW(state.hwnd_startup, BM_SETCHECK, BST_CHECKED, 0);
            SendMessageW(state.hwnd_startmenu, BM_SETCHECK, BST_CHECKED, 0);
            SendMessageW(state.hwnd_desktop, BM_SETCHECK, BST_UNCHECKED, 0);
            SendMessageW(state.hwnd_launch, BM_SETCHECK, BST_CHECKED, 0);
            SendMessageW(
                state.hwnd_comments,
                BM_SETCHECK,
                if inst_opts.comments_enabled {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                state.hwnd_rad_hindi,
                BM_SETCHECK,
                if inst_opts.comment_english {
                    BST_UNCHECKED
                } else {
                    BST_CHECKED
                },
                0,
            );
            SendMessageW(
                state.hwnd_rad_english,
                BM_SETCHECK,
                if inst_opts.comment_english {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            let en = if inst_opts.comments_enabled {
                TRUE
            } else {
                FALSE
            };
            EnableWindow(state.hwnd_rad_hindi, en);
            EnableWindow(state.hwnd_rad_english, en);
        }

        make_ctrl(
            "BUTTON",
            "Install",
            BS_DEFPUSHBUTTON | WS_TABSTOP | WS_GROUP,
            0,
            sd(250),
            sd(282),
            sd(88),
            sd(28),
            hwnd,
            ID_OK,
            hinst,
            font_body,
        );
        make_ctrl(
            "BUTTON",
            "Cancel",
            WS_TABSTOP,
            0,
            sd(346),
            sd(282),
            sd(88),
            sd(28),
            hwnd,
            ID_CANCEL,
            hinst,
            font_body,
        );
    }

    unsafe { SetForegroundWindow(hwnd) };

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, 0, 0, 0) } > 0 {
        if unsafe { IsDialogMessageW(hwnd, &msg) } == FALSE {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    unsafe {
        if font_title != 0 {
            DeleteObject(font_title);
        }
        if font_body != 0 {
            DeleteObject(font_body);
        }
        if icon != 0 {
            DestroyIcon(icon);
        }
    }
}
