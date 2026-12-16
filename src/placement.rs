use std::collections::HashMap;
use std::io;
use std::mem::size_of;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const FIRST_SHOW_SETTLE: Duration = Duration::from_millis(250);
const DPI_SETTLE: Duration = Duration::from_millis(450);
const SHOW_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Focus,
    Cursor,
}

#[derive(Clone, Copy)]
pub struct WindowEvent {
    pub kind: u32,
    pub hwnd: HWND,
    pub thread: u32,
    pub tick: u32,
    pub cursor: Option<POINT>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Display {
    handle: HMONITOR,
    device: [u16; 32],
}

impl Display {
    fn from_handle(handle: HMONITOR) -> Option<Self> {
        let info = monitor_info(handle)?;
        Some(Self {
            handle,
            device: info.szDevice,
        })
    }

    fn current_info(self) -> Option<MONITORINFO> {
        let info = monitor_info(self.handle)?;
        (self.device == info.szDevice).then_some(info.monitorInfo)
    }
}

fn monitor_info(handle: HMONITOR) -> Option<MONITORINFOEXW> {
    if handle.is_null() {
        return None;
    }
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // MONITORINFO is the first field of MONITORINFOEXW.
    (unsafe { GetMonitorInfoW(handle, &mut info.monitorInfo) } != 0).then_some(info)
}

fn window_monitor(hwnd: HWND) -> Option<Display> {
    Display::from_handle(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) })
}

fn cursor_monitor(point: POINT) -> Option<Display> {
    Display::from_handle(unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) })
}

