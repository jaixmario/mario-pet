use crate::win32::*;
use core::ffi::c_void;
use core::ptr;
use std::path::{Path, PathBuf};

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "MarioPetWidget";
const UNINSTALL_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MarioPetWidget";
const SETTINGS_SUBKEY: &str = "Software\\MarioPetWidget";
const SETTINGS_VALUE: &str = "Config";
const CONFIG_MAGIC: u64 = 0x5A;
const LNK_NAME: &str = "Mario Desktop Pet.lnk";

#[cfg(has_embedded_payload)]
static EMBEDDED_WIDGET: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
#[cfg(not(has_embedded_payload))]
static EMBEDDED_WIDGET: &[u8] = &[];

const CLSID_SHELL_LINK: GUID = GUID {
    Data1: 0x0002_1401,
    Data2: 0x0000,
    Data3: 0x0000,
    Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
const IID_ISHELL_LINK_W: GUID = GUID {
    Data1: 0x0002_14F9,
    Data2: 0x0000,
    Data3: 0x0000,
    Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
const IID_IPERSIST_FILE: GUID = GUID {
    Data1: 0x0000_010B,
    Data2: 0x0000,
    Data3: 0x0000,
    Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

#[derive(Clone, Debug)]
pub struct InstallOptions {
    pub install_dir: PathBuf,
    pub startup: bool,
    pub start_menu: bool,
    pub desktop_shortcut: bool,
    pub launch_after: bool,
    pub comments_enabled: bool,
    pub comment_english: bool,
}

#[derive(Clone, Debug)]
pub struct UninstallOptions {
    pub remove_settings: bool,
}

pub fn get_env_path(var: &str) -> Option<PathBuf> {
    let mut name_w = [0u16; 64];
    encode_utf16(var, &mut name_w);
    let mut buf = [0u16; 512];
    let len = unsafe { GetEnvironmentVariableW(name_w.as_ptr(), buf.as_mut_ptr(), 512) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

pub fn default_install_dir() -> PathBuf {
    if let Some(local) = get_env_path("LOCALAPPDATA") {
        return local.join("MarioPet");
    }
    PathBuf::from("C:\\MarioPet")
}

pub fn installed_dir_from_registry() -> Option<PathBuf> {
    let mut sub_w = [0u16; 96];
    let mut val_w = [0u16; 32];
    encode_utf16(UNINSTALL_SUBKEY, &mut sub_w);
    encode_utf16("InstallLocation", &mut val_w);

    let mut hkey: HKEY = 0;
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut bytes: DWORD = (buf.len() * 2) as DWORD;
        let mut ty: DWORD = 0;
        let ok = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr() as *mut BYTE,
            &mut bytes,
        ) == 0;
        RegCloseKey(hkey);
        if ok && ty == REG_SZ && bytes >= 2 {
            let chars = (bytes as usize) / 2;
            let s = String::from_utf16_lossy(&buf[..chars]);
            let trimmed = s.trim_end_matches('\0').trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
    }
    None
}

pub fn self_exe_path() -> PathBuf {
    let mut buf = [0u16; 512];
    let len = unsafe { GetModuleFileNameW(0, buf.as_mut_ptr(), 512) } as usize;
    PathBuf::from(String::from_utf16_lossy(&buf[..len.min(512)]))
}

pub fn start_menu_shortcut_path() -> Option<PathBuf> {
    get_env_path("APPDATA").map(|p| {
        p.join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(LNK_NAME)
    })
}

pub fn desktop_shortcut_path() -> Option<PathBuf> {
    get_env_path("USERPROFILE").map(|p| p.join("Desktop").join(LNK_NAME))
}

fn to_wide_vec(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub fn stop_running_widget() {
    let cls_w = to_wide_vec("MarioDesktopPetWindow");
    let hwnd = unsafe { FindWindowW(cls_w.as_ptr(), ptr::null()) };
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
        for _ in 0..12 {
            unsafe { Sleep(50) };
            if unsafe { FindWindowW(cls_w.as_ptr(), ptr::null()) } == 0 {
                break;
            }
        }
    }

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap == 0 {
            return;
        }
        let mut pe = PROCESSENTRY32W {
            dwSize: core::mem::size_of::<PROCESSENTRY32W>() as DWORD,
            cntUsage: 0,
            th32ProcessID: 0,
            th32DefaultHeapID: 0,
            th32ModuleID: 0,
            cntThreads: 0,
            th32ParentProcessID: 0,
            pcPriClassBase: 0,
            dwFlags: 0,
            szExeFile: [0; 260],
        };
        if Process32FirstW(snap, &mut pe) != FALSE {
            loop {
                let nul = pe.szExeFile.iter().position(|&c| c == 0).unwrap_or(260);
                let name = String::from_utf16_lossy(&pe.szExeFile[..nul]);
                if name.eq_ignore_ascii_case("mario-widget.exe") {
                    let h = OpenProcess(
                        PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                        FALSE,
                        pe.th32ProcessID,
                    );
                    if h != 0 {
                        TerminateProcess(h, 0);
                        WaitForSingleObject(h, 2000);
                        CloseHandle(h);
                    }
                }
                if Process32NextW(snap, &mut pe) == FALSE {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
}

fn ensure_dir_all(dir: &Path) -> Result<(), String> {
    if dir.as_os_str().is_empty() || dir.exists() {
        return Ok(());
    }
    if let Some(parent) = dir.parent() {
        ensure_dir_all(parent)?;
    }
    let w = to_wide_vec(&dir.to_string_lossy());
    unsafe {
        if CreateDirectoryW(w.as_ptr(), ptr::null()) == FALSE
            && GetLastError() != ERROR_ALREADY_EXISTS
        {
            return Err(format!("Cannot create folder: {}", dir.display()));
        }
    }
    Ok(())
}

fn write_bytes_file(path: &Path, data: &[u8]) -> Result<(), String> {
    let w = to_wide_vec(&path.to_string_lossy());
    unsafe {
        let h = CreateFileW(
            w.as_ptr(),
            GENERIC_WRITE,
            0,
            ptr::null(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            0,
        );
        if h == INVALID_HANDLE_VALUE || h == 0 {
            return Err(format!("Cannot write file: {}", path.display()));
        }
        let mut written: DWORD = 0;
        let ok = WriteFile(
            h,
            data.as_ptr() as *const c_void,
            data.len() as DWORD,
            &mut written,
            ptr::null_mut(),
        ) != FALSE;
        CloseHandle(h);
        if !ok || written as usize != data.len() {
            return Err(format!("Incomplete write: {}", path.display()));
        }
    }
    Ok(())
}

fn reg_set_sz(hkey: HKEY, name: &str, val: &str) {
    let name_w = to_wide_vec(name);
    let val_w = to_wide_vec(val);
    let bytes = (val_w.len() * 2) as DWORD;
    unsafe {
        RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_SZ,
            val_w.as_ptr() as *const BYTE,
            bytes,
        );
    }
}

fn reg_set_dword(hkey: HKEY, name: &str, val: DWORD) {
    let name_w = to_wide_vec(name);
    unsafe {
        RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_DWORD,
            &val as *const DWORD as *const BYTE,
            4,
        );
    }
}

fn set_startup_entry(widget_exe: Option<&Path>) {
    let sub_w = to_wide_vec(RUN_SUBKEY);
    let val_w = to_wide_vec(RUN_VALUE);
    let mut hkey: HKEY = 0;
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        ) == 0
        {
            match widget_exe {
                Some(p) => {
                    let quoted = format!("\"{}\"", p.display());
                    reg_set_sz(hkey, RUN_VALUE, &quoted);
                }
                None => {
                    RegDeleteValueW(hkey, val_w.as_ptr());
                }
            }
            RegCloseKey(hkey);
        }
    }
}

fn register_uninstall_entry(
    install_dir: &Path,
    widget_exe: &Path,
    uninstall_exe: &Path,
    kb_size: u32,
) {
    let sub_w = to_wide_vec(UNINSTALL_SUBKEY);
    let mut hkey: HKEY = 0;
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        ) == 0
        {
            reg_set_sz(hkey, "DisplayName", "Mario Desktop Pet");
            reg_set_sz(hkey, "DisplayVersion", "0.1.0");
            reg_set_sz(hkey, "Publisher", "jaideep");
            reg_set_sz(hkey, "InstallLocation", &install_dir.to_string_lossy());
            reg_set_sz(hkey, "DisplayIcon", &format!("{},0", widget_exe.display()));
            reg_set_sz(
                hkey,
                "UninstallString",
                &format!("\"{}\" --uninstall", uninstall_exe.display()),
            );
            reg_set_sz(
                hkey,
                "QuietUninstallString",
                &format!("\"{}\" --uninstall --quiet", uninstall_exe.display()),
            );
            reg_set_dword(hkey, "EstimatedSize", kb_size.max(150));
            reg_set_dword(hkey, "NoModify", 1);
            reg_set_dword(hkey, "NoRepair", 1);
            RegCloseKey(hkey);
        }
    }
}

fn create_shortcut(lnk_path: &Path, target_exe: &Path, work_dir: &Path) -> bool {
    if let Some(parent) = lnk_path.parent() {
        if ensure_dir_all(parent).is_err() {
            return false;
        }
    }
    unsafe {
        let hr_init = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED);
        let mut psl: *mut c_void = ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_SHELL_LINK,
            ptr::null(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut psl,
        );
        if hr != 0 || psl.is_null() {
            if hr_init >= 0 {
                CoUninitialize();
            }
            return false;
        }

        let vtbl = *(psl as *const *const *const c_void);
        type FnQueryInterface =
            unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
        type FnRelease = unsafe extern "system" fn(*mut c_void) -> u32;
        type FnSetStr = unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT;
        type FnSetIcon = unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT;

        let qi: FnQueryInterface = core::mem::transmute(*vtbl.add(0));
        let release_sl: FnRelease = core::mem::transmute(*vtbl.add(2));
        let set_desc: FnSetStr = core::mem::transmute(*vtbl.add(7));
        let set_dir: FnSetStr = core::mem::transmute(*vtbl.add(9));
        let set_icon: FnSetIcon = core::mem::transmute(*vtbl.add(17));
        let set_path: FnSetStr = core::mem::transmute(*vtbl.add(20));

        let target_w = to_wide_vec(&target_exe.to_string_lossy());
        let dir_w = to_wide_vec(&work_dir.to_string_lossy());
        let desc_w = to_wide_vec("Pure-native Mario desktop companion");

        set_path(psl, target_w.as_ptr());
        set_dir(psl, dir_w.as_ptr());
        set_desc(psl, desc_w.as_ptr());
        set_icon(psl, target_w.as_ptr(), 0);

        let mut ppf: *mut c_void = ptr::null_mut();
        let mut saved = false;
        if qi(psl, &IID_IPERSIST_FILE, &mut ppf) == 0 && !ppf.is_null() {
            let pf_vtbl = *(ppf as *const *const *const c_void);
            type FnSave = unsafe extern "system" fn(*mut c_void, *const u16, BOOL) -> HRESULT;
            let release_pf: FnRelease = core::mem::transmute(*pf_vtbl.add(2));
            let save: FnSave = core::mem::transmute(*pf_vtbl.add(6));
            let lnk_w = to_wide_vec(&lnk_path.to_string_lossy());
            saved = save(ppf, lnk_w.as_ptr(), TRUE) == 0;
            release_pf(ppf);
        }
        release_sl(psl);
        if hr_init >= 0 {
            CoUninitialize();
        }
        saved
    }
}

pub fn launch_exe(exe_path: &Path) -> bool {
    let mut cmd_w = to_wide_vec(&format!("\"{}\"", exe_path.display()));
    let dir_w = exe_path.parent().map(|d| to_wide_vec(&d.to_string_lossy()));
    let si = STARTUPINFOW {
        cb: core::mem::size_of::<STARTUPINFOW>() as DWORD,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    unsafe {
        let ok = CreateProcessW(
            ptr::null(),
            cmd_w.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            FALSE,
            0,
            ptr::null(),
            dir_w.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
            &si,
            &mut pi,
        ) != FALSE;
        if ok {
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
        }
        ok
    }
}

pub fn run_install(opts: &InstallOptions) -> Result<(), String> {
    if opts.install_dir.as_os_str().is_empty() {
        return Err("Install folder cannot be empty.".into());
    }

    stop_running_widget();
    ensure_dir_all(&opts.install_dir)?;

    let dest_widget = opts.install_dir.join("mario-widget.exe");
    let dest_uninstall = opts.install_dir.join("uninstall.exe");
    let self_path = self_exe_path();

    let widget_kb: u32;
    if !EMBEDDED_WIDGET.is_empty() {
        write_bytes_file(&dest_widget, EMBEDDED_WIDGET)?;
        widget_kb = (EMBEDDED_WIDGET.len() / 1024) as u32;
    } else {
        let sibling = self_path
            .parent()
            .map(|p| p.join("mario-widget.exe"))
            .unwrap_or_else(|| PathBuf::from("mario-widget.exe"));
        if !sibling.exists() {
            return Err("mario-widget.exe payload was not found.".into());
        }
        let s_w = to_wide_vec(&sibling.to_string_lossy());
        let d_w = to_wide_vec(&dest_widget.to_string_lossy());
        unsafe {
            if CopyFileW(s_w.as_ptr(), d_w.as_ptr(), FALSE) == FALSE {
                return Err(format!("Failed copying {}", dest_widget.display()));
            }
        }
        widget_kb = (std::fs::metadata(&dest_widget)
            .map(|m| m.len())
            .unwrap_or(150_000)
            / 1024) as u32;
    }

    if !self_path
        .to_string_lossy()
        .eq_ignore_ascii_case(&dest_uninstall.to_string_lossy())
    {
        let s_w = to_wide_vec(&self_path.to_string_lossy());
        let d_w = to_wide_vec(&dest_uninstall.to_string_lossy());
        unsafe {
            CopyFileW(s_w.as_ptr(), d_w.as_ptr(), FALSE);
        }
    }

    set_startup_entry(if opts.startup {
        Some(&dest_widget)
    } else {
        None
    });
    register_uninstall_entry(
        &opts.install_dir,
        &dest_widget,
        &dest_uninstall,
        widget_kb + 150,
    );

    if opts.start_menu {
        if let Some(lnk) = start_menu_shortcut_path() {
            create_shortcut(&lnk, &dest_widget, &opts.install_dir);
        }
    }
    if opts.desktop_shortcut {
        if let Some(lnk) = desktop_shortcut_path() {
            create_shortcut(&lnk, &dest_widget, &opts.install_dir);
        }
    }

    save_comment_settings(opts.comments_enabled, opts.comment_english);

    if opts.launch_after {
        launch_exe(&dest_widget);
    }

    Ok(())
}

const DEFAULT_SETTINGS_BASE: u64 =
    ((i16::MIN as u16) as u64) | (1u64 << 19) | (1u64 << 23) | (CONFIG_MAGIC << 57);

pub const fn apply_comment_settings(
    existing: Option<u64>,
    comments_enabled: bool,
    comment_english: bool,
) -> u64 {
    let base = match existing {
        Some(raw) if ((raw >> 57) & 0x7F) == CONFIG_MAGIC => raw,
        _ => DEFAULT_SETTINGS_BASE,
    };
    let muted = (!comments_enabled) as u64;
    let lang = comment_english as u64;
    (base & !(1u64 << 24) & !(0x3u64 << 55)) | (muted << 24) | (lang << 55)
}

fn read_existing_config_qword() -> Option<u64> {
    let sub_w = to_wide_vec(SETTINGS_SUBKEY);
    let val_w = to_wide_vec(SETTINGS_VALUE);
    let mut hkey: HKEY = 0;
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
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
            Some(raw)
        } else {
            None
        }
    }
}

