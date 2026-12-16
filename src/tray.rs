use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT,
    WPARAM,
};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentThreadId};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::w;

use crate::placement::{Mode, Placement, WindowEvent, cursor_position, follow_native_alt_tab};

const TRAY_CALLBACK: u32 = WM_APP + 1;
const TRAY_INPUT: u32 = WM_APP + 2;
const WINDOW_EVENTS: u32 = WM_APP + 3;
const SHELL_RESTARTED: u32 = WM_APP + 4;
const TIMER_ID: usize = 1;
const ICON_ID: u32 = 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const TOGGLE: u32 = 1;
const FOCUS: u32 = 2;
const CURSOR: u32 = 3;
const PAUSE: u32 = 4;
const EXIT: u32 = 5;
const NATIVE_ALT_TAB: u32 = 6;

thread_local! {
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    static EVENTS: RefCell<VecDeque<WindowEvent>> = const { RefCell::new(VecDeque::new()) };
}

struct Tray {
    hwnd: HWND,
    icon: HICON,
    added: bool,
    next_add: Instant,
    placement: Placement,
    mode: Mode,
    enabled: bool,
    paused_until: Option<Instant>,
    verbose: bool,
    native_alt_tab: bool,
}

impl Tray {
    fn sync(&mut self) {
        self.placement
            .configure(self.mode, self.enabled && self.paused_until.is_none());
        self.update_icon();
        if self.verbose {
            eprintln!("Screenward: {}", self.status());
        }
    }

    fn status(&self) -> &'static str {
        if !self.enabled {
            return "placement off";
        }
        if self.paused_until.is_some() {
            return "paused for 10 minutes";
        }
        match self.mode {
            Mode::Focus => "focus mode",
            Mode::Cursor => "cursor mode",
        }
    }

    fn icon_data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: TRAY_CALLBACK,
            hIcon: self.icon,
            ..Default::default()
        };
        for (slot, value) in data.szTip.iter_mut().zip(
            "Screenward — "
                .encode_utf16()
                .chain(self.status().encode_utf16()),
        ) {
            *slot = value;
        }
        data
    }

    fn update_icon(&mut self) {
        let mut data = self.icon_data();
        unsafe {
            if self.added && Shell_NotifyIconW(NIM_MODIFY, &data) != 0 {
                return;
            }
            self.added = Shell_NotifyIconW(NIM_ADD, &data) != 0;
            if self.added {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                if Shell_NotifyIconW(NIM_SETVERSION, &data) == 0 {
                    Shell_NotifyIconW(NIM_DELETE, &data);
                    self.added = false;
                }
            }
        }
        self.next_add = Instant::now() + Duration::from_secs(2);
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if self.paused_until.is_some_and(|until| now >= until) {
            self.paused_until = None;
            self.sync();
        }
        if !self.added && now >= self.next_add {
            self.update_icon();
        }
        self.placement.tick();
    }

    fn show_menu(&mut self, point: POINT) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let checked = |selected| if selected { MF_CHECKED } else { MF_UNCHECKED };
            AppendMenuW(
                menu,
                MF_STRING | checked(self.enabled),
                TOGGLE as usize,
                w!("Window placement"),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING | checked(self.mode == Mode::Focus),
                FOCUS as usize,
                w!("Follow last work window"),
            );
            AppendMenuW(
                menu,
                MF_STRING | checked(self.mode == Mode::Cursor),
                CURSOR as usize,
                w!("Follow cursor"),
            );
            AppendMenuW(
                menu,
                MF_STRING | if self.enabled { MF_ENABLED } else { MF_GRAYED },
                PAUSE as usize,
                if self.paused_until.is_some() {
                    w!("Resume placement")
                } else {
                    w!("Pause placement for 10 minutes")
                },
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING | checked(self.native_alt_tab),
                NATIVE_ALT_TAB as usize,
                w!("Native Alt+Tab follows cursor"),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, EXIT as usize, w!("Exit Screenward"));

            // A user-opened tray menu needs a foreground owner to dismiss on outside click.
            SetForegroundWindow(self.hwnd);
            let command = TrackPopupMenuEx(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                point.x,
                point.y,
                self.hwnd,
                null(),
            ) as u32;
            PostMessageW(self.hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);
            Shell_NotifyIconW(NIM_SETFOCUS, &self.icon_data());
            match command {
                TOGGLE => {
                    self.enabled = !self.enabled;
                    self.paused_until = None;
                }
                FOCUS => self.mode = Mode::Focus,
                CURSOR => self.mode = Mode::Cursor,
                PAUSE => {
                    self.paused_until = self
                        .paused_until
                        .is_none()
                        .then(|| Instant::now() + Duration::from_secs(10 * 60));
                }
                NATIVE_ALT_TAB => self.native_alt_tab = !self.native_alt_tab,
                EXIT => {
                    PostQuitMessage(0);
                    return;
                }
                _ => return,
            }
        }
        self.sync();
    }

    fn menu_anchor(&self, event: u32, packed: WPARAM) -> Option<POINT> {
        if event != WM_CONTEXTMENU {
            return Some(POINT {
                x: packed as i16 as i32,
                y: (packed >> 16) as i16 as i32,
            });
        }
        // Version 4 does not define a packed anchor for WM_CONTEXTMENU.
        let identity = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            ..Default::default()
        };
        let mut bounds = RECT::default();
        if unsafe { Shell_NotifyIconGetRect(&identity, &mut bounds) } >= 0
            && bounds.right > bounds.left
            && bounds.bottom > bounds.top
        {
            return Some(POINT {
                x: bounds.left,
                y: bounds.bottom,
            });
        }
        cursor_position()
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.icon_data());
            DestroyIcon(self.icon);
            DestroyWindow(self.hwnd);
        }
    }
}

