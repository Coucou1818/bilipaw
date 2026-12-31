//! Native Windows desktop integration layer for PiliNara-GPUI:
//! - Follow Windows light/dark theme (`AppsUseLightTheme` registry key)
//! - System Tray (`Shell_NotifyIconW`) with context menu and restore/hide
//! - WinRT `SystemMediaTransportControls` (SMTC) hardware media keys & OS overlay
//! - Always-on-top Mini-Player / PiP (`SetWindowPos` `HWND_TOPMOST`)
//! - Borderless Aero Snap (`SetWindowSubclass`: `WM_NCHITTEST` + `WM_GETMINMAXINFO`)
//! - WinRT `Windows.Media.Ocr` pause-frame OCR (BGRA buffer -> recognized text)
//! - Child `HWND` surface host for optional zero-copy `libmpv` `vo=gpu` + `d3d11` + Anime4K

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;
use std::thread;

use parking_lot::Mutex;
use windows::core::{w, HSTRING};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
    SystemMediaTransportControlsButton,
};
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, RedrawWindow, HBRUSH, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, RDW_INVALIDATE,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::System::WinRT::{
    ISystemMediaTransportControlsInterop, RoInitialize, RO_INIT_MULTITHREADED,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::Shell::{
    DefSubclassProc, SetWindowSubclass, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP,
    NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowPlacement, GetWindowRect, IsZoomed, LoadIconW, LookupIconIdFromDirectoryEx,
    PostMessageW, RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowPlacement,
    SetWindowPos, ShowWindow, TrackPopupMenu, TranslateMessage, CS_DBLCLKS, HICON, HTBOTTOM,
    HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
    HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IDI_APPLICATION, LR_DEFAULTCOLOR,
    MF_SEPARATOR, MF_STRING, MINMAXINFO, MSG, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WINDOWPLACEMENT, WM_APP, WM_COMMAND,
    WM_GETMINMAXINFO, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCHITTEST, WM_QUIT, WM_RBUTTONUP, WM_SETICON, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

const APP_ICO_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bilipaw.ico"));

const WM_TRAY_ICON: u32 = WM_APP + 0x41;
const CMD_TRAY_SHOW: usize = 1001;
const CMD_TRAY_PLAY_PAUSE: usize = 1002;
const CMD_TRAY_NEXT: usize = 1003;
const CMD_TRAY_PREV: usize = 1004;
const CMD_TRAY_LISTEN: usize = 1005;
const CMD_TRAY_QUIT: usize = 1006;

const AERO_SUBCLASS_ID: usize = 0x5049_4C49;

/// Commands delivered from the Windows tray menu, SMTC keys, or GPU child video HWND into `PiliApp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeCommand {
    ShowWindow,
    TogglePlayPause,
    Play,
    Pause,
    Next,
    Prev,
    OpenListenMode,
    QuitApp,
    StageSingleClick,
    StageDoubleClick,
    StageMouseMove,
    StageWheelDelta(i16),
}

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static CHILD_VIDEO_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static SUBCLASS_INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAY_STARTED: AtomicBool = AtomicBool::new(false);
static TIMER_PERIOD_SET: AtomicBool = AtomicBool::new(false);
static FULLSCREEN_HINT: AtomicBool = AtomicBool::new(false);

pub fn set_fullscreen_hint(enabled: bool) {
    FULLSCREEN_HINT.store(enabled, Ordering::Release);
}
static SAVED_PLACEMENT: Mutex<Option<(RECT, bool)>> = Mutex::new(None);
static LAST_CHILD_BOUNDS: Mutex<(bool, i32, i32, i32, i32)> = Mutex::new((false, 0, 0, 0, 0));
static LAST_CHILD_CURSOR: Mutex<Option<(i32, i32)>> = Mutex::new(None);
static CMD_QUEUE: OnceLock<Mutex<VecDeque<NativeCommand>>> = OnceLock::new();
static SMTC_STATE: OnceLock<Mutex<Option<SmtcHandle>>> = OnceLock::new();
static SMTC_LAST: Mutex<(String, String, bool, bool)> = Mutex::new((String::new(), String::new(), false, false));

/// Requests 1ms Windows multimedia timer resolution so 120Hz/240Hz VSync & sleeps never stall at 15.6ms (50Hz).
pub fn enable_high_res_timer() {
    if !TIMER_PERIOD_SET.swap(true, Ordering::AcqRel) {
        unsafe {
            let _ = timeBeginPeriod(1);
        }
    }
}

pub fn disable_high_res_timer() {
    if TIMER_PERIOD_SET.swap(false, Ordering::AcqRel) {
        unsafe {
            let _ = timeEndPeriod(1);
        }
    }
}

/// Loads a crisp HiDPI `HICON` directly from embedded multi-resolution `bilipaw.ico` bytes.
fn load_embedded_hicon(width: i32, height: i32) -> Option<HICON> {
    if APP_ICO_BYTES.len() < 22 {
        return None;
    }
    let count = u16::from_le_bytes([APP_ICO_BYTES[4], APP_ICO_BYTES[5]]) as usize;
    if count == 0 || APP_ICO_BYTES.len() < 6 + count * 16 {
        return None;
    }
    // Build GRPICONDIR in memory (14-byte entries referencing 1-based IDs) to use LookupIconIdFromDirectoryEx,
    // or directly select the closest matching frame >= target size.
    let target = width.max(height).max(16);
    let mut best_idx = 0usize;
    let mut best_score = i32::MAX;
    for i in 0..count {
        let base = 6 + i * 16;
        let w = if APP_ICO_BYTES[base] == 0 {
            256
        } else {
            APP_ICO_BYTES[base] as i32
        };
        let score = if w >= target {
            w - target
        } else {
            1000 + (target - w)
        };
        if score < best_score {
            best_score = score;
            best_idx = i;
        }
    }
    let base = 6 + best_idx * 16;
    let bytes_in_res = u32::from_le_bytes([
        APP_ICO_BYTES[base + 8],
        APP_ICO_BYTES[base + 9],
        APP_ICO_BYTES[base + 10],
        APP_ICO_BYTES[base + 11],
    ]) as usize;
    let img_offset = u32::from_le_bytes([
        APP_ICO_BYTES[base + 12],
        APP_ICO_BYTES[base + 13],
        APP_ICO_BYTES[base + 14],
        APP_ICO_BYTES[base + 15],
    ]) as usize;
    let end = img_offset.saturating_add(bytes_in_res);
    if end > APP_ICO_BYTES.len() || bytes_in_res == 0 {
        return None;
    }
    let slice = &APP_ICO_BYTES[img_offset..end];
    let _keep_lookup = LookupIconIdFromDirectoryEx;
    unsafe {
        CreateIconFromResourceEx(
            slice,
            true,
            0x00030000,
            width.max(16),
            height.max(16),
            LR_DEFAULTCOLOR,
        )
        .ok()
    }
}

/// Applies embedded BiliPaw big + small icons directly to the GPUI main window & taskbar button.
fn apply_window_icons(hwnd: HWND) {
    unsafe {
        let big_w = GetSystemMetrics(SM_CXICON).max(32);
        let big_h = GetSystemMetrics(SM_CYICON).max(32);
        let sm_w = GetSystemMetrics(SM_CXSMICON).max(16);
        let sm_h = GetSystemMetrics(SM_CYSMICON).max(16);
        if let Some(big) = load_embedded_hicon(big_w, big_h) {
            let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(big.0 as isize)));
        }
        if let Some(small) = load_embedded_hicon(sm_w, sm_h) {
            let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_SMALL as usize)), Some(LPARAM(small.0 as isize)));
        }
    }
}