pub fn save_comment_settings(comments_enabled: bool, comment_english: bool) {
    let next = apply_comment_settings(read_existing_config_qword(), comments_enabled, comment_english);
    let sub_w = to_wide_vec(SETTINGS_SUBKEY);
    let val_w = to_wide_vec(SETTINGS_VALUE);
    let mut hkey: HKEY = 0;
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        ) == 0
        {
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_QWORD,
                &next as *const u64 as *const BYTE,
                8,
            );
            RegCloseKey(hkey);
        }
    }
}

pub fn run_uninstall(install_dir: &Path, opts: &UninstallOptions) -> Result<(), String> {
    stop_running_widget();
    set_startup_entry(None);

    let uninst_w = to_wide_vec(UNINSTALL_SUBKEY);
    unsafe {
        RegDeleteTreeW(HKEY_CURRENT_USER, uninst_w.as_ptr());
    }

    if opts.remove_settings {
        let cfg_w = to_wide_vec(SETTINGS_SUBKEY);
        unsafe {
            RegDeleteTreeW(HKEY_CURRENT_USER, cfg_w.as_ptr());
        }
    }

    if let Some(lnk) = start_menu_shortcut_path() {
        let w = to_wide_vec(&lnk.to_string_lossy());
        unsafe { DeleteFileW(w.as_ptr()) };
    }
    if let Some(lnk) = desktop_shortcut_path() {
        let w = to_wide_vec(&lnk.to_string_lossy());
        unsafe { DeleteFileW(w.as_ptr()) };
    }

    let widget_exe = install_dir.join("mario-widget.exe");
    let widget_w = to_wide_vec(&widget_exe.to_string_lossy());
    unsafe { DeleteFileW(widget_w.as_ptr()) };

    let uninstall_exe = install_dir.join("uninstall.exe");
    let self_path = self_exe_path();

    if self_path
        .to_string_lossy()
        .eq_ignore_ascii_case(&uninstall_exe.to_string_lossy())
    {
        // Schedule self-deletion and directory removal after this process exits.
        let cmd = format!(
            "cmd.exe /d /c \"ping -n 2 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"\"",
            uninstall_exe.display(),
            install_dir.display()
        );
        let mut cmd_w = to_wide_vec(&cmd);
        let si = STARTUPINFOW {
            cb: core::mem::size_of::<STARTUPINFOW>() as DWORD,
            dwFlags: STARTF_USESHOWWINDOW,
            wShowWindow: 0,
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        unsafe {
            if CreateProcessW(
                ptr::null(),
                cmd_w.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                FALSE,
                CREATE_NO_WINDOW,
                ptr::null(),
                ptr::null(),
                &si,
                &mut pi,
            ) != FALSE
            {
                CloseHandle(pi.hThread);
                CloseHandle(pi.hProcess);
            }
        }
    } else {
        let uninst_exe_w = to_wide_vec(&uninstall_exe.to_string_lossy());
        let dir_w = to_wide_vec(&install_dir.to_string_lossy());
        unsafe {
            DeleteFileW(uninst_exe_w.as_ptr());
            RemoveDirectoryW(dir_w.as_ptr());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dir_ends_with_mariopet() {
        let p = default_install_dir();
        assert_eq!(p.file_name().unwrap().to_string_lossy(), "MarioPet");
    }

    #[test]
    fn install_rejects_empty_path() {
        let opts = InstallOptions {
            install_dir: PathBuf::new(),
            startup: true,
            start_menu: false,
            desktop_shortcut: false,
            launch_after: false,
            comments_enabled: true,
            comment_english: false,
        };
        assert!(run_install(&opts).is_err());
    }

    #[test]
    fn comment_settings_preserve_existing_coins_and_prefs() {
        let fresh = apply_comment_settings(None, false, true);
        assert_eq!((fresh >> 57) & 0x7F, CONFIG_MAGIC);
        assert_eq!((fresh >> 24) & 1, 1); // muted
        assert_eq!((fresh >> 55) & 0x3, 1); // English

        // Simulate existing settings with 42 coins and costume=3
        let existing = DEFAULT_SETTINGS_BASE | (3u64 << 16) | (42u64 << 25);
        let updated = apply_comment_settings(Some(existing), true, true);
        assert_eq!((updated >> 16) & 0x7, 3);
        assert_eq!((updated >> 25) & 0x3FFF_FFFF, 42);
        assert_eq!((updated >> 24) & 1, 0); // enabled
        assert_eq!((updated >> 55) & 0x3, 1); // English
    }
}
