use crate::win32::*;
use core::ffi::c_void;

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Surface {
    pub hwnd: HWND,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Surface {
    pub const fn taskbar(work: &RECT) -> Self {
        Self {
            hwnd: 0,
            left: work.left,
            top: work.bottom,
            right: work.right,
            bottom: work.bottom + 48,
        }
    }

    pub const fn width(&self) -> i32 {
        self.right - self.left
    }

    pub const fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// Shared predicate ensuring Mario only perches on restored (non-maximized) windows
/// whose top edge leaves room above it for his sprite on screen.
pub const fn is_perch_candidate(
    is_zoomed: bool,
    surf: &Surface,
    min_top: i32,
    min_width: i32,
    work: &RECT,
) -> bool {
    if is_zoomed {
        return false;
    }
    let w = surf.width();
    let h = surf.height();
    let work_w = work.right - work.left;
    let work_h = work.bottom - work.top;
    let fills_work_area = w >= work_w - 8 && h >= work_h - 8;

    !fills_work_area
        && w >= min_width
        && h >= 40
        && surf.top >= min_top
        && surf.bottom <= work.bottom + 40
}

pub fn query_window_surface(hwnd: HWND) -> Option<Surface> {
    if hwnd == 0 {
        return None;
    }
    unsafe {
        if IsWindow(hwnd) == FALSE || IsWindowVisible(hwnd) == FALSE || IsIconic(hwnd) != FALSE {
            return None;
        }
        let mut cloaked: DWORD = 0;
        let hr_c = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut DWORD as *mut c_void,
            4,
        );
        if hr_c == 0 && cloaked != 0 {
            return None;
        }
        let mut rect = RECT::default();
        let hr_r = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rect as *mut RECT as *mut c_void,
            16,
        );
        if hr_r != 0 && GetWindowRect(hwnd, &mut rect) == FALSE {
            return None;
        }
        if rect.right <= rect.left || rect.bottom <= rect.top {
            return None;
        }
        Some(Surface {
            hwnd,
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        })
    }
}

pub fn validate_perched_surface(
    hwnd: HWND,
    work: &RECT,
    min_width: i32,
    min_top: i32,
    center_x: i32,
    self_hwnd: HWND,
) -> Option<Surface> {
    if unsafe { IsZoomed(hwnd) != FALSE } {
        return None;
    }
    let surf = query_window_surface(hwnd)?;
    if !is_perch_candidate(false, &surf, min_top, min_width, work) {
        return None;
    }
    let probe_x = center_x.clamp(surf.left + 4, surf.right - 4);
    if is_surface_occluded(hwnd, probe_x, surf.top + 4, self_hwnd) {
        return None;
    }
    Some(surf)
}

fn is_shell_background_window(hwnd: HWND) -> bool {
    let mut cls = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, cls.as_mut_ptr(), 32) } as usize;
    if len == 0 {
        return true;
    }
    let slice = &cls[..len];
    matches_wide(slice, "Progman")
        || matches_wide(slice, "WorkerW")
        || matches_wide(slice, "Shell_TrayWnd")
        || matches_wide(slice, "Shell_SecondaryTrayWnd")
}

fn matches_wide(wide: &[u16], ascii: &str) -> bool {
    if wide.len() != ascii.len() {
        return false;
    }
    wide.iter()
        .zip(ascii.as_bytes())
        .all(|(&w, &b)| w == b as u16)
}

fn point_covered(occluders: &[RECT], x: i32, y: i32) -> bool {
    occluders
        .iter()
        .any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}

struct EnumScan {
    self_hwnd: HWND,
    work: RECT,
    occluders: [RECT; 32],
    occ_len: usize,
    drop_mode: bool,
    probe_x: i32,
    y_min: i32,
    y_max: i32,
    min_top: i32,
    min_width: i32,
    best_drop: Option<Surface>,
    warps: [Surface; 8],
    warp_len: usize,
    check_hwnd: HWND,
    check_x: i32,
    check_y: i32,
    check_occluded: bool,
}