fn wake_main_window() {
    let raw = main_hwnd();
    if raw != 0 {
        unsafe {
            let _ = RedrawWindow(Some(HWND(raw as *mut _)), None, None, RDW_INVALIDATE);
        }
    }
}

struct SmtcHandle {
    controls: SystemMediaTransportControls,
}

// WinRT Agile SMTC controls are safely accessed behind our Mutex for metadata updates.
unsafe impl Send for SmtcHandle {}

fn cmd_queue() -> &'static Mutex<VecDeque<NativeCommand>> {
    CMD_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn push_cmd(cmd: NativeCommand) {
    cmd_queue().lock().push_back(cmd);
    wake_main_window();
}

pub fn has_pending_commands() -> bool {
    !cmd_queue().lock().is_empty()
}

/// Drains queued native events (tray menu clicks, SMTC media keys, GPU HWND stage clicks) on the GPUI thread.
pub fn drain_commands() -> Vec<NativeCommand> {
    let mut q = cmd_queue().lock();
    q.drain(..).collect()
}

/// Reads Windows personalization setting `AppsUseLightTheme` (`true` = light, `false` = dark).
pub fn is_system_light_theme() -> bool {
    unsafe {
        let mut data: u32 = 1;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut data as *mut u32).cast()),
            Some(&mut size),
        );
        if status.is_ok() {
            data != 0
        } else {
            true
        }
    }
}