struct Instance(HANDLE);

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

struct Hook(HWINEVENTHOOK);

impl Drop for Hook {
    fn drop(&mut self) {
        unsafe { UnhookWinEvent(self.0) };
    }
}

pub fn run(verbose: bool, cursor_mode: bool) -> io::Result<()> {
    unsafe {
        if verbose && !cfg!(debug_assertions) {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
        let handle = CreateMutexW(null(), 0, w!("Local\\Screenward.Tray.v1"));
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let existing = GetLastError() == ERROR_ALREADY_EXISTS;
        let _instance = Instance(handle);
        if existing {
            if verbose {
                eprintln!("Screenward is already running.");
            } else {
                MessageBoxW(
                    null_mut(),
                    w!(
                        "Screenward is already running. Use Exit Screenward in its tray menu before starting another copy."
                    ),
                    w!("Screenward"),
                    MB_ICONINFORMATION,
                );
            }
            return Ok(());
        }
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            return Err(io::Error::last_os_error());
        }

        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        if taskbar_created == 0 {
            return Err(io::Error::last_os_error());
        }
        TASKBAR_CREATED.set(taskbar_created);
        let module = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: module,
            lpszClassName: w!("ScreenwardTray"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.lpszClassName,
            w!("Screenward"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mode = if cursor_mode {
            Mode::Cursor
        } else {
            Mode::Focus
        };
        let mut tray = Tray {
            hwnd,
            icon: load_icon(),
            added: false,
            next_add: Instant::now(),
            placement: Placement::new(mode, verbose),
            mode,
            enabled: true,
            paused_until: None,
            verbose,
            native_alt_tab: true,
        };
        if tray.icon.is_null() {
            return Err(io::Error::last_os_error());
        }

        // A single out-of-context hook preserves the order of create, foreground and show.
        let handle = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_OBJECT_HIDE,
            null_mut(),
            Some(window_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let _hook = Hook(handle);
        if SetTimer(hwnd, TIMER_ID, 100, None) == 0 {
            return Err(io::Error::last_os_error());
        }
        tray.sync();

        let mut message = MSG::default();
        loop {
            match GetMessageW(&mut message, null_mut(), 0, 0) {
                -1 => return Err(io::Error::last_os_error()),
                0 => break,
                _ => {}
            }
            while let Some(event) = EVENTS.with_borrow_mut(VecDeque::pop_front) {
                if tray.native_alt_tab {
                    follow_native_alt_tab(event, tray.verbose);
                }
                tray.placement.event(event);
            }
            match message.message {
                WINDOW_EVENTS => {}
                WM_TIMER if message.hwnd == hwnd && message.wParam == TIMER_ID => tray.tick(),
                SHELL_RESTARTED => {
                    tray.added = false;
                    tray.update_icon();
                }
                TRAY_INPUT => {
                    let event = message.lParam as u32 & 0xffff;
                    if matches!(event, WM_CONTEXTMENU | NIN_SELECT | NIN_KEYSELECT)
                        && let Some(point) = tray.menu_anchor(event, message.wParam)
                    {
                        tray.show_menu(point);
                    }
                }
                _ => {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
        Ok(())
    }
}

fn load_icon() -> HICON {
    const PNG: &[u8] = include_bytes!("../assets/screenward.png");
    #[repr(align(4))]
    struct IconBytes([u8; PNG.len()]);
    static BYTES: IconBytes = IconBytes(*include_bytes!("../assets/screenward.png"));
    unsafe {
        CreateIconFromResourceEx(BYTES.0.as_ptr(), PNG.len() as u32, 1, 0x00030000, 32, 32, 0)
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if message == TRAY_CALLBACK {
            PostThreadMessageW(GetCurrentThreadId(), TRAY_INPUT, wp, lp);
            return 0;
        }
        if message == TASKBAR_CREATED.get() {
            PostThreadMessageW(GetCurrentThreadId(), SHELL_RESTARTED, 0, 0);
            return 0;
        }
        if message == WM_DESTROY {
            PostQuitMessage(0);
            return 0;
        }
        DefWindowProcW(hwnd, message, wp, lp)
    }
}

unsafe extern "system" fn window_event(
    _hook: HWINEVENTHOOK,
    kind: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    thread: u32,
    tick: u32,
) {
    if hwnd.is_null()
        || object != OBJID_WINDOW
        || child != 0
        || !matches!(
            kind,
            EVENT_SYSTEM_FOREGROUND
                | EVENT_SYSTEM_MOVESIZESTART
                | EVENT_SYSTEM_MOVESIZEEND
                | EVENT_OBJECT_CREATE
                | EVENT_OBJECT_DESTROY
                | EVENT_OBJECT_SHOW
                | EVENT_OBJECT_HIDE
        )
    {
        return;
    }
    let cursor = if matches!(kind, EVENT_OBJECT_CREATE | EVENT_OBJECT_SHOW) {
        cursor_position()
    } else {
        None
    };
    let wake = EVENTS.with_borrow_mut(|events| {
        let wake = events.is_empty();
        events.push_back(WindowEvent {
            kind,
            hwnd,
            thread,
            tick,
            cursor,
        });
        wake
    });
    if wake {
        unsafe { PostThreadMessageW(GetCurrentThreadId(), WINDOW_EVENTS, 0, 0) };
    }
}