impl EnumScan {
    fn push_occluder(&mut self, surf: &Surface) {
        if self.occ_len < self.occluders.len() {
            self.occluders[self.occ_len] = RECT {
                left: surf.left,
                top: surf.top,
                right: surf.right,
                bottom: surf.bottom,
            };
            self.occ_len += 1;
        }
    }
}

unsafe extern "system" fn enum_scan_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let scan = unsafe { &mut *(lparam as *mut EnumScan) };
    if hwnd == scan.self_hwnd {
        return TRUE;
    }

    if scan.check_hwnd != 0 && hwnd == scan.check_hwnd {
        return FALSE;
    }

    let surf = match query_window_surface(hwnd) {
        Some(s) => s,
        None => return TRUE,
    };

    if is_shell_background_window(hwnd) {
        return TRUE;
    }

    let valid_title = unsafe { GetWindowTextLengthW(hwnd) > 0 };
    if scan.check_hwnd != 0 {
        if valid_title
            && scan.check_x >= surf.left
            && scan.check_x < surf.right
            && scan.check_y >= surf.top
            && scan.check_y < surf.bottom
        {
            scan.check_occluded = true;
            return FALSE;
        }
        return TRUE;
    }

    let is_zoomed = unsafe { IsZoomed(hwnd) != FALSE };
    if valid_title && is_perch_candidate(is_zoomed, &surf, scan.min_top, scan.min_width, &scan.work)
    {
        let probe_y = surf.top + 2;
        if scan.drop_mode {
            let pad = (scan.min_width / 4).max(6);
            let within_x = scan.probe_x >= surf.left + pad && scan.probe_x <= surf.right - pad;
            let within_y = surf.top >= scan.y_min && surf.top <= scan.y_max;
            let visible_edge =
                !point_covered(&scan.occluders[..scan.occ_len], scan.probe_x, probe_y);
            if within_x && within_y && visible_edge {
                let is_higher = match scan.best_drop {
                    Some(prev) => surf.top < prev.top,
                    None => true,
                };
                if is_higher {
                    scan.best_drop = Some(surf);
                }
            }
        } else if scan.warp_len < scan.warps.len() {
            let w = surf.width();
            let p1 = surf.left + w / 4;
            let p2 = surf.left + w / 2;
            let p3 = surf.left + (w * 3) / 4;
            let occ = &scan.occluders[..scan.occ_len];
            if !point_covered(occ, p1, probe_y)
                || !point_covered(occ, p2, probe_y)
                || !point_covered(occ, p3, probe_y)
            {
                scan.warps[scan.warp_len] = surf;
                scan.warp_len += 1;
            }
        }
    }

    // Track opaque windows (including maximized ones) as occluders so buried windows are skipped.
    if valid_title && surf.width() >= 120 && surf.height() >= 40 {
        scan.push_occluder(&surf);
    }

    TRUE
}

fn new_scan(self_hwnd: HWND, work: RECT, min_top: i32, min_width: i32) -> EnumScan {
    EnumScan {
        self_hwnd,
        work,
        occluders: [RECT::default(); 32],
        occ_len: 0,
        drop_mode: false,
        probe_x: 0,
        y_min: 0,
        y_max: 0,
        min_top,
        min_width,
        best_drop: None,
        warps: [Surface::default(); 8],
        warp_len: 0,
        check_hwnd: 0,
        check_x: 0,
        check_y: 0,
        check_occluded: false,
    }
}

/// Finds the highest visible non-maximized window top edge beneath `probe_x` in `[y_min, y_max]`.
pub fn find_drop_surface(
    self_hwnd: HWND,
    work: &RECT,
    probe_x: i32,
    y_min: i32,
    y_max: i32,
    min_top: i32,
    win_w: i32,
) -> Option<Surface> {
    let mut scan = new_scan(self_hwnd, *work, min_top, win_w);
    scan.drop_mode = true;
    scan.probe_x = probe_x;
    scan.y_min = y_min;
    scan.y_max = y_max;
    unsafe {
        EnumWindows(Some(enum_scan_proc), &mut scan as *mut EnumScan as LPARAM);
    }
    scan.best_drop
}