/// Stores the main GPUI window `HWND`, installs embedded BiliPaw icons, 1ms timer, Aero Snap, Tray & SMTC.
pub fn register_main_hwnd(hwnd_raw: isize, enable_aero_snap: bool) {
    if hwnd_raw == 0 {
        return;
    }
    enable_high_res_timer();
    MAIN_HWND.store(hwnd_raw, Ordering::Release);
    apply_window_icons(HWND(hwnd_raw as *mut _));
    if enable_aero_snap {
        install_aero_snap(hwnd_raw);
    }
    ensure_tray_thread();
    ensure_smtc(hwnd_raw);
}

pub fn main_hwnd() -> isize {
    MAIN_HWND.load(Ordering::Acquire)
}

/// Hides the main window into the Windows system tray.
pub fn hide_main_window() {
    let raw = main_hwnd();
    if raw != 0 {
        unsafe {
            let _ = ShowWindow(HWND(raw as *mut _), SW_HIDE);
        }
    }
}

/// Restores and brings the main window to the foreground.
pub fn show_main_window() {
    let raw = main_hwnd();
    if raw != 0 {
        unsafe {
            let hwnd = HWND(raw as *mut _);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// Toggles always-on-top compact Mini-Player / PiP window geometry and restores original bounds on exit.
pub fn set_mini_pip_window(enabled: bool) {
    let raw = main_hwnd();
    if raw == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(raw as *mut _);
        if enabled {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_ok() {
                let mut wp = WINDOWPLACEMENT {
                    length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                    ..Default::default()
                };
                let was_max = GetWindowPlacement(hwnd, &mut wp).is_ok() && wp.showCmd == 3;
                *SAVED_PLACEMENT.lock() = Some((rect, was_max));
            }
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let (x, y, pip_w, pip_h) = if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(1280) as f32;
                let dpi_scale = (mon_w / 1920.0).clamp(1.0, 2.25);
                let pw = (460.0 * dpi_scale).round() as i32;
                let ph = (270.0 * dpi_scale).round() as i32;
                let pad = (24.0 * dpi_scale).round() as i32;
                (
                    mi.rcWork.right - pw - pad,
                    mi.rcWork.bottom - ph - pad,
                    pw,
                    ph,
                )
            } else {
                (100, 100, 460, 270)
            };
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, pip_w, pip_h, SWP_NOACTIVATE);
        } else {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            if let Some((r, was_max)) = SAVED_PLACEMENT.lock().take() {
                let w = (r.right - r.left).max(1020);
                let h = (r.bottom - r.top).max(640);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    w,
                    h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if was_max {
                    let wp = WINDOWPLACEMENT {
                        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                        showCmd: 3, // SW_SHOWMAXIMIZED
                        ..Default::default()
                    };
                    let _ = SetWindowPlacement(hwnd, &wp);
                }
            }
        }
    }
}

/// Safely installs `SetWindowSubclass` for frameless border resize hit-testing & taskbar-safe maximize bounds.
fn install_aero_snap(hwnd_raw: isize) {
    if SUBCLASS_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let _ = SetWindowSubclass(hwnd, Some(aero_snap_proc), AERO_SUBCLASS_ID, 0);
    }
}

