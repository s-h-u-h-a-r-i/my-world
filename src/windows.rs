//! Native window and message loop for the Windows desktop build.

use std::ffi::c_void;
use std::io;
use std::ptr::{null, null_mut, without_provenance, without_provenance_mut};

type Handle = *mut c_void;
type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

const CW_USEDEFAULT: i32 = i32::MIN;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const SW_SHOW: i32 = 5;
const WM_DESTROY: u32 = 0x0002;
const IDC_ARROW: usize = 32_512;
const COLOR_WINDOW: usize = 5;
const INITIAL_WIDTH: i32 = 960;
const INITIAL_HEIGHT: i32 = 640;

#[repr(C)]
struct WindowClass {
    style: u32,
    procedure: WindowProc,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> Handle;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn LoadCursorW(instance: Handle, cursor_name: *const u16) -> Handle;
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        extended_style: u32,
        class_name: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        parameter: *mut c_void,
    ) -> Handle;
    fn ShowWindow(window: Handle, command: i32) -> i32;
    fn GetMessageW(message: *mut Message, window: Handle, min: u32, max: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn DefWindowProcW(window: Handle, message: u32, w_param: usize, l_param: isize) -> isize;
    fn PostQuitMessage(exit_code: i32);
}

pub fn run() -> io::Result<()> {
    let class_name = wide_string("MyWorldWindow");
    let title = wide_string("My World");

    // SAFETY: The null module name requests the current executable. Window
    // creation and the message loop both run on this thread.
    unsafe {
        let instance = GetModuleHandleW(null());
        if instance.is_null() {
            return Err(io::Error::last_os_error());
        }

        let cursor = LoadCursorW(null_mut(), without_provenance(IDC_ARROW));
        if cursor.is_null() {
            return Err(io::Error::last_os_error());
        }

        let class = WindowClass {
            style: 0,
            procedure: window_proc,
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor,
            // Win32 accepts a system colour index plus one as a class brush.
            background: without_provenance_mut(COLOR_WINDOW + 1),
            menu_name: null(),
            class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }

        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            INITIAL_WIDTH,
            INITIAL_HEIGHT,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        ShowWindow(window, SW_SHOW);

        let mut message = std::mem::MaybeUninit::<Message>::uninit();
        loop {
            match GetMessageW(message.as_mut_ptr(), null_mut(), 0, 0) {
                -1 => return Err(io::Error::last_os_error()),
                0 => return Ok(()),
                _ => {
                    // A positive result initializes the message for dispatch.
                    TranslateMessage(message.as_ptr());
                    DispatchMessageW(message.as_ptr());
                }
            }
        }
    }
}

fn wide_string(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn window_proc(
    window: Handle,
    message: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    if message == WM_DESTROY {
        // SAFETY: Win32 calls this procedure on the window's message thread.
        unsafe { PostQuitMessage(0) };
        return 0;
    }

    // SAFETY: Forward the arguments Win32 supplied for this window message.
    unsafe { DefWindowProcW(window, message, w_param, l_param) }
}