pub fn cursor_position() -> Option<POINT> {
    let mut cursor = POINT::default();
    (unsafe { GetCursorPos(&mut cursor) } != 0).then_some(cursor)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WindowId {
    thread: u32,
    process: u32,
}

impl WindowId {
    fn of(hwnd: HWND) -> Option<Self> {
        let mut process = 0;
        let thread = unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
        (thread != 0).then_some(Self { thread, process })
    }
}

struct WorkWindow {
    hwnd: HWND,
    id: WindowId,
    display: Display,
}

#[derive(Clone, Copy)]
enum Stage {
    Hidden,
    FirstShow,
    DpiCorrection(Display),
}

#[derive(Clone, Copy)]
struct Candidate {
    id: WindowId,
    selected: Option<Display>,
    cursor: Option<Display>,
    stage: Stage,
    due: Instant,
}

pub struct Placement {
    last_work: Option<WorkWindow>,
    new_windows: HashMap<HWND, Candidate>,
    mode: Mode,
    enabled_since: Option<u64>,
    verbose: bool,
}

impl Placement {
    pub fn new(mode: Mode, verbose: bool) -> Self {
        let mut placement = Self {
            last_work: None,
            new_windows: HashMap::new(),
            mode,
            enabled_since: Some(unsafe { GetTickCount64() }),
            verbose,
        };
        placement.remember_work(unsafe { GetForegroundWindow() });
        placement
    }

    pub fn configure(&mut self, mode: Mode, enabled: bool) {
        if self.mode == mode && self.enabled_since.is_some() == enabled {
            return;
        }
        self.mode = mode;
        // Apply an explicit mode or pause change only to subsequent creations.
        self.new_windows.clear();
        self.enabled_since = enabled.then(|| unsafe { GetTickCount64() });
    }

    pub fn event(&mut self, event: WindowEvent) {
        let WindowEvent {
            kind,
            hwnd,
            thread,
            tick,
            cursor,
        } = event;
        match kind {
            EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MOVESIZEEND => {
                if (kind == EVENT_SYSTEM_FOREGROUND || unsafe { GetForegroundWindow() } == hwnd)
                    && !self.new_windows.contains_key(&hwnd)
                    && WindowId::of(hwnd).is_some_and(|id| id.thread == thread)
                {
                    self.remember_work(hwnd);
                }
            }
            EVENT_OBJECT_DESTROY | EVENT_SYSTEM_MOVESIZESTART => {
                self.new_windows.remove(&hwnd);
            }
            EVENT_OBJECT_HIDE => {
                if self.new_windows.get(&hwnd).is_some_and(|candidate| {
                    candidate.id.thread == thread && !matches!(candidate.stage, Stage::Hidden)
                }) {
                    self.new_windows.remove(&hwnd);
                }
            }
            EVENT_OBJECT_CREATE => {
                if self
                    .enabled_since
                    .is_none_or(|start| event_tick(tick, unsafe { GetTickCount64() }) < start)
                    || !is_top_level(hwnd)
                {
                    return;
                }
                let Some(id) = WindowId::of(hwnd).filter(|id| id.thread == thread) else {
                    return;
                };
                let cursor = cursor.and_then(cursor_monitor);
                let selected = choose_target(self.mode, self.work_display(), cursor);
                self.new_windows.entry(hwnd).or_insert(Candidate {
                    id,
                    selected,
                    cursor,
                    stage: Stage::Hidden,
                    due: Instant::now() + SHOW_TIMEOUT,
                });
            }
            EVENT_OBJECT_SHOW => {
                if let Some(candidate) = self.new_windows.get_mut(&hwnd)
                    && matches!(candidate.stage, Stage::Hidden)
                    && candidate.id.thread == thread
                {
                    candidate.stage = Stage::FirstShow;
                    candidate.due = Instant::now() + FIRST_SHOW_SETTLE;
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        // Borrow the tracker fields independently so the hot path does not allocate a list of HWNDs.
        let verbose = self.verbose;
        let mut completed_foreground = false;
        self.new_windows.retain(|&hwnd, candidate| {
            if now < candidate.due {
                return true;
            }
            if let Some(display) = place_candidate(hwnd, *candidate, verbose) {
                candidate.stage = Stage::DpiCorrection(display);
                candidate.due = now + DPI_SETTLE;
                return true;
            }
            completed_foreground |= unsafe { GetForegroundWindow() } == hwnd;
            false
        });
        if completed_foreground {
            let foreground = unsafe { GetForegroundWindow() };
            if !self.new_windows.contains_key(&foreground) {
                self.remember_work(foreground);
            }
        }
    }

    fn remember_work(&mut self, hwnd: HWND) {
        if !is_app_window(hwnd) {
            return;
        }
        if let (Some(id), Some(display)) = (WindowId::of(hwnd), window_monitor(hwnd)) {
            self.last_work = Some(WorkWindow { hwnd, id, display });
        }
    }

    fn work_display(&self) -> Option<Display> {
        let work = self.last_work.as_ref()?;
        // Follow a still-active work window moved with a display shortcut or Snap.
        // A shell overlay must not replace the cached work display.
        if unsafe { GetForegroundWindow() } == work.hwnd && WindowId::of(work.hwnd) == Some(work.id)
        {
            return window_monitor(work.hwnd);
        }
        work.display.current_info().map(|_| work.display)
    }
}

fn event_tick(event: u32, now: u64) -> u64 {
    now.saturating_sub(u64::from((now as u32).wrapping_sub(event)))
}

fn choose_target<T>(mode: Mode, work: Option<T>, cursor: Option<T>) -> Option<T> {
    match mode {
        Mode::Focus => work.or(cursor),
        Mode::Cursor => cursor,
    }
}

fn is_top_level(hwnd: HWND) -> bool {
    unsafe {
        !hwnd.is_null()
            && GetAncestor(hwnd, GA_ROOT) == hwnd
            && (GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CHILD) == 0
    }
}

fn is_app_window(hwnd: HWND) -> bool {
    if !is_top_level(hwnd) {
        return false;
    }
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if IsWindowVisible(hwnd) == 0
            || IsIconic(hwnd) != 0
            || !GetWindow(hwnd, GW_OWNER).is_null()
            || ex_style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_DLGMODALFRAME) != 0
            || style & (WS_DISABLED | WS_POPUP) != 0
            || (style & WS_CAPTION != WS_CAPTION && style & WS_THICKFRAME == 0)
        {
            return false;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            size_of::<u32>() as u32,
        ) < 0
            || cloaked != 0
        {
            return false;
        }
        let Some(class) = class_name(hwnd) else {
            return false;
        };
        if matches!(
            class.as_str(),
            "#32770"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Progman"
                | "WorkerW"
                | "TaskSwitcherWnd"
                | "MultitaskingViewFrame"
                | "ForegroundStaging"
        ) {
            return false;
        }
        WindowId::of(hwnd).is_some_and(|id| normal_app_process(id.process, &class))
    }
}

fn class_name(hwnd: HWND) -> Option<String> {
    let mut class = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) } as usize;
    (length != 0).then(|| String::from_utf16_lossy(&class[..length]))
}

fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut image = [0u16; 1024];
        let mut length = image.len() as u32;
        let result = QueryFullProcessImageNameW(process, 0, image.as_mut_ptr(), &mut length);
        CloseHandle(process);
        if result == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&image[..length as usize]);
        Some(
            path.rsplit('\\')
                .next()
                .unwrap_or(&path)
                .to_ascii_lowercase(),
        )
    }
}