unsafe extern "system" fn aero_snap_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_GETMINMAXINFO => {
            let ret = DefSubclassProc(hwnd, msg, wparam, lparam);
            let mmi = lparam.0 as *mut MINMAXINFO;
            if !mmi.is_null() {
                let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(mon, &mut mi).as_bool() {
                    let target = if FULLSCREEN_HINT.load(Ordering::Acquire) {
                        mi.rcMonitor
                    } else {
                        mi.rcWork
                    };
                    let monitor = mi.rcMonitor;
                    (*mmi).ptMaxPosition.x = target.left - monitor.left;
                    (*mmi).ptMaxPosition.y = target.top - monitor.top;
                    (*mmi).ptMaxSize.x = target.right - target.left;
                    (*mmi).ptMaxSize.y = target.bottom - target.top;
                }
            }
            ret
        }
        WM_NCHITTEST => {
            let ret = DefSubclassProc(hwnd, msg, wparam, lparam);
            if ret.0 == HTCLIENT as isize && !IsZoomed(hwnd).as_bool() {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut r = RECT::default();
                if GetWindowRect(hwnd, &mut r).is_ok() {
                    let border = 6;
                    let left = x >= r.left && x < r.left + border;
                    let right = x <= r.right && x > r.right - border;
                    let top = y >= r.top && y < r.top + border;
                    let bottom = y <= r.bottom && y > r.bottom - border;
                    if top && left {
                        return LRESULT(HTTOPLEFT as isize);
                    }
                    if top && right {
                        return LRESULT(HTTOPRIGHT as isize);
                    }
                    if bottom && left {
                        return LRESULT(HTBOTTOMLEFT as isize);
                    }
                    if bottom && right {
                        return LRESULT(HTBOTTOMRIGHT as isize);
                    }
                    if left {
                        return LRESULT(HTLEFT as isize);
                    }
                    if right {
                        return LRESULT(HTRIGHT as isize);
                    }
                    if top {
                        return LRESULT(HTTOP as isize);
                    }
                    if bottom {
                        return LRESULT(HTBOTTOM as isize);
                    }
                }
            }
            ret
        }
        _ => DefSubclassProc(hwnd, msg, wparam, lparam),
    }
}

/// Spawns a dedicated lightweight Win32 message thread hosting the System Tray icon & menu.
fn ensure_tray_thread() {
    if TRAY_STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let _ = thread::Builder::new()
        .name("pili-tray-loop".into())
        .spawn(|| unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let class_name = w!("BiliPawGpuTrayClass");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(tray_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
            let Ok(hwnd) = CreateWindowExW(
                Default::default(),
                class_name,
                w!("BiliPawTrayHost"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinst.into()),
                None,
            ) else {
                return;
            };
            TRAY_HWND.store(hwnd.0 as isize, Ordering::Release);

            let tray_icon = load_embedded_hicon(
                GetSystemMetrics(SM_CXSMICON).max(16),
                GetSystemMetrics(SM_CYSMICON).max(16),
            )
            .unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: WM_TRAY_ICON,
                hIcon: tray_icon,
                ..Default::default()
            };
            set_nid_tip(&mut nid, "BiliPaw — Rust + GPUI");
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).into() {
                if msg.message == WM_QUIT {
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            let _ = DestroyWindow(hwnd);
        });
}

fn set_nid_tip(nid: &mut NOTIFYICONDATAW, text: &str) {
    nid.szTip.fill(0);
    for (dst, src) in nid.szTip.iter_mut().take(127).zip(text.encode_utf16()) {
        *dst = src;
    }
}