/// Collects up to 8 visible non-maximized window surfaces that Mario can warp onto via green pipe.
pub fn collect_warp_surfaces(
    self_hwnd: HWND,
    work: &RECT,
    win_w: i32,
    min_top: i32,
    out: &mut [Surface; 8],
) -> usize {
    let mut scan = new_scan(self_hwnd, *work, min_top, win_w + 12);
    unsafe {
        EnumWindows(Some(enum_scan_proc), &mut scan as *mut EnumScan as LPARAM);
    }
    *out = scan.warps;
    scan.warp_len
}

/// Returns true if another window above `target_hwnd` covers `(probe_x, probe_y)`.
pub fn is_surface_occluded(target_hwnd: HWND, probe_x: i32, probe_y: i32, self_hwnd: HWND) -> bool {
    let mut scan = new_scan(self_hwnd, RECT::default(), 0, 0);
    scan.check_hwnd = target_hwnd;
    scan.check_x = probe_x;
    scan.check_y = probe_y;
    unsafe {
        EnumWindows(Some(enum_scan_proc), &mut scan as *mut EnumScan as LPARAM);
    }
    scan.check_occluded
}

/// Chooses a warp target surface (preferring restored windows when on the taskbar, or rotating
/// across other windows and the taskbar) and a random horizontal spawn coordinate on it.
pub fn choose_warp_surface(
    warps: &[Surface],
    work: &RECT,
    cur_hwnd: HWND,
    win_w: i32,
    rng: u32,
) -> (Surface, i32) {
    let mut others = [Surface::default(); 8];
    let mut other_len = 0usize;
    for &s in warps {
        if s.hwnd != cur_hwnd && other_len < others.len() {
            others[other_len] = s;
            other_len += 1;
        }
    }

    let target = if cur_hwnd == 0 {
        if !warps.is_empty() {
            warps[(rng as usize) % warps.len()]
        } else {
            Surface::taskbar(work)
        }
    } else if other_len > 0 && ((rng >> 8) % 10) < 6 {
        others[(rng as usize) % other_len]
    } else {
        Surface::taskbar(work)
    };

    let span = (target.width() - win_w).max(1) as u32;
    let spawn_x = target.left + (((rng >> 4) % span) as i32);
    (target, spawn_x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perch_filter_rejects_maximized_and_fullscreen() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let normal = Surface {
            hwnd: 1,
            left: 200,
            top: 150,
            right: 1000,
            bottom: 700,
        };
        assert!(is_perch_candidate(false, &normal, 42, 78, &work));
        assert!(!is_perch_candidate(true, &normal, 42, 78, &work));

        let fullscreen = Surface {
            hwnd: 2,
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        assert!(!is_perch_candidate(false, &fullscreen, 42, 78, &work));

        let too_high = Surface {
            hwnd: 3,
            left: 100,
            top: 10,
            right: 800,
            bottom: 500,
        };
        assert!(!is_perch_candidate(false, &too_high, 42, 78, &work));
    }

    #[test]
    fn warp_selector_prefers_windows_from_taskbar() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let win = Surface {
            hwnd: 12345,
            left: 200,
            top: 150,
            right: 1000,
            bottom: 700,
        };
        let (chosen, x) = choose_warp_surface(&[win], &work, 0, 78, 42);
        assert_eq!(chosen.hwnd, 12345);
        assert!(x >= 200 && x <= 1000 - 78);
    }

    #[test]
    fn warp_selector_returns_taskbar_when_no_other_windows() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let win = Surface {
            hwnd: 12345,
            left: 200,
            top: 150,
            right: 1000,
            bottom: 700,
        };
        let (chosen, _) = choose_warp_surface(&[win], &work, 12345, 78, 42);
        assert_eq!(chosen.hwnd, 0);
        assert_eq!(chosen.top, 1032);
    }
}