fn normal_app_process(pid: u32, class: &str) -> bool {
    match process_name(pid).as_deref() {
        Some("explorer.exe") => matches!(class, "CabinetWClass" | "ExploreWClass"),
        None
        | Some(
            "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "searchapp.exe"
            | "searchui.exe"
            | "shellexperiencehost.exe"
            | "shellhost.exe"
            | "textinputhost.exe"
            | "lockapp.exe"
            | "screenclippinghost.exe"
            | "shellexperiencehostbroker.exe",
        ) => false,
        Some(_) => true,
    }
}

fn is_classic_run_dialog(hwnd: HWND, id: WindowId) -> bool {
    // The classic Run dialog is localized. Match its Explorer-owned template and controls.
    unsafe {
        IsWindowVisible(hwnd) != 0
            && class_name(hwnd).as_deref() == Some("#32770")
            && process_name(id.process).as_deref() == Some("explorer.exe")
            && WindowId::of(GetWindow(hwnd, GW_OWNER))
                .is_some_and(|owner| owner.process == id.process)
            && class_name(GetDlgItem(hwnd, 12298)).as_deref() == Some("ComboBox")
            && class_name(GetDlgItem(hwnd, 12288)).as_deref() == Some("Button")
    }
}

pub fn follow_native_alt_tab(event: WindowEvent, verbose: bool) {
    // Explorer can take foreground before its XAML host is visible.
    if event.kind != EVENT_OBJECT_SHOW {
        return;
    }
    let hwnd = event.hwnd;
    let mut title = [0u16; 64];
    unsafe {
        if hwnd != GetForegroundWindow()
            || IsWindowVisible(hwnd) == 0
            || !GetWindow(hwnd, GW_OWNER).is_null()
            || class_name(hwnd).as_deref() != Some("XamlExplorerHostIslandWindow")
        {
            return;
        }
        let length = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) as usize;
        if title[..length]
            .iter()
            .copied()
            .ne("Task Switching".encode_utf16())
        {
            return;
        }
        // Other Explorer surfaces share the host class. Only move the verified
        // Task Switching window owned by the running Windows shell.
        let Some(window) = WindowId::of(hwnd) else {
            return;
        };
        if window.thread != event.thread
            || !WindowId::of(GetShellWindow()).is_some_and(|shell| shell.process == window.process)
        {
            return;
        }
    }
    let Some(target) = event.cursor.and_then(cursor_monitor) else {
        return;
    };
    if window_monitor(hwnd) == Some(target) {
        return;
    }
    let Some(info) = target.current_info() else {
        return;
    };
    let work = info.rcWork;
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0
        || width(rect) <= 0
        || height(rect) <= 0
        || width(work) <= 0
        || height(work) <= 0
    {
        return;
    }
    match queue_move(hwnd, rect, fit(rect, work, true)) {
        Ok(()) if verbose => {
            let device = String::from_utf16_lossy(&target.device);
            eprintln!(
                "Screenward: native Alt+Tab move queued on {}",
                device.trim_end_matches('\0')
            );
        }
        Err(error) if verbose => eprintln!("Screenward: native Alt+Tab move failed: {error}"),
        _ => {}
    }
}

fn place_candidate(hwnd: HWND, candidate: Candidate, verbose: bool) -> Option<Display> {
    if matches!(candidate.stage, Stage::Hidden)
        || WindowId::of(hwnd) != Some(candidate.id)
        || unsafe { IsZoomed(hwnd) } != 0
    {
        return None;
    }
    let run_dialog = is_classic_run_dialog(hwnd, candidate.id);
    if !run_dialog && !is_app_window(hwnd) {
        return None;
    }
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 || width(rect) < 100 || height(rect) < 64 {
        return None;
    }
    let current = window_monitor(hwnd);
    if current
        .and_then(Display::current_info)
        .is_some_and(|info| covers(rect, info.rcMonitor, 2))
    {
        return None;
    }

    let (target, retry) = match candidate.stage {
        Stage::FirstShow => (
            [
                candidate.selected,
                candidate.cursor,
                cursor_position().and_then(cursor_monitor),
            ]
            .into_iter()
            .flatten()
            .find(|display| display.current_info().is_some())?,
            false,
        ),
        // Correct an app's DPI-driven resize only while it is still on the intended monitor.
        Stage::DpiCorrection(target) if current == Some(target) => (target, true),
        _ => return None,
    };
    let work = target.current_info()?.rcWork;
    if width(work) <= 0 || height(work) <= 0 || covers(work, rect, 0) {
        return None;
    }
    let destination = fit(rect, work, current != Some(target));
    let result = queue_move(hwnd, rect, destination);
    if verbose {
        match &result {
            Ok(()) => {
                let device = String::from_utf16_lossy(&target.device);
                eprintln!(
                    "Screenward: placement queued on {} at ({}, {}), {}x{}{}",
                    device.trim_end_matches('\0'),
                    destination.left,
                    destination.top,
                    width(destination),
                    height(destination),
                    if retry { " (DPI correction)" } else { "" }
                );
            }
            Err(error) => eprintln!("Screenward: placement failed: {error}"),
        }
    }
    (result.is_ok() && !retry).then_some(target)
}