pub fn update_tray_tooltip(text: &str) {
    let raw = TRAY_HWND.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    unsafe {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: HWND(raw as *mut _),
            uID: 1,
            uFlags: NIF_TIP,
            ..Default::default()
        };
        set_nid_tip(&mut nid, text);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

pub fn shutdown_tray() {
    disable_high_res_timer();
    let raw = TRAY_HWND.swap(0, Ordering::AcqRel);
    if raw != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(raw as *mut _)), WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TRAY_ICON {
        let ev = lparam.0 as u32;
        if ev == WM_LBUTTONDBLCLK {
            push_cmd(NativeCommand::ShowWindow);
            show_main_window();
            return LRESULT(0);
        }
        if ev == WM_RBUTTONUP {
            if let Ok(menu) = CreatePopupMenu() {
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_SHOW, w!("显示 BiliPaw 主窗口"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_PLAY_PAUSE, w!("播放 / 暂停"));
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_PREV, w!("上一条 / 上一集"));
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_NEXT, w!("下一条 / 下一集"));
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_LISTEN, w!("切换到「听视频」"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, CMD_TRAY_QUIT, w!("彻底退出"));

                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = SetForegroundWindow(hwnd);
                let selected = TrackPopupMenu(
                    menu,
                    TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                    pt.x,
                    pt.y,
                    Some(0),
                    hwnd,
                    None,
                );
                let _ = DestroyMenu(menu);
                let cmd_id = selected.0 as usize;
                match cmd_id {
                    CMD_TRAY_SHOW => {
                        show_main_window();
                        push_cmd(NativeCommand::ShowWindow);
                    }
                    CMD_TRAY_PLAY_PAUSE => push_cmd(NativeCommand::TogglePlayPause),
                    CMD_TRAY_PREV => push_cmd(NativeCommand::Prev),
                    CMD_TRAY_NEXT => push_cmd(NativeCommand::Next),
                    CMD_TRAY_LISTEN => {
                        show_main_window();
                        push_cmd(NativeCommand::OpenListenMode);
                    }
                    CMD_TRAY_QUIT => {
                        push_cmd(NativeCommand::QuitApp);
                    }
                    _ => {}
                }
            }
            return LRESULT(0);
        }
    }
    if msg == WM_COMMAND {
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Initializes WinRT `SystemMediaTransportControls` for Windows hardware media keys & overlay.
fn ensure_smtc(hwnd_raw: isize) {
    let slot = SMTC_STATE.get_or_init(|| Mutex::new(None));
    let mut guard = slot.lock();
    if guard.is_some() {
        return;
    }
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        let Ok(interop) = windows::core::factory::<
            SystemMediaTransportControls,
            ISystemMediaTransportControlsInterop,
        >() else {
            return;
        };
        let Ok(controls) =
            interop.GetForWindow::<SystemMediaTransportControls>(HWND(hwnd_raw as *mut _))
        else {
            return;
        };
        let _ = controls.SetIsEnabled(true);
        let _ = controls.SetIsPlayEnabled(true);
        let _ = controls.SetIsPauseEnabled(true);
        let _ = controls.SetIsNextEnabled(true);
        let _ = controls.SetIsPreviousEnabled(true);

        let handler = windows::Foundation::TypedEventHandler::new(
            |_sender: windows::core::Ref<'_, SystemMediaTransportControls>,
             args: windows::core::Ref<
                '_,
                windows::Media::SystemMediaTransportControlsButtonPressedEventArgs,
            >| {
                if let Some(a) = args.as_ref() {
                    if let Ok(btn) = a.Button() {
                        match btn {
                            SystemMediaTransportControlsButton::Play => push_cmd(NativeCommand::Play),
                            SystemMediaTransportControlsButton::Pause => {
                                push_cmd(NativeCommand::Pause)
                            }
                            SystemMediaTransportControlsButton::Next => push_cmd(NativeCommand::Next),
                            SystemMediaTransportControlsButton::Previous => {
                                push_cmd(NativeCommand::Prev)
                            }
                            _ => {}
                        }
                    }
                }
                Ok(())
            },
        );
        let _ = controls.ButtonPressed(&handler);
        *guard = Some(SmtcHandle { controls });
    }
}

/// Updates Windows SMTC overlay metadata and playback status (throttled when unchanged).
pub fn update_smtc(enabled: bool, title: &str, artist: &str, has_media: bool, playing: bool) {
    let key = (title.to_string(), artist.to_string(), has_media, playing);
    {
        let mut last = SMTC_LAST.lock();
        if *last == key && enabled {
            return;
        }
        *last = key;
    }
    let Some(slot) = SMTC_STATE.get() else {
        return;
    };
    let guard = slot.lock();
    let Some(smtc) = guard.as_ref() else {
        return;
    };
    let c = &smtc.controls;
    let _ = c.SetIsEnabled(enabled && has_media);
    if !enabled || !has_media {
        let _ = c.SetPlaybackStatus(MediaPlaybackStatus::Stopped);
        return;
    }
    let _ = c.SetPlaybackStatus(if playing {
        MediaPlaybackStatus::Playing
    } else {
        MediaPlaybackStatus::Paused
    });
    if let Ok(updater) = c.DisplayUpdater() {
        let _ = updater.SetType(MediaPlaybackType::Video);
        if let Ok(music) = updater.MusicProperties() {
            let _ = music.SetTitle(&HSTRING::from(title));
            let _ = music.SetArtist(&HSTRING::from(artist));
        }
        let _ = updater.Update();
    }
}

/// Creates or returns the native Win32 child `HWND` hosted inside the GPUI main window
/// for optional zero-copy `libmpv` `vo=gpu` + `gpu-api=d3d11` + Anime4K rendering.
pub fn ensure_video_child_hwnd() -> Option<isize> {
    let cur = CHILD_VIDEO_HWND.load(Ordering::Acquire);
    if cur != 0 {
        return Some(cur);
    }
    let parent_raw = main_hwnd();
    if parent_raw == 0 {
        return None;
    }
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("BiliPawMpvChildClass");
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(video_child_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: class_name,
            hbrBackground: HBRUSH::default(),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let Ok(child) = CreateWindowExW(
            Default::default(),
            class_name,
            w!("BiliPawMpvSurface"),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            100,
            100,
            Some(HWND(parent_raw as *mut _)),
            None,
            Some(hinst.into()),
            None,
        ) else {
            return None;
        };
        let raw = child.0 as isize;
        CHILD_VIDEO_HWND.store(raw, Ordering::Release);
        Some(raw)
    }
}