fn queue_move(hwnd: HWND, rect: RECT, destination: RECT) -> io::Result<()> {
    let mut flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;
    if width(rect) == width(destination) && height(rect) == height(destination) {
        flags |= SWP_NOSIZE;
    }
    let success = unsafe {
        SetWindowPos(
            hwnd,
            null_mut(),
            destination.left,
            destination.top,
            width(destination),
            height(destination),
            flags,
        )
    } != 0;
    if success {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn width(rect: RECT) -> i32 {
    rect.right - rect.left
}

fn height(rect: RECT) -> i32 {
    rect.bottom - rect.top
}

fn covers(outer: RECT, inner: RECT, tolerance: i32) -> bool {
    outer.left <= inner.left + tolerance
        && outer.top <= inner.top + tolerance
        && outer.right >= inner.right - tolerance
        && outer.bottom >= inner.bottom - tolerance
}

fn fit(rect: RECT, work: RECT, center: bool) -> RECT {
    let w = width(rect).min(width(work));
    let h = height(rect).min(height(work));
    let (left, top) = if center {
        (
            work.left + (width(work) - w) / 2,
            work.top + (height(work) - h) / 2,
        )
    } else {
        (
            rect.left.clamp(work.left, work.right - w),
            rect.top.clamp(work.top, work.bottom - h),
        )
    };
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_launch_with_cursor_on_other_monitor() {
        let work = Some("external");
        let cursor = Some("laptop");
        assert_eq!(choose_target(Mode::Focus, work, cursor), work);
        assert_eq!(choose_target(Mode::Cursor, work, cursor), cursor);
        assert_eq!(choose_target(Mode::Focus, None, cursor), cursor);
    }

    #[test]
    fn mixed_size_displays_and_negative_coordinates() {
        let work = RECT {
            left: -1920,
            top: 40,
            right: 0,
            bottom: 1040,
        };
        let large = RECT {
            left: 10,
            top: 0,
            right: 2810,
            bottom: 1550,
        };
        let resized = fit(large, work, true);
        assert!(covers(work, resized, 0) && covers(resized, work, 0));
        let small = RECT {
            left: 0,
            top: 0,
            right: 800,
            bottom: 600,
        };
        let centered = fit(small, work, true);
        assert_eq!((centered.left, centered.top), (-1360, 240));
        let clamped = fit(
            RECT {
                left: -500,
                ..centered
            },
            work,
            false,
        );
        assert!(covers(work, clamped, 0));
    }

    #[test]
    fn pause_boundary_rejects_old_events_even_across_tick_wrap() {
        let now = u64::from(u32::MAX) + 3;
        assert_eq!(event_tick(u32::MAX, now), now - 3);
        assert_eq!(event_tick(2, now), now);
        let later = now + u64::from(i32::MAX as u32) + 10;
        assert!(event_tick(later as u32, later) > now);
    }

    #[test]
    fn pausing_discards_pending_placement_and_resume_starts_fresh() {
        let mut placement = Placement::new(Mode::Focus, false);
        placement.new_windows.insert(
            null_mut(),
            Candidate {
                id: WindowId {
                    thread: 1,
                    process: 1,
                },
                selected: None,
                cursor: None,
                stage: Stage::FirstShow,
                due: Instant::now(),
            },
        );
        placement.configure(Mode::Focus, false);
        assert!(placement.enabled_since.is_none());
        assert!(placement.new_windows.is_empty());
        placement.configure(Mode::Focus, true);
        assert!(placement.enabled_since.is_some());
        assert!(placement.new_windows.is_empty());
    }
}