/// Updates visibility & pixel bounds of the zero-copy child video `HWND` (deduplicated to avoid 60Hz `WM_SIZE` spam).
pub fn sync_video_child_hwnd(visible: bool, x: i32, y: i32, w: i32, h: i32) {
    let raw = CHILD_VIDEO_HWND.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    let eff_vis = visible && w > 8 && h > 8;
    let next_state = if eff_vis {
        (true, x, y, w, h)
    } else {
        (false, 0, 0, 0, 0)
    };
    {
        let mut last = LAST_CHILD_BOUNDS.lock();
        if *last == next_state {
            return;
        }
        *last = next_state;
    }
    unsafe {
        let child = HWND(raw as *mut _);
        if eff_vis {
            let _ = SetWindowPos(child, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            let _ = ShowWindow(child, SW_SHOW);
        } else {
            let _ = ShowWindow(child, SW_HIDE);
        }
    }
}

#[allow(dead_code)]
pub fn video_child_hwnd() -> isize {
    CHILD_VIDEO_HWND.load(Ordering::Acquire)
}

/// Runs Windows native WinRT `Windows.Media.Ocr` on a BGRA8 frame buffer on a background thread.
pub fn recognize_bgra_ocr(width: u32, height: u32, bgra: &[u8]) -> Result<String, String> {
    if width == 0 || height == 0 || bgra.len() < (width as usize * height as usize * 4) {
        return Err("无效的视频帧数据".into());
    }
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("初始化 Windows OCR 引擎失败：{e}"))?;
    let writer = DataWriter::new().map_err(|e| format!("创建 OCR 缓冲区失败：{e}"))?;
    writer
        .WriteBytes(bgra)
        .map_err(|e| format!("写入 OCR 像素失败：{e}"))?;
    let ibuf = writer
        .DetachBuffer()
        .map_err(|e| format!("分离 OCR 缓冲区失败：{e}"))?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &ibuf,
        BitmapPixelFormat::Bgra8,
        width as i32,
        height as i32,
    )
    .map_err(|e| format!("构建 SoftwareBitmap 失败：{e}"))?;
    let op = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("启动 OCR 识别失败：{e}"))?;
    let result = op
        .get()
        .map_err(|e| format!("等待 OCR 识别结果失败：{e}"))?;
    let mut lines = Vec::new();
    if let Ok(list) = result.Lines() {
        let n = list.Size().unwrap_or(0);
        for i in 0..n {
            if let Ok(line) = list.GetAt(i) {
                if let Ok(txt) = line.Text() {
                    let s = txt.to_string_lossy();
                    if !s.trim().is_empty() {
                        lines.push(s);
                    }
                }
            }
        }
    }
    if lines.is_empty() {
        let fallback = result.Text().map(|t| t.to_string_lossy()).unwrap_or_default();
        if fallback.trim().is_empty() {
            Ok(String::new())
        } else {
            Ok(fallback)
        }
    } else {
        Ok(lines.join("\n"))
    }
}

/// Forwards real mouse clicks, double-clicks, wheel volume, and >=5px real cursor moves from the
/// D3D11 zero-copy video child HWND back into GPUI while keeping keyboard focus on the main window.
unsafe extern "system" fn video_child_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let parent = main_hwnd();
            if parent != 0 {
                let _ = SetFocus(Some(HWND(parent as *mut _)));
            }
            push_cmd(NativeCommand::StageSingleClick);
            return LRESULT(0);
        }
        WM_LBUTTONDBLCLK => {
            let parent = main_hwnd();
            if parent != 0 {
                let _ = SetFocus(Some(HWND(parent as *mut _)));
            }
            push_cmd(NativeCommand::StageDoubleClick);
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_ok() {
                let mut guard = LAST_CHILD_CURSOR.lock();
                let moved = match *guard {
                    Some((lx, ly)) => (pt.x - lx).abs() + (pt.y - ly).abs() >= 5,
                    None => true,
                };
                if moved {
                    *guard = Some((pt.x, pt.y));
                    drop(guard);
                    push_cmd(NativeCommand::StageMouseMove);
                }
            }
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16;
            if delta != 0 {
                push_cmd(NativeCommand::StageWheelDelta(delta));
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[allow(dead_code)]
const _KEEP_WS_VISIBLE: u32 = WS_VISIBLE.0;
