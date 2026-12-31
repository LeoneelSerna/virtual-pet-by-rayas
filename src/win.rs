//! Virtual Pet - By Rayas: mascota de escritorio para Windows que
//! el usuario crea. Sin mascota por defecto: al primer arranque un
//! asistente pide nombre del usuario, nombre de la mascota y una
//! descripción, genera el prompt para crear la plantilla 8×8 y
//! espera (guardando todo) hasta que el usuario la suba. Ventana
//! transparente (layered) siempre encima; clic derecho para opciones.

use image::{imageops, RgbaImage};
use std::collections::VecDeque;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::Instant;

// ---------------------------------------------------------------- Win32 FFI
type HWND = isize;
type HDC = isize;
type HINSTANCE = isize;
type HMENU = isize;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type BOOL = i32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Size {
    cx: i32,
    cy: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}
#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    time: u32,
    pt: Point,
    l_private: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}
#[repr(C)]
#[derive(Default)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}
#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 3],
}
#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: usize,
    lp_template_name: *const u16,
    pv_reserved: *mut core::ffi::c_void,
    dw_reserved: u32,
    flags_ex: u32,
}
#[repr(C)]
struct LastInputInfo {
    cb_size: u32,
    dw_time: u32,
}
#[repr(C)]
#[derive(Default)]
struct WinSystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}
#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    h_wnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: isize,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: isize,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(wc: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut core::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: u32, max: u32) -> BOOL;
    fn TranslateMessage(msg: *const Msg) -> BOOL;
    fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> BOOL;
    fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: usize) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    fn UpdateLayeredWindow(
        hwnd: HWND,
        hdc_dst: HDC,
        ppt_dst: *const Point,
        psize: *const Size,
        hdc_src: HDC,
        ppt_src: *const Point,
        cr_key: u32,
        pblend: *const BlendFunction,
        dw_flags: u32,
    ) -> BOOL;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn SetWindowLongPtrW(hwnd: HWND, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn GetWindowRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    fn GetCursorPos(pt: *mut Point) -> BOOL;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> isize;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> isize;
    fn SystemParametersInfoW(
        action: u32,
        param: u32,
        pv: *mut core::ffi::c_void,
        win_ini: u32,
    ) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, item: *const u16) -> BOOL;
    fn TrackPopupMenu(
        menu: HMENU,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: HWND,
        rect: *const Rect,
    ) -> BOOL;
    fn DestroyMenu(menu: HMENU) -> BOOL;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, typ: u32) -> i32;
    fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
    fn RegisterHotKey(hwnd: HWND, id: i32, modifiers: u32, vk: u32) -> BOOL;
    fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    fn GetLastInputInfo(info: *mut LastInputInfo) -> BOOL;
    // v1.5: solo actividad (¿hay pulsación?), nunca qué se escribió.
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn GetForegroundWindow() -> HWND;
    fn GetClassNameW(hwnd: HWND, name: *mut u16, max: i32) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn IsIconic(hwnd: HWND) -> BOOL;
    fn DrawTextW(hdc: HDC, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
    fn GetWindowTextW(hwnd: HWND, text: *mut u16, max: i32) -> i32;
    fn SendMessageW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    fn GetClientRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    fn GetParent(hwnd: HWND) -> HWND;
    fn CallWindowProcW(proc_: isize, hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn BeginPaint(hwnd: HWND, paint: *mut PaintStruct) -> HDC;
    fn EndPaint(hwnd: HWND, paint: *const PaintStruct) -> BOOL;
    fn InvalidateRect(hwnd: HWND, rect: *const Rect, erase: BOOL) -> BOOL;
    fn SetFocus(hwnd: HWND) -> HWND;
    fn OpenClipboard(hwnd: HWND) -> BOOL;
    fn EmptyClipboard() -> BOOL;
    fn SetClipboardData(format: u32, data: isize) -> isize;
    fn CloseClipboard() -> BOOL;
    fn FillRect(hdc: HDC, rect: *const Rect, brush: isize) -> i32;
}
#[repr(C)]
struct PaintStruct {
    hdc: HDC,
    erase: BOOL,
    rc_paint: Rect,
    restore: BOOL,
    inc_update: BOOL,
    reserved: [u8; 32],
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateDIBSection(
        hdc: HDC,
        bmi: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut core::ffi::c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    fn SelectObject(hdc: HDC, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> BOOL;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_prec: u32,
        clip_prec: u32,
        quality: u32,
        pitch_family: u32,
        face: *const u16,
    ) -> isize;
    fn StretchDIBits(
        hdc: HDC,
        x_dst: i32,
        y_dst: i32,
        w_dst: i32,
        h_dst: i32,
        x_src: i32,
        y_src: i32,
        w_src: i32,
        h_src: i32,
        bits: *const core::ffi::c_void,
        bmi: *const BitmapInfo,
        usage: u32,
        rop: u32,
    ) -> i32;
    fn CreateSolidBrush(color: u32) -> isize;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconDataW) -> BOOL;
    fn DragAcceptFiles(hwnd: HWND, accept: BOOL);
    fn DragQueryFileW(hdrop: isize, index: u32, file: *mut u16, cch: u32) -> u32;
    fn DragFinish(hdrop: isize);
    fn ShellExecuteW(
        hwnd: HWND,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: HINSTANCE, flags: u32) -> BOOL;
}
#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> BOOL;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn CreateMutexW(attrs: *mut core::ffi::c_void, initial_owner: BOOL, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn GetModuleFileNameW(module: HINSTANCE, filename: *mut u16, size: u32) -> u32;
    fn GetTickCount() -> u32;
    fn GetLocalTime(time: *mut WinSystemTime);
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(mem: isize) -> *mut core::ffi::c_void;
    fn GlobalUnlock(mem: isize) -> BOOL;
    fn GlobalFree(mem: isize) -> isize;
    fn CloseHandle(handle: isize) -> BOOL;
}
#[link(name = "wininet")]
extern "system" {
    fn InternetOpenW(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> isize;
    fn InternetOpenUrlW(
        session: isize,
        url: *const u16,
        headers: *const u16,
        headers_len: u32,
        flags: u32,
        context: usize,
    ) -> isize;
    fn HttpQueryInfoW(
        request: isize,
        info_level: u32,
        buffer: *mut core::ffi::c_void,
        len: *mut u32,
        index: *mut u32,
    ) -> BOOL;
    fn InternetReadFile(
        request: isize,
        buffer: *mut core::ffi::c_void,
        to_read: u32,
        read: *mut u32,
    ) -> BOOL;
    fn InternetCloseHandle(handle: isize) -> BOOL;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        key: isize,
        subkey: *const u16,
        options: u32,
        sam: u32,
        result: *mut isize,
    ) -> i32;
    fn RegSetValueExW(
        key: isize,
        name: *const u16,
        reserved: u32,
        typ: u32,
        data: *const u8,
        len: u32,
    ) -> i32;
    fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    fn RegQueryValueExW(
        key: isize,
        name: *const u16,
        reserved: *mut u32,
        typ: *mut u32,
        data: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_ACCEPTFILES: u32 = 0x0000_0010;
const CS_DBLCLKS: u32 = 0x0008;
const WM_DESTROY: u32 = 0x0002;
const WM_TIMER: u32 = 0x0113;
const WM_NCHITTEST: u32 = 0x0084;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_DROPFILES: u32 = 0x0233;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 1;
const HTTRANSPARENT: LRESULT = -1;
const HTCLIENT: LRESULT = 1;
const GWLP_USERDATA: i32 = -21;
const GWL_EXSTYLE: i32 = -20;
const SW_SHOW: i32 = 5;
const SPI_GETWORKAREA: u32 = 0x0030;
const ULW_ALPHA: u32 = 0x0000_0002;
const AC_SRC_OVER: u8 = 0x00;
const AC_SRC_ALPHA: u8 = 0x01;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const HWND_TOPMOST: HWND = -1;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const MF_CHECKED: u32 = 0x0008;
const MF_GRAYED: u32 = 0x0001;
const MF_POPUP: u32 = 0x0010;
const WM_HOTKEY: u32 = 0x0312;
const WM_CTLCOLORMSGBOX: u32 = 0x0132;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORLISTBOX: u32 = 0x0134;
const WM_CTLCOLORBTN: u32 = 0x0135;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const MOD_ALT: u32 = 0x0001;
const MOD_CONTROL: u32 = 0x0002;
const MOD_NOREPEAT: u32 = 0x4000;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const NIM_ADD: u32 = 0x0000;
const NIM_DELETE: u32 = 0x0002;
const NIF_MESSAGE: u32 = 0x0001;
const NIF_ICON: u32 = 0x0002;
const NIF_TIP: u32 = 0x0004;
const MB_OK: u32 = 0x0000;
const MB_ICONINFORMATION: u32 = 0x0040;
const MB_ICONERROR: u32 = 0x0010;
const OFN_EXPLORER: u32 = 0x0008_0000;
const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
const ERROR_ALREADY_EXISTS: u32 = 183;

const CMD_UPLOAD: usize = 1;
const CMD_DEFAULT: usize = 2;
const CMD_SIZE_S: usize = 10;
const CMD_SIZE_M: usize = 11;
const CMD_SIZE_L: usize = 12;
const CMD_PAUSE: usize = 20;
const CMD_CLICKTHROUGH: usize = 21;
const CMD_EXIT: usize = 30;
const CMD_MODE_FREE: usize = 40;
const CMD_MODE_FOLLOW: usize = 41;
const CMD_MODE_FLEE: usize = 42;
const CMD_MODE_WATCH: usize = 43;
const CMD_IDLE_OFF: usize = 50;
const CMD_IDLE_1: usize = 51;
const CMD_IDLE_2: usize = 52;
const CMD_IDLE_5: usize = 53;
const CMD_AUTOSTART: usize = 60;
const CMD_PHRASES: usize = 61;
const CMD_POMODORO: usize = 62;
const CMD_SPEED_SLOW: usize = 70;
const CMD_SPEED_NORMAL: usize = 71;
const CMD_SPEED_FAST: usize = 72;
const CMD_SIZE_XS: usize = 13;
const CMD_SIZE_XL: usize = 14;
// v1.2: recordatorios, frases editables, avisos y sonidos
const CMD_REM_5: usize = 80;
const CMD_REM_15: usize = 81;
const CMD_REM_30: usize = 82;
const CMD_REM_60: usize = 83;
const CMD_REM_CUSTOM: usize = 84;
const CMD_REM_CANCEL_ALL: usize = 85;
const CMD_REM_CANCEL_BASE: usize = 200; // 200+i cancela el recordatorio i
const CMD_EDIT_PHRASES: usize = 90;
const CMD_RELOAD_PHRASES: usize = 91;
const CMD_OPEN_FOLDER: usize = 92;
const CMD_SOUNDS: usize = 93;
const CMD_NOTE: usize = 95;
const CMD_OPEN_NOTES: usize = 96;
const CMD_LAUNCH_NOTEPAD: usize = 110;
const CMD_LAUNCH_CALC: usize = 111;
const CMD_LAUNCH_EXPLORER: usize = 112;
const CMD_WATER: usize = 113;
const CMD_FOCUS: usize = 120;
const CMD_GAME: usize = 121;
const CMD_STATS: usize = 122;
const CMD_PERCH: usize = 123;
const CMD_ANIM_EXTRA: usize = 124;
const CMD_TYPE_WRITE: usize = 125; // v1.5
const CMD_MOUSE_REACTIONS: usize = 126; // v1.5
const CMD_THEMES: usize = 130; // ventana de estilos/temáticas
const CMD_REDO: usize = 131; // rehacer mascota (asistente)
const CMD_COPY_BASE_PROMPT: usize = 132; // copiar prompt de la plantilla base
const CMD_SEASONAL_TOGGLE: usize = 127; // estilos de temporada (v1.6)
const CMD_SEASONAL_BASE: usize = 500; // 500+i elige a mano el tema i (v1.6)
const CMD_STYLE_BASE: usize = 300; // 300+i elige el estilo guardado i
const CMD_DELETE_STYLE_BASE: usize = 400; // 400+i borra el estilo guardado i (v1.4)
const CMD_STRETCH_OFF: usize = 100;
const CMD_STRETCH_30: usize = 101;
const CMD_STRETCH_45: usize = 102;
const CMD_STRETCH_60: usize = 103;
const CMD_CALL: usize = 140; // llamar junto al cursor (como Ctrl+Alt+R)
const CMD_HIDE: usize = 141; // esconder/mostrar (como Ctrl+Alt+H)
const CMD_UPDATE_CHECK: usize = 142; // buscar/instalar actualización (v1.2.0)
const CMD_UPDATE_AUTO: usize = 143; // revisión automática de actualizaciones
const WM_COMMAND: u32 = 0x0111;
const WM_CLOSE: u32 = 0x0010;
const WM_SETFONT: u32 = 0x0030;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_BORDER: u32 = 0x0080_0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_NUMBER: u32 = 0x2000;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const VK_RETURN: usize = 0x0D;
const GWLP_WNDPROC: i32 = -4;
const EM_SETLIMITTEXT: u32 = 0x00C5;

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn msg_box(hwnd: HWND, text: &str, error: bool) {
    let t = wide(text);
    let c = wide("Virtual Pet - By Rayas");
    unsafe {
        MessageBoxW(
            hwnd,
            t.as_ptr(),
            c.as_ptr(),
            MB_OK
                | if error {
                    MB_ICONERROR
                } else {
                    MB_ICONINFORMATION
                },
        );
    }
}

/// Confirmación Sí/No (borrar un estilo guardado, v1.4).
fn confirm_box(hwnd: HWND, text: &str) -> bool {
    const MB_YESNO: u32 = 0x0004;
    const MB_ICONQUESTION: u32 = 0x0020;
    const IDYES: i32 = 6;
    let t = wide(text);
    let c = wide("Virtual Pet - By Rayas");
    unsafe { MessageBoxW(hwnd, t.as_ptr(), c.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES }
}

// ------------------------------------------------- tema visual (doc 02)
// Paleta crema/mezclilla/ámbar aprobada por Leoneel; las ventanas
// siguen el modo oscuro de Windows con la variante oscura de
// `ui_model::PALETTE_DARK`. Se lee del registro cada vez que se
// abre una ventana, así un cambio de tema se refleja al reabrirla.
fn windows_dark_theme() -> bool {
    unsafe {
        let sub = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let mut key: isize = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut key,
        ) != 0
        {
            return false;
        }
        let name = wide("AppsUseLightTheme");
        let mut data: u32 = 1;
        let mut len: u32 = 4;
        let rc = RegQueryValueExW(
            key,
            name.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut data as *mut u32 as *mut u8,
            &mut len,
        );
        RegCloseKey(key);
        rc == 0 && data == 0
    }
}

fn ui_palette() -> crate::ui_model::Palette {
    crate::ui_model::palette_for(windows_dark_theme())
}

/// Pinceles de la paleta, creados una vez por tema (claro/oscuro).
/// Índice: 0 fondo, 1 superficie, 2 encabezado, 3 acento.
fn ui_brush(slot: usize) -> isize {
    static mut BRUSHES: [[isize; 4]; 2] = [[0; 4]; 2];
    let pal = ui_palette();
    let theme = pal.oscuro as usize;
    unsafe {
        let brushes = &mut *std::ptr::addr_of_mut!(BRUSHES);
        if brushes[theme][0] == 0 {
            brushes[theme] = [
                CreateSolidBrush(pal.fondo.colorref()),
                CreateSolidBrush(pal.superficie.colorref()),
                CreateSolidBrush(pal.acento_oscuro.colorref()),
                CreateSolidBrush(pal.acento.colorref()),
            ];
        }
        brushes[theme][slot.min(3)]
    }
}

/// Pinta un control hijo con la paleta (WM_CTLCOLOR*). Campos y
/// listas van sobre superficie; el resto sobre el fondo de ventana.
fn ctl_color(msg: u32, w: WPARAM) -> Option<LRESULT> {
    let pal = ui_palette();
    let (bg, slot) = match msg {
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => (pal.superficie, 1),
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLORMSGBOX => (pal.fondo, 0),
        _ => return None,
    };
    unsafe {
        SetTextColor(w as HDC, pal.tinta.colorref());
        SetBkColor(w as HDC, bg.colorref());
    }
    Some(ui_brush(slot))
}

/// Fondo de ventana con la paleta (WM_ERASEBKGND).
fn erase_bg(w: WPARAM, hwnd: HWND) -> LRESULT {
    unsafe {
        let mut r = Rect::default();
        GetClientRect(hwnd, &mut r);
        FillRect(w as HDC, &r, ui_brush(0));
    }
    1
}

/// Banda de encabezado mezclilla oscuro con título blanco (doc 02),
/// pintada en WM_PAINT sobre la franja superior de la ventana.
fn paint_header(hwnd: HWND, title: &str, height: i32) {
    paint_header_progress(hwnd, title, height, None);
}

/// Encabezado con progreso del asistente: «Paso X de 5» y segmentos
/// llenos en ámbar, vacíos en borde (doc 02).
fn paint_header_progress(hwnd: HWND, title: &str, height: i32, step: Option<u8>) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: 0,
            erase: 0,
            rc_paint: Rect::default(),
            restore: 0,
            inc_update: 0,
            reserved: [0; 32],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        if hdc != 0 {
            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            FillRect(hdc, &client, ui_brush(0));
            let band = Rect {
                left: 0,
                top: 0,
                right: client.right,
                bottom: height,
            };
            FillRect(hdc, &band, ui_brush(2));
            let pal = ui_palette();
            // Franja ámbar fina bajo el encabezado: acento cálido.
            let stripe = Rect {
                left: 0,
                top: height,
                right: client.right,
                bottom: height + 3,
            };
            let amber = CreateSolidBrush(pal.ambar.colorref());
            FillRect(hdc, &stripe, amber);
            DeleteObject(amber);
            let font = ui_font(20, 600);
            let old = SelectObject(hdc, font);
            SetBkMode(hdc, 1); // TRANSPARENT
            SetTextColor(hdc, crate::ui_model::palette::SUPERFICIE.colorref());
            let t = wide(title);
            let mut r = Rect {
                left: 20,
                top: 0,
                right: client.right - 20,
                bottom: height,
            };
            DrawTextW(hdc, t.as_ptr(), -1, &mut r, 0x0004); // DT_VCENTER
            if let Some(step) = step {
                let label = crate::ui_model::wizard_progress_label(step);
                let lt = wide(&label);
                let mut lr = Rect {
                    left: client.right - 320,
                    top: 4,
                    right: client.right - 20,
                    bottom: 28,
                };
                DrawTextW(hdc, lt.as_ptr(), -1, &mut lr, 0x0002); // DT_RIGHT
                let total = crate::ui_model::WIZARD_TOTAL as i32;
                let seg_w = 52;
                let gap = 6;
                let x0 = client.right - 20 - total * seg_w - (total - 1) * gap;
                for i in 0..total {
                    let filled = i <= step as i32;
                    let brush = CreateSolidBrush(if filled {
                        pal.ambar.colorref()
                    } else {
                        pal.borde.colorref()
                    });
                    let seg = Rect {
                        left: x0 + i * (seg_w + gap),
                        top: height - 16,
                        right: x0 + i * (seg_w + gap) + seg_w,
                        bottom: height - 8,
                    };
                    FillRect(hdc, &seg, brush);
                    DeleteObject(brush);
                }
            }
            SelectObject(hdc, old);
            DeleteObject(font);
        }
        EndPaint(hwnd, &ps);
    }
}

/// Fuente Segoe UI del tamaño/peso del doc 02 (px, 400 o 600).
fn ui_font(px: i32, weight: i32) -> isize {
    let face = wide("Segoe UI");
    unsafe { CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, 0, 0, 0, 4, 0, face.as_ptr()) }
}

/// Aplica Segoe UI 15 a un control hijo recién creado.
fn set_ui_font(hwnd: HWND, px: i32, weight: i32) {
    if hwnd != 0 {
        let font = ui_font(px, weight);
        if font != 0 {
            unsafe { SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1) };
        }
    }
}

// ------------------------------------------------------------ sprite sheet
const COLS: u32 = 8;
// Virtual Pet - By Rayas NO trae ninguna hoja embebida ni mascota
// por defecto: la plantilla base y las temáticas las sube el
// usuario y viven en %APPDATA%\VirtualPetByRayas\.
/// Prefijo reservado en config para una temática elegida a mano:
/// style=temporada:<slug> (slug fijo o personalizado).
const SEASONAL_STYLE_PREFIX: &str = "temporada:";

fn seasonal_style_name(slug: &str) -> String {
    format!("{SEASONAL_STYLE_PREFIX}{slug}")
}
fn seasonal_slug_from_style(style: &str) -> Option<&str> {
    style.strip_prefix(SEASONAL_STYLE_PREFIX)
}

struct Sheet {
    img: RgbaImage,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
    /// true si vino de un WebP animado: se usó el primer cuadro como
    /// hoja 8x8 (la animación de la mascota sale de la hoja, no del
    /// archivo, igual que se decidió con GIF).
    animated_webp: bool,
    /// Último frame útil de la fila caer: el de aterrizaje de pie.
    /// Desde la v1.3.6 es el 7 en cualquier hoja: si la fila cierra
    /// en clavado o de espaldas, los frames finales se componen de
    /// pie en memoria al cargar (normalize_fall_landing).
    fall_last: u32,
    /// true solo en la hoja «anterior» integrada (v1.3.5): su fila
    /// caminar ya trae las patas traseras alternando editadas en la
    /// hoja, así que el balanceo procedural de patas no se aplica
    /// (deformaba). En el original bípedo, la clásica, las
    /// temáticas y estilos del usuario se conserva, reducido y
    /// sincronizado con la marcha.
    walk_edited: bool,
    /// Borde derecho del cuerpo en la fila trepar (fracción de la
    /// celda, 0..1). Al trepar se corre el sprite para que ese borde
    /// quede pegado a la pared de la pantalla sin recortarse: en la
    /// hoja bípedo el cuerpo va en la mitad derecha de la celda y en
    /// hojas centradas flotaría lejos del borde.
    climb_max_x: f32,
}

/// ¿Es un WebP animado? Se revisa el contenedor RIFF: chunk VP8X con
/// el bit de animación (0x02) o un chunk ANIM. Sin decodificar nada.
fn is_animated_webp(bytes: &[u8]) -> bool {
    if bytes.len() < 21 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return false;
    }
    let mut i = 12usize;
    while i + 8 <= bytes.len() {
        let tag = &bytes[i..i + 4];
        let size =
            u32::from_le_bytes([bytes[i + 4], bytes[i + 5], bytes[i + 6], bytes[i + 7]]) as usize;
        if tag == b"ANIM" {
            return true;
        }
        if tag == b"VP8X" && i + 8 < bytes.len() && bytes[i + 8] & 0x02 != 0 {
            return true;
        }
        // chunks alineados a 2 bytes
        i += 8 + size + (size & 1);
    }
    false
}

impl Sheet {
    fn from_bytes(bytes: &[u8]) -> Result<Sheet, String> {
        // PNG y WebP (estático o animado: del animado se toma el
        // primer cuadro). El formato se detecta por contenido, no por
        // la extensión, así un .webp renombrado igual entra.
        let format = image::guess_format(bytes).map_err(|_| {
            "No reconozco ese archivo. Necesito una sprite sheet PNG o \
             WebP de 8 columnas × 8 filas."
                .to_string()
        })?;
        if format != image::ImageFormat::Png && format != image::ImageFormat::WebP {
            return Err("Ese archivo no es PNG ni WebP. Necesito una sprite sheet \
                 PNG o WebP de 8 columnas × 8 filas."
                .into());
        }
        let animated_webp = format == image::ImageFormat::WebP && is_animated_webp(bytes);
        let img = image::load_from_memory_with_format(bytes, format)
            .map_err(|e| format!("No pude leer esa imagen: {e}"))?
            .to_rgba8();
        let mut sheet = Self::from_image(img)?;
        sheet.animated_webp = animated_webp;
        Ok(sheet)
    }

    /// Guarda la hoja ya procesada (fondo quitado, halo limpio) como
    /// PNG. Así un estilo que entró como WebP queda normalizado a PNG
    /// en estilos\ y todo lo demás sigue igual.
    fn save_png(&self, path: &Path) -> std::io::Result<()> {
        use image::ImageEncoder;
        let mut buf: Vec<u8> = Vec::new();
        image::codecs::png::PngEncoder::new(&mut buf)
            .write_image(
                self.img.as_raw(),
                self.img.width(),
                self.img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(std::io::Error::other)?;
        std::fs::write(path, buf)
    }

    fn from_path(path: &Path) -> Result<Sheet, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("No pude abrir el archivo: {e}"))?;
        Self::from_bytes(&bytes)
    }

    fn from_image(mut img: RgbaImage) -> Result<Sheet, String> {
        let (w, h) = img.dimensions();
        // v1.4: validar que sí sea una hoja 8×8 y no una sola imagen
        // (p. ej. el retrato de referencia de Rayas, 1024×984: antes se
        // rechazaba con un mensaje de medidas confuso, y una foto
        // cuadrada se habría rebanado en 64 pedazos sin sentido). Una
        // hoja real trae canaletas casi vacías entre celdas; una sola
        // imagen las cruza con el cuerpo. Se mide antes de quitar el
        // fondo blanco, contando el blanco opaco como fondo.
        if w < COLS * 16 || h < COLS * 16 || !looks_like_sheet(&img) {
            return Err(format!(
                "Esa imagen ({w}×{h}) no parece una sprite sheet 8×8: \
                 parece una sola imagen. Necesito la hoja completa de 8 columnas \
                 × 8 filas (por ejemplo 1024×1024 o 2048×2048), con una \
                 animación por fila: idle, caminar, correr, trepar, caer, \
                 dormir, caja y escribir."
            ));
        }
        // Dimensiones no exactas pero hoja reconocible: normalizar a
        // celdas cuadradas exactas en vez de rechazarla.
        if w % COLS != 0 || h % COLS != 0 || w != h {
            let side = ((w + h) / 2).max(COLS * 16);
            let side = side - side % COLS;
            img = imageops::resize(&img, side, side, imageops::FilterType::Lanczos3);
        }
        let (w, h) = img.dimensions();
        let cell_w = w / COLS;
        let rows = h / cell_w;
        // Si viene sin transparencia (fondo blanco), se lo quitamos solos.
        let opaque = img.pixels().filter(|p| p[3] > 245).count();
        if opaque as f64 > (w as f64 * h as f64) * 0.995 {
            crate::alpha_fix::remove_white_background(&mut img);
        }
        clean_alpha_noise(&mut img, cell_w);
        // v1.6.1/v1.6.2: blancos comidos por procesados viejos
        // (alfa por distancia al blanco) y detalle claro del borde
        // (peluche/humo de las tematicas 1024) se restauran al
        // cargar, para cualquier estilo PNG/WebP o guardado danado.
        crate::alpha_fix::restore_interior_whites(&mut img);
        // Correcciones automáticas para cualquier estilo (v1.3.6):
        // las hojas generadas suelen traer «Z» estáticas pegadas al
        // dormir y cerrar la caída en clavado o de espaldas. Se
        // arregla en memoria al cargar —diálogo, arrastrar o estilo
        // guardado al arrancar— sin tocar el archivo original; como
        // el estilo normalizado se guarda desde esta imagen ya
        // procesada, el arreglo además persiste en estilos\.
        remove_sleep_zs(&mut img, rows, cell_w);
        remove_climb_ladder(&mut img, rows, cell_w);
        let fall_last = normalize_fall_landing(&mut img, rows, cell_w);
        // Borde derecho del cuerpo al trepar (para pegarlo a la pared
        // en el render sin recortarlo).
        let climb_max_x = if rows > 3 && cell_w > 0 {
            let mut mx = 0u32;
            for col in 0..COLS {
                for x in 0..cell_w {
                    let any = (0..cell_w)
                        .any(|y| img.get_pixel(col * cell_w + x, 3 * cell_w + y)[3] > 80);
                    if any && x > mx {
                        mx = x;
                    }
                }
            }
            (mx as f32 + 1.0) / cell_w as f32
        } else {
            0.85
        };
        Ok(Sheet {
            img,
            rows,
            cell_w,
            cell_h: cell_w,
            animated_webp: false,
            fall_last,
            walk_edited: false,
            climb_max_x: climb_max_x.clamp(0.5, 1.0),
        })
    }

    fn frame(&self, row: u32, col: u32, size: u32, flip: bool) -> RgbaImage {
        let row = if row < self.rows { row } else { 0 };
        let col = col % COLS;
        let cell = imageops::crop_imm(
            &self.img,
            col * self.cell_w,
            row * self.cell_h,
            self.cell_w,
            self.cell_h,
        )
        .to_image();
        let cell = if flip {
            imageops::flip_horizontal(&cell)
        } else {
            cell
        };
        let mut out = if cell.width() == size {
            cell
        } else {
            // Escalar en espacio premultiplicado: si no, el RGB de los
            // píxeles transparentes (gris o negro) se mezcla en el borde
            // y deja halo/motitas oscuras sobre fondos oscuros.
            let mut premul = cell.clone();
            for p in premul.pixels_mut() {
                let a = p[3] as u32;
                p[0] = (p[0] as u32 * a / 255) as u8;
                p[1] = (p[1] as u32 * a / 255) as u8;
                p[2] = (p[2] as u32 * a / 255) as u8;
            }
            let mut out = imageops::resize(&premul, size, size, imageops::FilterType::Lanczos3);
            for p in out.pixels_mut() {
                let a = p[3] as u32;
                if a < 16 {
                    // anillo de Lanczos casi transparente: fuera
                    *p = image::Rgba([0, 0, 0, 0]);
                } else {
                    p[0] = ((p[0] as u32 * 255 / a).min(255)) as u8;
                    p[1] = ((p[1] as u32 * 255 / a).min(255)) as u8;
                    p[2] = ((p[2] as u32 * 255 / a).min(255)) as u8;
                }
            }
            out
        };
        // Borde negro ligero (v1.6.1, afinado v1.6.2): separa los
        // blancos del fondo claro sin sobrescribir humo/peluche
        // semitransparente. Aplica a cualquier estilo.
        crate::alpha_fix::add_soft_outline(&mut out);
        out
    }
}

/// ¿La imagen parece una sprite sheet 8×8? Una hoja real trae
/// canaletas casi vacías entre celdas (medido: ≤1% de cobertura en
/// las hojas de Leoneel); una sola imagen —el retrato de referencia,
/// una foto— cruza esos bordes con el cuerpo (13–92%). Se cuentan
/// las 14 canaletas internas y se exige que casi todas estén
/// despejadas. El blanco opaco cuenta como fondo (hojas sin alfa).
fn looks_like_sheet(img: &RgbaImage) -> bool {
    let (w, h) = img.dimensions();
    if w < COLS * 16 || h < COLS * 16 {
        return false;
    }
    let fg = |x: u32, y: u32| -> bool {
        let p = img.get_pixel(x, y);
        p[3] > 80 && !(p[0] > 242 && p[1] > 242 && p[2] > 242)
    };
    let step = (w / 512).max(1);
    let mut clear = 0usize;
    let mut total = 0usize;
    for i in 1..COLS {
        // canaleta vertical
        let bx = i * w / COLS;
        let band = (w / 256).max(2);
        let (mut n, mut t) = (0u32, 0u32);
        for x in bx.saturating_sub(band)..(bx + band).min(w) {
            let mut y = 0;
            while y < h {
                t += 1;
                if fg(x, y) {
                    n += 1;
                }
                y += step;
            }
        }
        total += 1;
        if t > 0 && (n as f64 / t as f64) < 0.08 {
            clear += 1;
        }
        // canaleta horizontal
        let by = i * h / COLS;
        let band = (h / 256).max(2);
        let (mut n, mut t) = (0u32, 0u32);
        for y in by.saturating_sub(band)..(by + band).min(h) {
            let mut x = 0;
            while x < w {
                t += 1;
                if fg(x, y) {
                    n += 1;
                }
                x += step;
            }
        }
        total += 1;
        if t > 0 && (n as f64 / t as f64) < 0.08 {
            clear += 1;
        }
    }
    // Hoja real: 14/14 despejadas. Se toleran 2 sucias (un prop que
    // cruza de celda), pero un retrato apenas despeja 0–2.
    clear + 2 >= total
}

/// Borra la escalera que el generador le inventa a la fila trepar
/// (fila 3) en cualquier hoja: Rayas trepa una superficie invisible.
/// El riel es una banda vertical angosta (≤6% de la celda) que cubre
/// casi todo el alto, separada del cuerpo por columnas casi vacías y
/// repetida en la misma x en casi todos los frames (medido en el
/// «set» de Leoneel: columnas 90–93 de 128, 82% de cobertura). Se
/// borra el riel, los peldaños de la zona intermedia (píxeles no
/// blancos ni azules: la pata y la chamarra se quedan) y los
/// fragmentos sueltos que queden. Conservador: solo actúa si el
/// patrón se repite en al menos 5 de 8 frames; sin escalera (hoja
/// integrada, Año Nuevo) no toca nada. Idempotente.
fn remove_climb_ladder(img: &mut RgbaImage, rows: u32, cell: u32) {
    if rows <= 3 || cell < 32 {
        return;
    }
    let cell = cell as usize;
    // Detectar el riel por frame: banda angosta de columnas con
    // cobertura vertical alta en la mitad derecha de la celda.
    let mut rails: Vec<Option<usize>> = Vec::new();
    for col in 0..COLS as usize {
        let (ox, oy) = (col * cell, 3 * cell);
        let coverage: Vec<usize> = (0..cell)
            .map(|x| {
                (0..cell)
                    .filter(|&y| img.get_pixel((ox + x) as u32, (oy + y) as u32)[3] > 80)
                    .count()
            })
            .collect();
        let cand: Vec<usize> = (cell / 2..cell)
            .filter(|&x| coverage[x] as f64 > cell as f64 * 0.65)
            .collect();
        // Agrupar columnas contiguas; el riel es el grupo angosto
        // más a la derecha (el cuerpo es un grupo ancho).
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for x in cand {
            match groups.last_mut() {
                Some(g) if x - *g.last().unwrap() <= 1 => g.push(x),
                _ => groups.push(vec![x]),
            }
        }
        let max_w = (cell as f64 * 0.06).ceil() as usize;
        // v1.5.1: un riel de escalera de verdad está SEPARADO del
        // cuerpo por columnas casi vacías (solo los peldaños las
        // cruzan) y a su derecha casi no hay nada. Sin esto, en la
        // hoja bípedo el borde de la chamarra (banda angosta y alta
        // en x≈201/256, con el cuerpo continuando hasta 242) se
        // confundía con el riel y el borrado cortaba la mitad
        // frontal del cuerpo al trepar: «se pierde la mitad».
        let rail = groups
            .iter()
            .rev()
            .find(|g| {
                if g.len() > max_w.max(3) {
                    return false;
                }
                let (x0, x1) = (g[0], *g.last().unwrap());
                // A la derecha del riel: solo el propio riel (margen chico).
                let right_content = (x1 + 1..cell)
                    .filter(|&x| coverage[x] as f64 > cell as f64 * 0.04)
                    .count();
                if right_content > (cell as f64 * 0.05).ceil() as usize {
                    return false;
                }
                // A la izquierda: hueco casi vacío antes del cuerpo.
                let gap_w = (cell as f64 * 0.05).ceil() as usize;
                if x0 < gap_w + cell / 4 {
                    return false;
                }
                let gap_cols = (x0 - gap_w..x0)
                    .filter(|&x| coverage[x] as f64 <= cell as f64 * 0.45)
                    .count();
                gap_cols * 4 >= gap_w * 3
            })
            .map(|g| g[0]);
        rails.push(rail);
    }
    let found: Vec<usize> = rails.iter().flatten().copied().collect();
    if found.len() < 5 {
        return;
    }
    // La x del riel debe ser consistente entre frames (±3% celda).
    let mut sorted = found.clone();
    sorted.sort_unstable();
    let median = sorted[sorted.len() / 2];
    let tol = (cell as f64 * 0.03).ceil() as usize;
    if found.iter().filter(|&&x| x.abs_diff(median) <= tol).count() < 5 {
        return;
    }
    for (col, rail) in rails.iter().enumerate() {
        let Some(x0) = *rail else { continue };
        if x0.abs_diff(median) > tol {
            continue;
        }
        let (ox, oy) = (col * cell, 3 * cell);
        let gap = (cell as f64 * 0.06).ceil() as usize;
        for y in 0..cell {
            for x in x0.saturating_sub(gap)..cell {
                let p = *img.get_pixel((ox + x) as u32, (oy + y) as u32);
                if p[3] == 0 {
                    continue;
                }
                let erase = if x + 1 >= x0 {
                    true // riel y todo a su derecha
                } else {
                    // zona de peldaños: fuera lo oscuro/gris, se quedan
                    // la pata blanca y la chamarra azul
                    let near_white = p[0] > 215 && p[1] > 205 && p[2] > 190;
                    let blue = p[2] as i32 > p[0] as i32 + 25;
                    !near_white && !blue
                };
                if erase {
                    img.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([0, 0, 0, 0]));
                }
            }
        }
        // Fragmentos sueltos que queden a la derecha (punta de pata
        // cortada, restos de peldaño): componentes chicos desconectados.
        let mut label = vec![false; cell * cell];
        let mut stack: Vec<usize> = Vec::new();
        for start in 0..cell * cell {
            let (sx, sy) = (start % cell, start / cell);
            if label[start] || img.get_pixel((ox + sx) as u32, (oy + sy) as u32)[3] <= 40 {
                continue;
            }
            let mut pts = Vec::new();
            label[start] = true;
            stack.push(start);
            while let Some(i) = stack.pop() {
                pts.push(i);
                let (x, y) = (i % cell, i / cell);
                for (nx, ny) in [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ] {
                    if nx < cell
                        && ny < cell
                        && !label[ny * cell + nx]
                        && img.get_pixel((ox + nx) as u32, (oy + ny) as u32)[3] > 40
                    {
                        label[ny * cell + nx] = true;
                        stack.push(ny * cell + nx);
                    }
                }
            }
            let min_x = pts.iter().map(|i| i % cell).min().unwrap_or(0);
            if pts.len() < cell * cell / 40 && min_x + gap + cell / 8 > x0 {
                for i in pts {
                    img.put_pixel(
                        (ox + i % cell) as u32,
                        (oy + i / cell) as u32,
                        image::Rgba([0, 0, 0, 0]),
                    );
                }
            }
        }
    }
}

/// Detecta hasta qué frame de la fila caer (fila 4) la pose sigue
/// erguida. En clavado cabeza abajo los lentes (el bloque oscuro más
/// grande de Rayas) quedan por DEBAJO del centroide del cuerpo; en
/// las poses de susto/voltereta/recuperación quedan arriba. Si los
/// frames finales vienen en clavado, la secuencia de caída se corta
/// en la última pose de pie en vez de aterrizar de cabeza. Sin
/// bloque oscuro claro (otro personaje) se respeta la fila completa.
fn detect_fall_last(img: &RgbaImage, rows: u32, cell: u32) -> u32 {
    if rows <= 4 || cell == 0 {
        return COLS - 1;
    }
    let head_down = |col: u32| -> bool {
        let (mut n, mut sy) = (0f64, 0f64);
        let (mut dn, mut dsy) = (0f64, 0f64);
        for y in 0..cell {
            for x in 0..cell {
                let p = img.get_pixel(col * cell + x, 4 * cell + y);
                if p[3] > 80 {
                    n += 1.0;
                    sy += y as f64;
                    if p[0].max(p[1]).max(p[2]) < 48 {
                        dn += 1.0;
                        dsy += y as f64;
                    }
                }
            }
        }
        // Sin cuerpo o sin bloque oscuro suficiente: no juzgar.
        if n < 100.0 || dn < (cell as f64 * cell as f64) * 0.004 {
            return false;
        }
        dsy / dn > sy / n + cell as f64 * 0.006
    };
    // Primer frame desde el que todos los restantes van de cabeza.
    for col in 2..COLS {
        if (col..COLS).all(|c| head_down(c)) {
            return col - 1;
        }
    }
    COLS - 1
}

/// Borra las «Z» estáticas pegadas en la fila dormir (fila 5) de
/// cualquier hoja: se duplicaban con las «Z» flotantes animadas del
/// programa. Solo se quitan componentes DESCONECTADOS del cuerpo, en
/// la zona superior de la celda (encima de la cabeza), chicos, de
/// color claro o gris-azulado y con forma de trazo —el perfil de una
/// «Z» dibujada—. Orejas y lentes van pegados al cuerpo (componente
/// grande) o son oscuros/rosas, así que no se tocan. Conservador:
/// solo actúa si el patrón se repite en al menos 2 frames; si no hay
/// nada claro, no toca nada. Idempotente: sobre la hoja integrada
/// (ya sin Z) no hace nada.
fn remove_sleep_zs(img: &mut RgbaImage, rows: u32, cell: u32) {
    if rows <= 5 || cell == 0 {
        return;
    }
    let cell = cell as usize;
    let cell_area = (cell * cell) as f64;
    // Candidatos por frame: (columna, píxeles locales, componente del cuerpo)
    let mut frames: Vec<(usize, Vec<Vec<usize>>, Vec<bool>)> = Vec::new();
    let mut frames_with_z = 0usize;
    for col in 0..COLS as usize {
        let (ox, oy) = (col * cell, 5 * cell);
        // Componentes conexos (8 direcciones) de píxeles visibles.
        let mut label = vec![u32::MAX; cell * cell];
        let mut comps: Vec<Vec<usize>> = Vec::new();
        let mut stack: Vec<usize> = Vec::new();
        for start in 0..cell * cell {
            let (sx, sy) = (start % cell, start / cell);
            if img.get_pixel((ox + sx) as u32, (oy + sy) as u32)[3] <= 20
                || label[start] != u32::MAX
            {
                continue;
            }
            let id = comps.len() as u32;
            let mut pts = Vec::new();
            label[start] = id;
            stack.push(start);
            while let Some(i) = stack.pop() {
                pts.push(i);
                let (x, y) = (i % cell, i / cell);
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= cell as i32 || ny >= cell as i32 {
                            continue;
                        }
                        let ni = ny as usize * cell + nx as usize;
                        if label[ni] == u32::MAX
                            && img.get_pixel((ox + nx as usize) as u32, (oy + ny as usize) as u32)
                                [3]
                                > 20
                        {
                            label[ni] = id;
                            stack.push(ni);
                        }
                    }
                }
            }
            comps.push(pts);
        }
        if comps.is_empty() {
            continue;
        }
        // El cuerpo es el componente más grande; su borde superior
        // marca la zona donde flotan las Z.
        let body = comps
            .iter()
            .enumerate()
            .max_by_key(|(_, pts)| pts.len())
            .map(|(i, _)| i)
            .unwrap();
        let body_top = comps[body].iter().map(|&i| i / cell).min().unwrap_or(cell) as f64;
        let mut body_mask = vec![false; cell * cell];
        for &i in &comps[body] {
            body_mask[i] = true;
        }
        let mut candidates: Vec<Vec<usize>> = Vec::new();
        for (id, pts) in comps.iter().enumerate() {
            if id == body {
                continue;
            }
            let area = pts.len() as f64;
            if !(0.0004..=0.025).contains(&(area / cell_area)) {
                continue;
            }
            let (mut min_x, mut min_y) = (cell, cell);
            let (mut max_x, mut max_y) = (0usize, 0usize);
            let (mut sr, mut sg, mut sb, mut sn) = (0f64, 0f64, 0f64, 0f64);
            for &i in pts {
                let (x, y) = (i % cell, i / cell);
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                let p = img.get_pixel((ox + x) as u32, (oy + y) as u32);
                if p[3] > 100 {
                    sr += p[0] as f64;
                    sg += p[1] as f64;
                    sb += p[2] as f64;
                    sn += 1.0;
                }
            }
            if sn == 0.0 {
                continue;
            }
            let (bw, bh) = ((max_x - min_x + 1) as f64, (max_y - min_y + 1) as f64);
            let c = cell as f64;
            // Zona Z: encima de la cabeza, sin bajar mucho más que el
            // borde superior del cuerpo, y sin tocar los lados de la
            // celda (eso sería sangrado del frame vecino).
            if min_y as f64 > body_top - 0.015 * c
                || max_y as f64 > body_top + 0.10 * c
                || min_x == 0
                || max_x >= cell - 1
            {
                continue;
            }
            // Tamaño y forma de trazo de letra.
            if !(0.025..=0.22).contains(&(bw / c))
                || !(0.025..=0.22).contains(&(bh / c))
                || !(0.45..=2.2).contains(&(bw / bh))
                || !(0.18..=0.75).contains(&(area / (bw * bh)))
            {
                continue;
            }
            // Color claro o gris-azulado, poco saturado, nada rosa
            // (oreja) ni oscuro (lentes/contorno).
            let (mr, mg, mb) = (sr / sn, sg / sn, sb / sn);
            let lum = (mr + mg + mb) / 3.0;
            let sat = mr.max(mg).max(mb) - mr.min(mg).min(mb);
            let pink = mr > mb + 25.0 && mr > mg + 15.0;
            if pink || sat > 60.0 || (lum < 115.0 && mb < mr + 8.0) {
                continue;
            }
            candidates.push(pts.clone());
        }
        if !candidates.is_empty() {
            frames_with_z += 1;
        }
        frames.push((col, candidates, body_mask));
    }
    // Solo si el patrón se repite: una mancha suelta en un frame no
    // basta para borrar nada.
    if frames_with_z < 2 {
        return;
    }
    let radius = (cell / 128).clamp(1, 3) as i32;
    for (col, candidates, body_mask) in frames {
        if candidates.is_empty() {
            continue;
        }
        let (ox, oy) = (col * cell, 5 * cell);
        let mut clear = vec![false; cell * cell];
        for pts in &candidates {
            for &i in pts {
                let (x, y) = ((i % cell) as i32, (i / cell) as i32);
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0 && ny >= 0 && nx < cell as i32 && ny < cell as i32 {
                            clear[ny as usize * cell + nx as usize] = true;
                        }
                    }
                }
            }
        }
        for (i, &do_clear) in clear.iter().enumerate() {
            // La dilatación mata el fleco de la Z sin comerse el cuerpo.
            if do_clear && !body_mask[i] {
                img.get_pixel_mut((ox + i % cell) as u32, (oy + i / cell) as u32)[3] = 0;
            }
        }
    }
}

/// ¿El último frame de la fila caer ya es un aterrizaje erguido?
/// Lo es si su silueta se parece a la pose idle sentada (la hoja
/// integrada cierra así) o si el bloque oscuro de los lentes queda
/// claramente en la parte alta del cuerpo (cabeza arriba, patas
/// abajo). Terminar de espaldas o en clavado no cumple ninguna.
fn fall_ends_upright(img: &RgbaImage, cell: u32) -> bool {
    let (mut inter, mut union) = (0usize, 0usize);
    let (mut min_y, mut max_y) = (cell, 0u32);
    let (mut dn, mut dsy) = (0f64, 0f64);
    for y in 0..cell {
        for x in 0..cell {
            let idle = img.get_pixel(x, y)[3] > 80;
            let p = img.get_pixel(7 * cell + x, 4 * cell + y);
            let fall = p[3] > 80;
            if idle && fall {
                inter += 1;
            }
            if idle || fall {
                union += 1;
            }
            if fall {
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                if p[0].max(p[1]).max(p[2]) < 48 {
                    dn += 1.0;
                    dsy += y as f64;
                }
            }
        }
    }
    if union == 0 || max_y <= min_y {
        return false;
    }
    if inter as f64 / union as f64 >= 0.65 {
        return true;
    }
    dn >= (cell as f64 * cell as f64) * 0.004
        && (dsy / dn - min_y as f64) / (max_y - min_y) as f64 <= 0.42
}

/// Garantiza que la caída cierre de pie en cualquier hoja: si la
/// fila caer termina en clavado cabeza abajo o de espaldas (lo
/// típico en hojas generadas), los frames finales se componen en
/// memoria desde la pose idle erguida —estirado inclinado → de pie
/// → crouch de aterrizaje, anclado a la base— igual que se editó a
/// mano la hoja integrada en la v1.3.5. Si la hoja ya cierra
/// erguida, no se toca. Devuelve el último frame útil (7 tras
/// normalizar, para que la secuencia mapeada al impacto recorra
/// susto → recuperación → aterrizaje completo).
/// Parecido (IoU de silueta) de un frame de caer con el idle sentado.
fn idle_similarity(img: &RgbaImage, cell: u32, col: u32) -> f64 {
    let (mut inter, mut union) = (0usize, 0usize);
    for y in 0..cell {
        for x in 0..cell {
            let idle = img.get_pixel(x, y)[3] > 80;
            let fall = img.get_pixel(col * cell + x, 4 * cell + y)[3] > 80;
            if idle && fall {
                inter += 1;
            }
            if idle || fall {
                union += 1;
            }
        }
    }
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
    }
}

/// Celda de la fila caer con la pose más de pie (alta, cabeza
/// arriba, distinta del idle sentado) para componer el aterrizaje.
fn standing_fall_source(img: &RgbaImage, cell: u32) -> Option<(u32, u32)> {
    let mut best: Option<(f64, u32)> = None;
    // Zona de recuperación de la secuencia (susto -> voltereta ->
    // recuperación -> aterrizaje): ahí vive la pose de pie.
    for col in 3..=6 {
        let (mut min_y, mut max_y, mut n) = (cell, 0u32, 0usize);
        let (mut dn, mut dsy) = (0f64, 0f64);
        for y in 0..cell {
            for x in 0..cell {
                let p = img.get_pixel(col * cell + x, 4 * cell + y);
                if p[3] > 80 {
                    n += 1;
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                    if p[0].max(p[1]).max(p[2]) < 48 {
                        dn += 1.0;
                        dsy += y as f64;
                    }
                }
            }
        }
        if n < (cell as usize * cell as usize) / 50 || max_y <= min_y {
            continue;
        }
        let height = (max_y - min_y) as f64 / cell as f64;
        let head_high = dn > 0.0 && (dsy / dn - min_y as f64) / (max_y - min_y) as f64 <= 0.42;
        if !head_high {
            continue;
        }
        // Alta y poco parecida al idle sentado. (Excluir por
        // parecido a secas dejaba fuera todas: es el mismo gato.)
        let score = height - idle_similarity(img, cell, col);
        if best.map_or(true, |(b, _)| score > b) {
            best = Some((score, col));
        }
    }
    best.map(|(_, col)| (col * cell, 4 * cell))
}

fn normalize_fall_landing(img: &mut RgbaImage, rows: u32, cell: u32) -> u32 {
    if rows <= 4 || cell == 0 {
        return COLS - 1;
    }
    let detected = detect_fall_last(img, rows, cell);
    // v1.5: si el aterrizaje es la pose idle SENTADA (la hoja
    // integrada cerraba así y los estilos compuestos desde idle
    // también), en el aire y en el rebote se leía «sentado
    // flotando». Se recompone desde la pose de pie de la propia
    // fila caer; sentado solo cuando de verdad está sentado.
    let sitting_landing = idle_similarity(img, cell, 7) >= 0.5;
    if detected == COLS - 1 && fall_ends_upright(img, cell) && !sitting_landing {
        return COLS - 1;
    }
    // Desde dónde componer: tras la última pose erguida si hubo
    // clavado; si no, solo los dos frames finales.
    let start = if sitting_landing {
        5
    } else if detected < COLS - 1 {
        detected + 1
    } else {
        6
    };
    // Fuente: la pose más alta y menos parecida al idle sentado
    // dentro de la fila caer (de pie, brazos abiertos); si no hay,
    // el idle como último recurso. Premultiplicada, sin halo.
    let (src_x, src_y) = standing_fall_source(img, cell).unwrap_or((0, 0));
    let mut src = imageops::crop_imm(img, src_x, src_y, cell, cell).to_image();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (cell, cell, 0u32, 0u32);
    for y in 0..cell {
        for x in 0..cell {
            if src.get_pixel(x, y)[3] > 80 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if max_x <= min_x || max_y <= min_y {
        return detected; // sin idle útil: se queda el corte de clavado
    }
    for p in src.pixels_mut() {
        let a = p[3] as u32;
        p[0] = (p[0] as u32 * a / 255) as u8;
        p[1] = (p[1] as u32 * a / 255) as u8;
        p[2] = (p[2] as u32 * a / 255) as u8;
    }
    let anchor_x = (min_x + max_x) as f32 / 2.0;
    let anchor_y = max_y as f32;
    let sample = |fx: f32, fy: f32, ch: usize| -> f32 {
        let x0 = fx.floor() as i32;
        let y0 = fy.floor() as i32;
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let mut acc = 0.0f32;
        for (ox, oy, wgt) in [
            (0, 0, (1.0 - tx) * (1.0 - ty)),
            (1, 0, tx * (1.0 - ty)),
            (0, 1, (1.0 - tx) * ty),
            (1, 1, tx * ty),
        ] {
            let (px, py) = (x0 + ox, y0 + oy);
            if px >= 0 && py >= 0 && px < cell as i32 && py < cell as i32 {
                acc += src.get_pixel(px as u32, py as u32)[ch] as f32 * wgt;
            }
        }
        acc
    };
    for col in start..COLS {
        // Progreso del tramo compuesto: 0<...<=1 en el frame final.
        let p = (col - start + 1) as f32 / (COLS - start) as f32;
        let angle = 0.10 * (1.0 - p);
        let sx = 0.94 + 0.10 * p; // termina en crouch, un poco ancho
        let sy = 1.08 - 0.14 * p; // estirado al bajar, aplastado al posar
        let lift = (1.0 - p) * cell as f32 * 0.06;
        let (sin_a, cos_a) = angle.sin_cos();
        for y in 0..cell {
            for x in 0..cell {
                let dx = x as f32 + 0.5 - anchor_x;
                let dy = y as f32 + 0.5 - (anchor_y - lift);
                let rx = dx * cos_a + dy * sin_a;
                let ry = -dx * sin_a + dy * cos_a;
                let fx = anchor_x + rx / sx - 0.5;
                let fy = anchor_y + ry / sy - 0.5;
                let a = sample(fx, fy, 3);
                let dst = img.get_pixel_mut(col * cell + x, 4 * cell + y);
                if a < 16.0 {
                    *dst = image::Rgba([0, 0, 0, 0]);
                } else {
                    let un = |ch: usize| ((sample(fx, fy, ch) * 255.0 / a).min(255.0)) as u8;
                    *dst = image::Rgba([un(0), un(1), un(2), a as u8]);
                }
            }
        }
    }
    COLS - 1
}

/// Limpia las «motitas»: las hojas generadas/escaladas traen un halo de
/// píxeles casi transparentes (alfa 1-15) y motas semitransparentes
/// sueltas alrededor del personaje. Con alfa por píxel correcto casi no
/// se ven, pero sobre fondo oscuro ensucian el contorno y en algunos
/// compositores salen como motas negras. Se quita:
///  - todo píxel con alfa < 20 (halo invisible),
///  - motas sueltas chicas sin núcleo opaco (componentes pequeños),
///  - la franja semitransparente lejos (>2px) del núcleo opaco de un
///    componente que sí tiene núcleo (el antialias del borde, pegado al
///    contorno, se conserva; partes grandes semitransparentes sin núcleo,
///    como una sombra suave, también se conservan).
fn clean_alpha_noise(img: &mut RgbaImage, cell_w: u32) {
    let (w, h) = img.dimensions();
    let (w, h) = (w as usize, h as usize);
    // 1) halo casi transparente
    for p in img.pixels_mut() {
        if p[3] < 20 {
            p[3] = 0;
        }
    }
    // 2) componentes conexos (8 direcciones) de píxeles con alfa >= 20
    let alpha: Vec<u8> = img.pixels().map(|p| p[3]).collect();
    let mut label = vec![u32::MAX; w * h];
    let mut comps: Vec<(usize, bool, usize)> = Vec::new(); // (área, núcleo, claros)
    let mut stack: Vec<usize> = Vec::new();
    for start in 0..w * h {
        if alpha[start] < 20 || label[start] != u32::MAX {
            continue;
        }
        let id = comps.len() as u32;
        let mut area = 0usize;
        let mut has_core = false;
        let mut light = 0usize;
        label[start] = id;
        stack.push(start);
        while let Some(i) = stack.pop() {
            area += 1;
            if alpha[i] >= 210 {
                has_core = true;
            }
            let px = img.get_pixel((i % w) as u32, (i / w) as u32);
            if px[0].min(px[1]).min(px[2]) > 200 {
                light += 1;
            }
            let (x, y) = (i % w, i / w);
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let ni = ny as usize * w + nx as usize;
                    if alpha[ni] >= 20 && label[ni] == u32::MAX {
                        label[ni] = id;
                        stack.push(ni);
                    }
                }
            }
        }
        comps.push((area, has_core, light));
    }
    // Mota suelta: componente chico sin núcleo opaco. El umbral escala
    // con la celda (en la hoja 2048, celda 256: ~65 px).
    let min_area = ((cell_w as usize * cell_w as usize) / 1000).max(16);
    // 3) cercanía al núcleo opaco (dilatación 2px) para conservar el
    // antialias pegado al contorno.
    let mut near_core = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            if alpha[y * w + x] >= 210 {
                for dy in -2i32..=2 {
                    for dx in -2i32..=2 {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                            near_core[ny as usize * w + nx as usize] = true;
                        }
                    }
                }
            }
        }
    }
    for (i, p) in img.pixels_mut().enumerate() {
        if p[3] == 0 {
            continue;
        }
        let (area, has_core, light) = comps[label[i] as usize];
        // Detalle blanco chico (brillo de ojo, estrella, diente) no es
        // motita: si casi todo el componente es claro, se conserva.
        let speck = !has_core && area < min_area && light * 5 < area * 3;
        // v1.6.2: la franja lejana solo se borra si es halo oscuro.
        // Si es clara es detalle (humo, pompon, orilla de peluche):
        // en Navidad v1.6.1 esto borraba 480 px, 469 claros, justo
        // las puntas del humo y del peluche que Leoneel veia perdidas.
        let far_fringe = has_core && p[3] < 210 && !near_core[i] && p[0].min(p[1]).min(p[2]) <= 185;
        if speck || far_fringe {
            p[3] = 0;
        }
    }
}

// ------------------------------------------------------------------- estado
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle,
    Walk,
    Run,
    Climb,
    Fall,
    Sleep,
    Box,
    Write,
    Drag,
}

impl State {
    fn row(self) -> u32 {
        match self {
            State::Idle => 0,
            State::Walk => 1,
            State::Run => 2,
            State::Climb => 3,
            State::Fall | State::Drag => 4,
            State::Sleep => 5,
            State::Box => 6,
            State::Write => 7,
        }
    }
    fn frame_ms(self) -> u128 {
        match self {
            State::Idle => 380,
            State::Walk => 115,
            State::Run => 80,
            State::Climb => 150,
            State::Fall | State::Drag => 110,
            State::Sleep => 560,
            State::Box => 260,
            State::Write => 240,
        }
    }
    fn flip_mirror(self, facing_right: bool, mirror_idle: bool) -> bool {
        // Las filas de caminar/correr/trepar miran a la derecha; en modo
        // «mirar el cursor» también espejamos el idle para que voltee.
        (matches!(self, State::Walk | State::Run | State::Climb)
            || (mirror_idle && self == State::Idle))
            && !facing_right
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MouseMode {
    Free,
    Follow,
    Flee,
    Watch,
}
impl MouseMode {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Follow,
            2 => Self::Flee,
            3 => Self::Watch,
            _ => Self::Free,
        }
    }
    fn to_u8(self) -> u8 {
        match self {
            Self::Free => 0,
            Self::Follow => 1,
            Self::Flee => 2,
            Self::Watch => 3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pomodoro {
    Off,
    Work,
    Break,
}

const BOX_SEQUENCE: [u32; 12] = [1, 2, 3, 4, 5, 6, 6, 5, 4, 3, 2, 1];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() % 10_000) as f32 / 10_000.0 * (hi - lo)
    }
    fn pick(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

struct Config {
    size: i32,
    click_through: bool,
    custom: bool,
    mouse_mode: MouseMode,
    idle_sleep_secs: u32,
    autostart: bool,
    phrases: bool,
    sounds: bool,
    water_day: String,
    water_count: u32,
    style: String,
    stats_day: String,
    stats_secs: u64,
    game_best: u32,
    perch_enabled: bool,
    anim_extra: bool,
    type_write: bool,
    mouse_reactions: bool,
    stretch_mins: u32,
    speed_pct: i32,
    /// Estilos de temporada automáticos (v1.6), activados por defecto.
    seasonal: bool,
    /// Revisión automática de actualizaciones (v1.2.0), activada por defecto.
    auto_update: bool,
    pos_x: Option<f32>,
    pos_y: Option<f32>,
}

fn app_dir() -> PathBuf {
    // Carpeta propia, separada de la del Rayas original
    // (%APPDATA%\RayasDesktopPet\ no se toca).
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("VirtualPetByRayas")
}
/// Plantilla base que subió el usuario en el asistente.
fn base_sheet_path() -> PathBuf {
    app_dir().join("plantilla-base.png")
}
fn custom_sheet_path() -> PathBuf {
    base_sheet_path()
}

/// Carpeta de datos lista para escribir. Si no se puede, aviso
/// claro y amable una sola vez (decisión de Leoneel, doc 05): el
/// programa sigue, pero nada se guardará hasta arreglarlo.
fn ensure_app_dir_writable() -> bool {
    static mut WARNED: bool = false;
    let dir = app_dir();
    let ok = std::fs::create_dir_all(&dir).is_ok() && {
        let probe = dir.join(".escritura.tmp");
        let wrote = std::fs::write(&probe, b"ok").is_ok();
        if wrote {
            let _ = std::fs::remove_file(&probe);
        }
        wrote
    };
    if !ok {
        unsafe {
            if !WARNED {
                WARNED = true;
                msg_box(
                    0,
                    &format!(
                        "No pude guardar en tu carpeta de datos:\n{}\n\nTu mascota puede seguir, pero sus datos no se guardarán. Revisa que la carpeta exista y que tu usuario tenga permiso de escritura, y vuelve a abrir el programa.",
                        dir.display()
                    ),
                    true,
                );
            }
        }
    }
    ok
}

fn perfil_path() -> PathBuf {
    app_dir().join("perfil.txt")
}
fn prompt_path() -> PathBuf {
    app_dir().join("prompt.txt")
}
fn tematicas_dir() -> PathBuf {
    app_dir().join("tematicas")
}
fn theme_sheet_path(slug: &str) -> PathBuf {
    tematicas_dir().join(format!("{slug}.png"))
}
fn custom_themes_path() -> PathBuf {
    app_dir().join("tematicas-personalizadas.txt")
}

fn escape_field(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "")
        .replace('\t', " ")
}
fn unescape_field(v: &str) -> String {
    let mut out = String::new();
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Perfil del asistente (usuario, mascota, descripción). Se guarda
/// en cuanto se captura cada paso: si el programa se cierra sin
/// plantilla, al volver retoma donde quedó.
fn load_profile() -> crate::prompt::Profile {
    let mut prof = crate::prompt::Profile::default();
    if let Ok(text) = std::fs::read_to_string(perfil_path()) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "usuario" => prof.user_name = unescape_field(v.trim()),
                    "mascota" => prof.pet_name = unescape_field(v.trim()),
                    "descripcion" => prof.description = unescape_field(v.trim()),
                    _ => {}
                }
            }
        }
    }
    prof
}

fn save_profile(prof: &crate::prompt::Profile) {
    let _ = std::fs::create_dir_all(app_dir());
    let text = format!(
        "usuario={}\nmascota={}\ndescripcion={}\n",
        escape_field(prof.user_name.trim()),
        escape_field(prof.pet_name.trim()),
        escape_field(prof.description.trim())
    );
    let _ = std::fs::write(perfil_path(), text);
    // El prompt base queda siempre a la mano junto a la config.
    if prof.is_complete() {
        let _ = std::fs::write(prompt_path(), crate::prompt::base_prompt(prof));
    }
}

fn load_custom_themes() -> Vec<crate::seasonal::CustomTheme> {
    let mut out = Vec::new();
    if let Ok(text) = std::fs::read_to_string(custom_themes_path()) {
        for line in text.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 5 {
                if let (Ok(month), Ok(day)) = (parts[2].parse::<u32>(), parts[3].parse::<u32>()) {
                    if (1..=12).contains(&month) && (1..=31).contains(&day) {
                        out.push(crate::seasonal::CustomTheme {
                            slug: parts[0].to_string(),
                            name: unescape_field(parts[1]),
                            month,
                            day,
                            extra: unescape_field(parts[4]),
                        });
                    }
                }
            }
        }
    }
    out
}

fn save_custom_themes(themes: &[crate::seasonal::CustomTheme]) {
    let _ = std::fs::create_dir_all(app_dir());
    let mut text = String::new();
    for t in themes {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            t.slug,
            escape_field(&t.name),
            t.month,
            t.day,
            escape_field(&t.extra)
        ));
    }
    let _ = std::fs::write(custom_themes_path(), text);
}

/// Slug seguro para archivo a partir del nombre de una temática.
fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let c = match c {
            'á' | 'Á' => 'a',
            'é' | 'É' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'Ó' => 'o',
            'ú' | 'Ú' | 'ü' | 'Ü' => 'u',
            'ñ' | 'Ñ' => 'n',
            other => other,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').chars().take(40).collect::<String>();
    if out.is_empty() {
        "tematica".to_string()
    } else {
        out
    }
}
fn config_path() -> PathBuf {
    app_dir().join("config.txt")
}

fn load_config() -> Config {
    let mut cfg = Config {
        size: 192,
        click_through: false,
        custom: false,
        mouse_mode: MouseMode::Free,
        idle_sleep_secs: 60,
        autostart: false,
        phrases: true,
        sounds: true,
        water_day: String::new(),
        water_count: 0,
        style: String::new(),
        stats_day: String::new(),
        stats_secs: 0,
        game_best: 0,
        perch_enabled: true,
        anim_extra: true,
        type_write: true,
        mouse_reactions: true,
        stretch_mins: 45,
        speed_pct: 100,
        seasonal: true,
        auto_update: true,
        pos_x: None,
        pos_y: None,
    };
    if let Ok(text) = std::fs::read_to_string(config_path()) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match (k.trim(), v.trim()) {
                    ("size", v) => {
                        if let Ok(n) = v.parse::<i32>() {
                            cfg.size = n.clamp(96, 384);
                        }
                    }
                    ("click_through", "1") => cfg.click_through = true,
                    ("custom", "1") => cfg.custom = true,
                    ("mouse_mode", v) => {
                        cfg.mouse_mode = MouseMode::from_u8(v.parse().unwrap_or(0))
                    }
                    ("idle_sleep_secs", v) => cfg.idle_sleep_secs = v.parse().unwrap_or(60),
                    ("autostart", "1") => cfg.autostart = true,
                    ("phrases", "0") => cfg.phrases = false,
                    ("sounds", "0") => cfg.sounds = false,
                    ("water_day", v) => cfg.water_day = v.to_string(),
                    ("water_count", v) => cfg.water_count = v.parse().unwrap_or(0),
                    ("style", v) => cfg.style = v.to_string(),
                    ("stats_day", v) => cfg.stats_day = v.to_string(),
                    ("stats_secs", v) => cfg.stats_secs = v.parse().unwrap_or(0),
                    ("game_best", v) => cfg.game_best = v.parse().unwrap_or(0),
                    ("perch_enabled", "0") => cfg.perch_enabled = false,
                    ("anim_extra", "0") => cfg.anim_extra = false,
                    ("type_write", "0") => cfg.type_write = false,
                    ("mouse_reactions", "0") => cfg.mouse_reactions = false,
                    ("stretch_mins", v) => {
                        cfg.stretch_mins = v.parse::<u32>().unwrap_or(45).min(480)
                    }
                    ("speed_pct", v) => {
                        cfg.speed_pct = v.parse::<i32>().unwrap_or(100).clamp(40, 220)
                    }
                    ("seasonal", "0") => cfg.seasonal = false,
                    ("auto_update", "0") => cfg.auto_update = false,
                    ("pos_x", v) => cfg.pos_x = v.parse().ok(),
                    ("pos_y", v) => cfg.pos_y = v.parse().ok(),
                    _ => {}
                }
            }
        }
    }
    cfg
}

fn save_config(cfg: &Config) {
    let _ = std::fs::create_dir_all(app_dir());
    let mut text = format!(
        "size={}\nclick_through={}\ncustom={}\nmouse_mode={}\nidle_sleep_secs={}\nautostart={}\nphrases={}\nsounds={}\nwater_day={}\nwater_count={}\nstyle={}\nstats_day={}\nstats_secs={}\ngame_best={}\nperch_enabled={}\nanim_extra={}\ntype_write={}\nmouse_reactions={}\nstretch_mins={}\nspeed_pct={}\nseasonal={}\nauto_update={}\n",
        cfg.size,
        cfg.click_through as u8,
        cfg.custom as u8,
        cfg.mouse_mode.to_u8(),
        cfg.idle_sleep_secs,
        cfg.autostart as u8,
        cfg.phrases as u8,
        cfg.sounds as u8,
        cfg.water_day,
        cfg.water_count,
        cfg.style,
        cfg.stats_day,
        cfg.stats_secs,
        cfg.game_best,
        cfg.perch_enabled as u8,
        cfg.anim_extra as u8,
        cfg.type_write as u8,
        cfg.mouse_reactions as u8,
        cfg.stretch_mins,
        cfg.speed_pct,
        cfg.seasonal as u8,
        cfg.auto_update as u8
    );
    if let (Some(x), Some(y)) = (cfg.pos_x, cfg.pos_y) {
        text.push_str(&format!("pos_x={x:.0}\npos_y={y:.0}\n"));
    }
    let _ = std::fs::write(config_path(), text);
}

// ---------------------------------------------------------- autostart
const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001 como isize con signo
const KEY_SET_VALUE: u32 = 0x0002;
const KEY_QUERY_VALUE: u32 = 0x0001;
const REG_SZ: u32 = 1;

fn autostart_enabled() -> bool {
    unsafe {
        let sub = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let mut key: isize = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut key,
        ) != 0
        {
            return false;
        }
        let name = wide("VirtualPetByRayas");
        let mut len: u32 = 0;
        let rc = RegQueryValueExW(
            key,
            name.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut len,
        );
        RegCloseKey(key);
        rc == 0 && len > 0
    }
}

fn set_autostart(on: bool) -> bool {
    unsafe {
        let sub = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let mut key: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut key) != 0 {
            return false;
        }
        let name = wide("VirtualPetByRayas");
        let rc = if on {
            let mut buf = vec![0u16; 4096];
            let n = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) as usize;
            if n == 0 {
                RegCloseKey(key);
                return false;
            }
            let exe = String::from_utf16_lossy(&buf[..n]);
            let value = wide(&format!("\"{exe}\""));
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr() as *const u8,
                (value.len() * 2) as u32,
            )
        } else {
            let rc = RegDeleteValueW(key, name.as_ptr());
            if rc == 2 {
                0
            } else {
                rc
            } // ya no existía
        };
        RegCloseKey(key);
        rc == 0
    }
}

// ------------------------------------------------- v1.2: frases, notas,
// recordatorios, sonidos y hora local

fn frases_path() -> PathBuf {
    app_dir().join("frases.txt")
}
fn notas_path() -> PathBuf {
    app_dir().join("notas.txt")
}
fn recordatorios_path() -> PathBuf {
    app_dir().join("recordatorios.txt")
}

const FRASES_INTERNAS: [&str; 6] = [
    "¿Qué onda, {usuario}?",
    "A darle",
    "Aquí ando, vigilando",
    "¿Un cafecito o qué?",
    "Misión en curso…",
    "{mascota}, presente",
];
/// Claves de evento que pueden ir en frases.txt como `clave=frase`
/// (se pueden repetir; Rayas elige una al azar).
const CLAVES_EVENTO: [&str; 30] = [
    "despertar",
    "dormir",
    "doble_clic",
    "aventado",
    "llamado",
    "pomodoro_trabajo",
    "pomodoro_descanso",
    "estirarse",
    "manana",
    "tarde",
    "noche",
    "escribir",
    "mareo",
    "susto",
    // v1.6: saludo al activarse cada estilo de temporada
    "temporada_ano_nuevo",
    "temporada_reyes",
    "temporada_san_valentin",
    "temporada_san_patricio",
    "temporada_primavera",
    "temporada_dia_nino",
    "temporada_star_wars",
    "temporada_dia_madres",
    "temporada_dia_padre",
    "temporada_verano",
    "temporada_independencia_usa",
    "temporada_independencia_mexico",
    "temporada_halloween",
    "temporada_dia_muertos",
    "temporada_revolucion",
    "temporada_navidad",
];

#[derive(Default)]
struct Phrases {
    random: Vec<String>,
    events: Vec<(String, String)>,
}

fn ensure_frases_file() {
    let _ = std::fs::create_dir_all(app_dir());
    if frases_path().exists() {
        return;
    }
    let mut t = String::from(
        "# Frases de tu mascota — una por línea. Las líneas con # son comentarios.\n\
         # Edita, guarda, y se recargan solas en unos segundos\n\
         # (o con clic derecho -> Recargar frases).\n\
         # {usuario} se cambia por tu nombre y {mascota} por el de tu mascota.\n\
         # Las frases de abajo salen de vez en cuando en el globito.\n\n",
    );
    for f in FRASES_INTERNAS {
        t.push_str(f);
        t.push('\n');
    }
    t.push_str(
        "\n# Frases de eventos y según la hora: clave=frase (puedes repetir\n\
         # la clave con varias frases y se elige una al azar).\n\
         despertar=¿Qué onda, {usuario}?\n\
         dormir=Zzz…\n\
         doble_clic=¡Eso, {usuario}!\n\
         aventado=¡Órale!\n\
         llamado=¿Me llamaste, {usuario}?\n\
         pomodoro_trabajo=A darle, {usuario}: 25 min\n\
         pomodoro_descanso=¡Descanso, {usuario}! 5 min\n\
         estirarse=A estirarse, {usuario}\n\
         manana=Buenos días, {usuario}. ¿Un cafecito o qué?\n\
         manana=A darle desde temprano, {usuario}\n\
         tarde=¿Qué onda, {usuario}? ¿Cómo va la tarde?\n\
         tarde=Misión en curso…\n\
         noche=Ya es noche, {usuario}. ¿Cerramos la misión?\n\
         noche=Aquí ando, vigilando la noche\n\
         escribir=Yo también escribo, {usuario}\n\
         mareo=¡Me mareé, {usuario}!\n\
         susto=¡Órale, {usuario}!\n\
         # Saludos de temporada (al ponerse la temática de la fecha):\n\
         temporada_navidad=¡Feliz Navidad, {usuario}!\n\
         temporada_halloween=¡Feliz Halloween, {usuario}!\n",
    );
    let _ = std::fs::write(frases_path(), t);
}

fn load_phrases() -> (Phrases, Option<std::time::SystemTime>) {
    ensure_frases_file();
    let mtime = std::fs::metadata(frases_path())
        .and_then(|m| m.modified())
        .ok();
    let mut ph = Phrases::default();
    if let Ok(text) = std::fs::read_to_string(frases_path()) {
        // Tolerar archivos guardados con BOM por el Bloc de notas.
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let (k, v) = (k.trim().to_lowercase(), v.trim());
                if CLAVES_EVENTO.contains(&k.as_str()) && !v.is_empty() {
                    ph.events.push((k, v.chars().take(120).collect()));
                    continue;
                }
            }
            ph.random.push(line.chars().take(120).collect());
        }
    }
    if ph.random.is_empty() {
        // Archivo vacío o ilegible: respaldo interno.
        ph.random = FRASES_INTERNAS.iter().map(|f| f.to_string()).collect();
    }
    (ph, mtime)
}

#[derive(Clone)]
struct Reminder {
    due_unix: i64,
    text: String,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn load_reminders() -> Vec<Reminder> {
    let mut out = Vec::new();
    if let Ok(text) = std::fs::read_to_string(recordatorios_path()) {
        for line in text.lines() {
            if let Some((t, txt)) = line.split_once('\t') {
                if let Ok(due) = t.trim().parse::<i64>() {
                    let txt = txt.trim();
                    if !txt.is_empty() {
                        out.push(Reminder {
                            due_unix: due,
                            text: txt.to_string(),
                        });
                    }
                }
            }
        }
    }
    out.sort_by_key(|r| r.due_unix);
    out
}

fn save_reminders(reminders: &[Reminder]) {
    let _ = std::fs::create_dir_all(app_dir());
    let mut text = String::new();
    for r in reminders {
        let clean: String = r
            .text
            .chars()
            .map(|c| {
                if c == '\t' || c == '\n' || c == '\r' {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        text.push_str(&format!("{}\t{}\n", r.due_unix, clean));
    }
    let _ = std::fs::write(recordatorios_path(), text);
}

fn local_now() -> WinSystemTime {
    let mut t = WinSystemTime::default();
    unsafe {
        GetLocalTime(&mut t);
    }
    t
}
fn today() -> crate::seasonal::Date {
    let t = local_now();
    crate::seasonal::Date::new(t.year as i32, t.month as u32, t.day as u32)
}
fn today_key() -> String {
    let t = local_now();
    format!("{:04}-{:02}-{:02}", t.year, t.month, t.day)
}
fn greeting(user: &str) -> String {
    let base = match local_now().hour {
        6..=11 => "Buenos días",
        12..=19 => "Buenas tardes",
        _ => "Buenas noches",
    };
    if user.trim().is_empty() {
        base.to_string()
    } else {
        format!("{base}, {}", user.trim())
    }
}
fn time_phrase_key() -> &'static str {
    match local_now().hour {
        6..=11 => "manana",
        12..=19 => "tarde",
        _ => "noche",
    }
}

fn append_note(text: &str) -> bool {
    let _ = std::fs::create_dir_all(app_dir());
    let t = local_now();
    let line = format!(
        "{:04}-{:02}-{:02} {:02}:{:02} — {}\n",
        t.year,
        t.month,
        t.day,
        t.hour,
        t.minute,
        text.trim().replace(['\n', '\r'], " ")
    );
    use std::io::Write;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(notas_path())
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .is_ok()
}

/// Abre un programa/archivo/carpeta con ShellExecute. `params` opcional.
fn shell_open(file: &str, params: Option<&str>) {
    let op = wide("open");
    let f = wide(file);
    let p = params.map(wide);
    unsafe {
        ShellExecuteW(
            0,
            op.as_ptr(),
            f.as_ptr(),
            p.as_ref().map(|v| v.as_ptr()).unwrap_or(ptr::null()),
            ptr::null(),
            SW_SHOW,
        );
    }
}

/// Sonidito suave sintetizado en memoria (sin archivos): notas
/// (frecuencia Hz, segundos) con envolvente, en un hilo aparte.
fn play_tones(notes: &'static [(f32, f32)]) {
    std::thread::spawn(move || {
        let rate = 22050u32;
        let mut samples: Vec<i16> = Vec::new();
        for &(freq, secs) in notes {
            let n = (rate as f32 * secs) as usize;
            for i in 0..n {
                let t = i as f32 / rate as f32;
                let env = (1.0 - i as f32 / n as f32).powf(1.5);
                let v = (2.0 * std::f32::consts::PI * freq * t).sin() * env * 0.32;
                samples.push((v * i16::MAX as f32) as i16);
            }
            samples.extend(std::iter::repeat(0i16).take(rate as usize / 40)); // respiro
        }
        let data_len = (samples.len() * 2) as u32;
        let mut wav: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        for s in &samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        unsafe {
            // SND_MEMORY | SND_SYNC: el hilo espera a que termine,
            // así el buffer sigue vivo mientras suena.
            PlaySoundW(wav.as_ptr() as *const u16, 0, 0x0004 | 0x0000);
        }
    });
}
const TONES_REMINDER: &[(f32, f32)] = &[(880.0, 0.16), (1174.7, 0.22)];
const TONES_POMODORO: &[(f32, f32)] = &[(659.3, 0.14), (880.0, 0.14), (1046.5, 0.22)];
const TONES_CLICK: &[(f32, f32)] = &[(987.8, 0.09)];
const TONES_SOFT: &[(f32, f32)] = &[(783.99, 0.14)];

// ------------------------------------------------ estilos guardados
fn estilos_dir() -> PathBuf {
    app_dir().join("estilos")
}

/// Estilos guardados: (nombre visible, ruta), ordenados por nombre.
/// Los que entran por el programa se guardan normalizados como PNG,
/// pero si alguien deja un .webp a mano en estilos\ también aparece.
/// Si hay .png y .webp con el mismo nombre, gana el .png.
fn list_styles() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(estilos_dir()) {
        for e in entries.flatten() {
            let path = e.path();
            let is_png = path
                .extension()
                .map(|x| x.eq_ignore_ascii_case("png"))
                .unwrap_or(false);
            let is_webp = path
                .extension()
                .map(|x| x.eq_ignore_ascii_case("webp"))
                .unwrap_or(false);
            if is_png || is_webp {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    match out.iter_mut().find(|(n, _)| n == stem) {
                        Some(slot) => {
                            if is_png {
                                slot.1 = path;
                            }
                        }
                        None => out.push((stem.to_string(), path)),
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out.truncate(30);
    out
}

/// Carga el estilo base que dice config: la plantilla base del
/// usuario (custom=0), una temática elegida a mano
/// (style=temporada:<slug>, hoja en tematicas\<slug>.png) o un
/// estilo guardado en estilos\. Sin mascota por defecto: si el
/// archivo no existe o no es hoja 8×8, Err y el llamador decide
/// (asistente al arrancar, aviso en caliente).
fn load_base_sheet(cfg: &Config) -> Result<Sheet, String> {
    if !cfg.custom {
        return Sheet::from_path(&base_sheet_path());
    }
    if let Some(slug) = seasonal_slug_from_style(&cfg.style) {
        return Sheet::from_path(&theme_sheet_path(slug));
    }
    let style_png = estilos_dir().join(format!("{}.png", cfg.style));
    let style_webp = estilos_dir().join(format!("{}.webp", cfg.style));
    let path = if !cfg.style.is_empty() && style_png.exists() {
        style_png
    } else if !cfg.style.is_empty() && style_webp.exists() {
        style_webp
    } else {
        base_sheet_path()
    };
    Sheet::from_path(&path)
}

/// ¿La temática tiene plantilla subida por el usuario?
fn theme_sheet_available(slug: &str) -> bool {
    theme_sheet_path(slug).exists()
}

fn sanitize_style_name(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("estilo");
    let clean: String = stem
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    let clean = clean.trim().to_string();
    if clean.is_empty() {
        "estilo".to_string()
    } else {
        clean
    }
}

/// Dibuja una partícula sobre el búfer BGRA premultiplicado.
/// Alfa alta a propósito: se ve igual con alfa por píxel o con recorte
/// binario, y el desvanecido se hace encogiendo, no bajando el alfa.
fn draw_particle(buf: &mut [u8], sz: usize, pt: &Particle) {
    let t = (pt.life / pt.max_life).clamp(0.0, 1.0);
    let fade = if t < 0.15 {
        t / 0.15
    } else if t > 0.75 {
        (1.0 - t) / 0.25
    } else {
        1.0
    };
    let (r, g, b, a): (u8, u8, u8, u8) = match pt.kind {
        ParticleKind::Dust => (205, 190, 165, 185),
        ParticleKind::Heart => (244, 114, 160, 235),
        ParticleKind::Star => (250, 205, 90, 235),
        ParticleKind::Zzz => (170, 200, 235, 230),
    };
    let plot = |x: i32, y: i32, buf: &mut [u8]| {
        if x < 0 || y < 0 || x >= sz as i32 || y >= sz as i32 {
            return;
        }
        let i = (y as usize * sz + x as usize) * 4;
        let inv = 1.0 - a as f32 / 255.0;
        buf[i] = ((b as u32 * a as u32 / 255) as f32 + buf[i] as f32 * inv) as u8;
        buf[i + 1] = ((g as u32 * a as u32 / 255) as f32 + buf[i + 1] as f32 * inv) as u8;
        buf[i + 2] = ((r as u32 * a as u32 / 255) as f32 + buf[i + 2] as f32 * inv) as u8;
        buf[i + 3] = (a as f32 + buf[i + 3] as f32 * inv) as u8;
    };
    match pt.kind {
        ParticleKind::Dust => {
            let rad = (pt.size * (0.7 + 0.7 * t) * fade).max(0.0);
            let r0 = rad.ceil() as i32;
            for dy in -r0..=r0 {
                for dx in -r0..=r0 {
                    if (dx * dx + dy * dy) as f32 <= rad * rad {
                        plot(pt.x as i32 + dx, pt.y as i32 + dy, buf);
                    }
                }
            }
        }
        ParticleKind::Heart => {
            // corazoncito de 7×6, escala según tamaño de Rayas
            const HEART: [&str; 6] = [
                ".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X...",
            ];
            let block = ((pt.size / 7.0) * fade).max(0.0);
            if block < 0.6 {
                return;
            }
            for (row, line) in HEART.iter().enumerate() {
                for (col, ch) in line.chars().enumerate() {
                    if ch != 'X' {
                        continue;
                    }
                    let x0 = pt.x + (col as f32 - 3.0) * block;
                    let y0 = pt.y + (row as f32 - 3.0) * block;
                    for yy in 0..block.ceil() as i32 {
                        for xx in 0..block.ceil() as i32 {
                            plot(x0 as i32 + xx, y0 as i32 + yy, buf);
                        }
                    }
                }
            }
        }
        ParticleKind::Star => {
            let arm = pt.size * 0.62 * fade;
            let thick = (pt.size * 0.14).max(1.0);
            let a0 = arm.ceil() as i32;
            for d in -a0..=a0 {
                let w = (thick * (1.0 - (d as f32).abs() / arm.max(1.0))).ceil() as i32;
                for o in -w..=w {
                    plot(pt.x as i32 + d, pt.y as i32 + o, buf);
                    plot(pt.x as i32 + o, pt.y as i32 + d, buf);
                }
            }
        }
        ParticleKind::Zzz => {
            // «Z» que crece al flotar: barra, diagonal y barra
            let s = pt.size * (0.75 + 0.55 * t) * fade.max(0.35);
            let thick = (s * 0.22).max(1.2);
            let steps = 24;
            for i in 0..=steps {
                let f = i as f32 / steps as f32;
                let pts = [
                    (pt.x - s / 2.0 + s * f, pt.y - s / 2.0),
                    (pt.x + s / 2.0 - s * f, pt.y - s / 2.0 + s * f),
                    (pt.x - s / 2.0 + s * f, pt.y + s / 2.0),
                ];
                for (px, py) in pts {
                    let r0 = thick.ceil() as i32;
                    for dy in -r0..=r0 {
                        for dx in -r0..=r0 {
                            if (dx * dx + dy * dy) as f32 <= thick * thick {
                                plot(px as i32 + dx, py as i32 + dy, buf);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ParticleKind {
    Dust,
    Heart,
    Star,
    Zzz,
}

struct Particle {
    kind: ParticleKind,
    x: f32,
    y: f32, // px dentro del lienzo de Rayas
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    size: f32,
}

struct App {
    hwnd: HWND,
    sheet: Sheet,
    cfg: Config,
    state: State,
    frame: u32,
    frame_clock: Instant,
    state_clock: Instant,
    state_duration: f32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    hidden: bool,
    // comportamiento
    last_cursor: Point,
    last_cursor_move: Instant,
    idle_sleeping: bool,
    drag_trail: VecDeque<(Instant, f32, f32)>,
    work_clock: Instant,
    pos_clock: Instant,
    /// Última reafirmación de «siempre al frente» (v1.5.1).
    topmost_clock: Instant,
    // globito
    bubble_hwnd: HWND,
    bubble_until: Option<Instant>,
    next_phrase: Instant,
    bubble_dc: HDC,
    bubble_dib: isize,
    bubble_bits: *mut u8,
    bubble_w: i32,
    bubble_h: i32,
    bubble_dib_w: i32,
    bubble_dib_h: i32,
    bubble_below: bool,
    bubble_tail_x: i32,
    /// Última posición donde quedó la superficie del globito
    /// (v1.5.5): para moverla solo cuando cambia.
    bubble_x: i32,
    bubble_y: i32,
    bubble_text: String,
    // v1.2
    phrases_data: Phrases,
    frases_mtime: Option<std::time::SystemTime>,
    reminders: Vec<Reminder>,
    slow_clock: Instant,
    focus: bool,
    game_until: Option<Instant>,
    game_hits: u32,
    perch_hwnd: HWND,
    last_stats: Instant,
    next_stretch: Instant,
    // pomodoro
    pomodoro: Pomodoro,
    pomodoro_until: Option<Instant>,
    facing_right: bool,
    paused: bool,
    drag_offset: Point,
    work: Rect,
    rng: Rng,
    last_tick: Instant,
    // render
    mem_dc: HDC,
    dib: isize,
    dib_bits: *mut u8,
    dib_size: i32,
    alpha_map: Vec<u8>,
    rendered_key: (u32, u32, bool, i32),
    bob_phase: f32,
    /// Fase de marcha (v1.3.5): avanza con los píxeles realmente
    /// recorridos, no con el reloj, para que los pasos casen con
    /// el desplazamiento a cualquier velocidad/tamaño (antes el
    /// ciclo iba a ritmo fijo y patinaba, sobre todo siguiendo
    /// el cursor).
    gait_phase: f32,
    // animaciones extra (v1.2.1): frame base premultiplicado en caché,
    // squash & stretch, partículas y reloj de respiración
    base_frame: Option<RgbaImage>,
    compose_buf: Vec<u8>,
    anim_start: Instant,
    squash_amp: f32,
    squash_start: Option<Instant>,
    // caída (v1.3.4): progreso 0..1 de la secuencia (susto ->
    // recuperación -> aterrizaje de pie, sin loop), su velocidad
    // según el tiempo estimado de impacto, y la pausa breve ya
    // de pie en el piso antes de pasar a idle/caja.
    fall_phase: f32,
    fall_rate: f32,
    landing_timer: f32,
    landing_box: bool,
    particles: Vec<Particle>,
    next_zzz: Instant,
    // v1.5 acciones específicas: solo instantes de actividad,
    // jamás contenido de lo tecleado.
    typing: crate::activity::TypingTracker,
    input_idle: crate::activity::InputIdle,
    mouse_shake: crate::activity::MouseShake,
    click_spam: crate::activity::ClickSpam,
    prev_keys: [bool; 256],
    writing_active: bool,
    next_write_phrase: Instant,
    dizzy_until: Option<Instant>,
    boot: Instant,
    // v1.6 estilos de temporada: controlador automático y temas
    // cuya hoja embebida no se pudo cargar (no reintentar).
    seasonal: crate::seasonal::SeasonalController,
    seasonal_failed: Vec<String>,
    /// Perfil del asistente: nombres para globitos y prompts.
    profile: crate::prompt::Profile,
    /// Temáticas personalizadas del usuario.
    custom_themes: Vec<crate::seasonal::CustomTheme>,
    /// Versión nueva detectada en GitHub Releases (v1.2.0).
    update_available: Option<crate::update::ReleaseInfo>,
    /// Revisión o descarga de actualización en curso.
    update_busy: bool,
}

impl App {
    fn speed_mult(&self) -> f32 {
        self.cfg.speed_pct as f32 / 100.0
    }

    /// Milisegundos desde la última entrada del usuario (mouse/teclado),
    /// según Windows. Es la forma confiable de detectar inactividad.
    fn idle_ms(&self) -> u32 {
        unsafe {
            let mut info = LastInputInfo {
                cb_size: std::mem::size_of::<LastInputInfo>() as u32,
                dw_time: 0,
            };
            if GetLastInputInfo(&mut info) != 0 {
                GetTickCount().wrapping_sub(info.dw_time)
            } else {
                0
            }
        }
    }

    fn cursor(&self) -> Point {
        let mut pt = Point::default();
        unsafe {
            GetCursorPos(&mut pt);
        }
        pt
    }

    fn refresh_work_area(&mut self) {
        // El área útil excluye la barra de tareas: el piso de Rayas queda
        // justo encima de ella. Se refresca por si mueven/ocultan la barra.
        let mut work = Rect::default();
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut work as *mut Rect as *mut core::ffi::c_void,
                0,
            )
        };
        if ok != 0 && work.right > work.left && work.bottom > work.top {
            self.work = work;
            self.clamp_pos();
        }
    }

    /// Rayas completo dentro del área útil, siempre: si la barra se mueve,
    /// cambia la resolución o la posición guardada quedó fuera, se recupera.
    fn clamp_pos(&mut self) {
        let max_x = (self.work.right - self.cfg.size).max(self.work.left) as f32;
        self.x = self.x.clamp(self.work.left as f32, max_x);
        if self.perch_hwnd == 0 {
            let max_y = self.ground_y().max(self.work.top as f32);
            self.y = self.y.clamp(self.work.top as f32, max_y);
        }
    }

    fn remember_pos(&mut self) {
        self.cfg.pos_x = Some(self.x);
        self.cfg.pos_y = Some(self.y);
        save_config(&self.cfg);
    }

    fn say(&mut self, text: &str, secs: f32) {
        if !self.cfg.phrases {
            return;
        }
        self.say_force(text, secs);
    }

    /// Globito aunque los globitos ocasionales estén apagados
    /// (recordatorios y avisos que el usuario pidió).
    fn say_force(&mut self, text: &str, secs: f32) {
        if self.focus {
            return; // modo enfoque: callado
        }
        self.say_always(text, secs);
    }

    /// Globito sin importar enfoque/globitos (recordatorios pedidos).
    fn say_always(&mut self, text: &str, secs: f32) {
        if self.bubble_hwnd == 0 || self.hidden {
            return;
        }
        // {usuario} / {mascota} y el «mi rey» heredado de frases
        // viejas se cambian por los nombres del asistente.
        let user = if self.profile.user_name.trim().is_empty() {
            "mi rey".to_string()
        } else {
            self.profile.user_name.trim().to_string()
        };
        let pet = if self.profile.pet_name.trim().is_empty() {
            "tu mascota".to_string()
        } else {
            self.profile.pet_name.trim().to_string()
        };
        let text_owned = text
            .replace("{usuario}", &user)
            .replace("{mascota}", &pet)
            .replace("mi rey", &user)
            .replace("Mi rey", &user);
        let text = text_owned.as_str();
        self.bubble_until = Some(Instant::now() + std::time::Duration::from_secs_f32(secs));
        self.bubble_text = text.to_string();
        self.draw_bubble(text);
        self.place_bubble();
        unsafe {
            ShowWindow(self.bubble_hwnd, SW_SHOWNOACTIVATE);
        }
    }

    /// Frase de evento desde frases.txt (clave=...), o la de respaldo.
    fn event_phrase(&mut self, key: &str, fallback: &str) -> String {
        let options: Vec<&str> = self
            .phrases_data
            .events
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .collect();
        if options.is_empty() {
            fallback.to_string()
        } else {
            options[self.rng.pick(options.len() as u64) as usize].to_string()
        }
    }

    fn sound(&self, notes: &'static [(f32, f32)]) {
        if self.cfg.sounds && !self.focus {
            play_tones(notes);
        }
    }

    fn reload_phrases(&mut self, force: bool) {
        let mtime = std::fs::metadata(frases_path())
            .and_then(|m| m.modified())
            .ok();
        if force || mtime != self.frases_mtime {
            let (ph, mt) = load_phrases();
            self.phrases_data = ph;
            self.frases_mtime = mt;
        }
    }

    fn add_reminder(&mut self, minutes: u32, text: String) {
        let text = if text.trim().is_empty() {
            "¡Recordatorio, mi rey!".to_string()
        } else {
            text.trim().chars().take(120).collect()
        };
        self.reminders.push(Reminder {
            due_unix: now_unix() + minutes as i64 * 60,
            text: text.clone(),
        });
        self.reminders.sort_by_key(|r| r.due_unix);
        save_reminders(&self.reminders);
        self.say_force(
            &format!("Listo, mi rey: en {} min — {}", minutes, text),
            4.0,
        );
    }

    /// Recordatorios vencidos: suenan aunque Rayas esté pausado u oculto.
    fn check_reminders(&mut self) {
        if self.focus {
            return; // se posponen hasta salir del modo enfoque
        }
        let now = now_unix();
        let due: Vec<Reminder> = self
            .reminders
            .iter()
            .filter(|r| r.due_unix <= now)
            .cloned()
            .collect();
        if due.is_empty() {
            return;
        }
        self.reminders.retain(|r| r.due_unix > now);
        save_reminders(&self.reminders);
        // Aparece y reacciona, aunque estuviera oculto/pausado.
        if self.hidden {
            self.hidden = false;
            unsafe {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        self.paused = false;
        self.idle_sleeping = false;
        if self.state != State::Drag && self.y >= self.ground_y() - 6.0 {
            self.vy = -640.0;
            self.vx = if self.facing_right { 130.0 } else { -130.0 };
            self.squash(0.08);
            self.set_state(State::Fall, 30.0);
        }
        let text = due
            .iter()
            .map(|r| r.text.clone())
            .collect::<Vec<_>>()
            .join("  •  ");
        let text: String = text.chars().take(140).collect();
        self.say_always(&text, 8.0);
        self.sound(TONES_REMINDER);
        self.present();
    }

    fn check_stretch(&mut self, now: Instant) {
        if self.cfg.stretch_mins == 0 || now < self.next_stretch {
            return;
        }
        self.next_stretch = now + std::time::Duration::from_secs(self.cfg.stretch_mins as u64 * 60);
        // Si no hay nadie (inactividad larga) u Rayas está oculto/dormido,
        // se salta este aviso y se reprograma el siguiente.
        if self.hidden || self.idle_sleeping || self.idle_ms() > 120_000 {
            return;
        }
        let f = self.event_phrase("estirarse", "A estirarse, mi rey");
        self.say_force(&f, 6.0);
        self.sound(TONES_SOFT);
    }

    fn hide_bubble(&mut self) {
        self.bubble_until = None;
        if self.bubble_hwnd != 0 {
            unsafe {
                ShowWindow(self.bubble_hwnd, SW_HIDE);
            }
        }
    }

    /// Ubica el globito sin salirse del área útil: arriba de Rayas si cabe;
    /// si no (p. ej. pegado al borde superior o barra arriba), abajo, con la
    /// colita volteada. A los lados se corre y la colita sigue apuntando a él.
    ///
    /// v1.5.5: el globito sigue a Rayas SIEMPRE. La causa de que se
    /// quedara donde apareció caminando: es una ventana layered y su
    /// superficie queda anclada donde la dejó el último
    /// UpdateLayeredWindow (al dibujar la frase); moverla solo con
    /// SetWindowPos cambia el rectángulo pero la imagen compuesta no
    /// se mueve hasta el siguiente redibujo (volteo o colita en un
    /// borde). Rayas sí se mueve porque present() llama
    /// UpdateLayeredWindow con la posición nueva en cada frame. Ahora
    /// el globito hace lo mismo: si la posición cambió, se mueve la
    /// superficie con UpdateLayeredWindow reusando el dibujo (sin
    /// redibujar texto, sin parpadeo) y SetWindowPos solo reafirma
    /// el frente sin activar (no roba foco).
    fn place_bubble(&mut self) {
        if self.bubble_hwnd == 0 {
            return;
        }
        let (bw, bh) = (self.bubble_w, self.bubble_h);
        let pos = crate::activity::bubble_position(
            self.x.round() as i32,
            self.y.round() as i32,
            self.cfg.size,
            bw,
            bh,
            (
                self.work.left,
                self.work.top,
                self.work.right,
                self.work.bottom,
            ),
        );
        let flip_changed = pos.below != self.bubble_below;
        let tail_moved = (pos.tail_x - self.bubble_tail_x).abs() > 6;
        let moved = pos.x != self.bubble_x || pos.y != self.bubble_y;
        self.bubble_below = pos.below;
        self.bubble_tail_x = pos.tail_x;
        self.bubble_x = pos.x;
        self.bubble_y = pos.y;
        unsafe {
            // Frente y tamaño; la posición visible la fija abajo
            // UpdateLayeredWindow, que es quien manda en layered.
            SetWindowPos(
                self.bubble_hwnd,
                HWND_TOPMOST,
                pos.x,
                pos.y,
                bw,
                bh,
                SWP_NOACTIVATE,
            );
        }
        if (flip_changed || tail_moved)
            && self.bubble_until.is_some()
            && !self.bubble_text.is_empty()
        {
            // Volteo o colita corrida: redibujar ya en la posición
            // nueva (draw_bubble usa bubble_x/bubble_y).
            let text = self.bubble_text.clone();
            self.draw_bubble(&text);
        } else if moved && self.bubble_dc != 0 && self.bubble_dib != 0 {
            // Solo se movió Rayas: mover la superficie tal cual.
            unsafe {
                let dst = Point { x: pos.x, y: pos.y };
                let src = Point { x: 0, y: 0 };
                let sz = Size { cx: bw, cy: bh };
                let blend = BlendFunction {
                    blend_op: AC_SRC_OVER,
                    blend_flags: 0,
                    source_constant_alpha: 255,
                    alpha_format: AC_SRC_ALPHA,
                };
                UpdateLayeredWindow(
                    self.bubble_hwnd,
                    0,
                    &dst,
                    &sz,
                    self.bubble_dc,
                    &src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );
            }
        }
    }

    /// Si el globito está visible, que siga a Rayas (v1.5.5).
    /// Se llama al final de present(), ya con Rayas en su posición
    /// nueva, para que caminar/correr/trepar/caer/arrastre/cambio
    /// de tamaño lo arrastren en el mismo frame.
    fn follow_bubble(&mut self) {
        if self.bubble_until.is_some() && !self.hidden {
            self.place_bubble();
        }
    }

    fn bubble_font_px(&self) -> i32 {
        // Legible a 1920x1080 incluso con Rayas chico; crece con su tamaño.
        (18 + self.cfg.size / 32).clamp(21, 28)
    }

    fn draw_bubble(&mut self, text: &str) {
        unsafe {
            if self.bubble_dc == 0 {
                self.bubble_dc = CreateCompatibleDC(0);
            }
            if self.bubble_dc == 0 {
                return;
            }
            let face = wide("Segoe UI");
            // Semibold (600) y tamaño generoso: el texto se distingue de lejos.
            let font = CreateFontW(
                -self.bubble_font_px(),
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                0,
                0,
                0,
                4,
                0,
                face.as_ptr(),
            );
            let old = if font != 0 {
                SelectObject(self.bubble_dc, font)
            } else {
                0
            };
            // Medir el texto: el globito crece con él, con salto de línea,
            // sin recortar frases largas ni recordatorios.
            let pad_x = 18i32;
            let pad_y = 13i32;
            let tail_h = 14i32;
            let max_text_w = ((self.work.right - self.work.left) - 24).clamp(180, 380) - pad_x * 2;
            let w = wide(text);
            let mut measure = Rect {
                left: 0,
                top: 0,
                right: max_text_w,
                bottom: 0,
            };
            // DT_CALCRECT | DT_WORDBREAK | DT_CENTER
            DrawTextW(
                self.bubble_dc,
                w.as_ptr(),
                -1,
                &mut measure,
                0x0400 | 0x0010 | 0x0001,
            );
            let text_w = (measure.right - measure.left).max(40);
            let text_h = (measure.bottom - measure.top).max(self.bubble_font_px());
            let bw = (text_w + pad_x * 2).clamp(150, max_text_w + pad_x * 2);
            let bh = text_h + pad_y * 2 + tail_h;
            self.bubble_w = bw;
            self.bubble_h = bh;
            self.bubble_tail_x = self.bubble_tail_x.clamp(30, (bw - 30).max(30));
            // DIB del tamaño exacto del globito actual.
            if self.bubble_dib == 0 || self.bubble_dib_w != bw || self.bubble_dib_h != bh {
                if self.bubble_dib != 0 {
                    DeleteObject(self.bubble_dib);
                    self.bubble_dib = 0;
                    self.bubble_bits = ptr::null_mut();
                }
                let bmi = BitmapInfo {
                    bmi_header: BitmapInfoHeader {
                        bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                        bi_width: bw,
                        bi_height: -bh,
                        bi_planes: 1,
                        bi_bit_count: 32,
                        ..Default::default()
                    },
                    bmi_colors: [0; 3],
                };
                let mut bits: *mut core::ffi::c_void = ptr::null_mut();
                self.bubble_dib = CreateDIBSection(self.bubble_dc, &bmi, 0, &mut bits, 0, 0);
                self.bubble_bits = bits as *mut u8;
                self.bubble_dib_w = bw;
                self.bubble_dib_h = bh;
                if self.bubble_dib != 0 {
                    SelectObject(self.bubble_dc, self.bubble_dib);
                }
                if font != 0 {
                    SelectObject(self.bubble_dc, font);
                }
            }
            if self.bubble_bits.is_null() {
                if font != 0 {
                    SelectObject(self.bubble_dc, old);
                    DeleteObject(font);
                }
                return;
            }
            let px = std::slice::from_raw_parts_mut(self.bubble_bits, (bw * bh * 4) as usize);
            // Cuerpo redondeado opaco, borde oscuro grueso y colita hacia Rayas
            // (abajo si el globito va arriba; arriba si va debajo de él).
            let below = self.bubble_below;
            let (r, x0, x1) = (16i32, 2i32, bw - 3);
            let (y0, y1) = if below {
                (tail_h, bh - 3)
            } else {
                (2, bh - tail_h - 1)
            };
            let tail_x = self.bubble_tail_x;
            for yy in 0..bh {
                for xx in 0..bw {
                    let in_rect = xx >= x0 && xx <= x1 && yy >= y0 && yy <= y1;
                    let corner =
                        |cx: i32, cy: i32| (xx - cx) * (xx - cx) + (yy - cy) * (yy - cy) <= r * r;
                    let rounded = in_rect
                        && !((xx < x0 + r && yy < y0 + r && !corner(x0 + r, y0 + r))
                            || (xx > x1 - r && yy < y0 + r && !corner(x1 - r, y0 + r))
                            || (xx < x0 + r && yy > y1 - r && !corner(x0 + r, y1 - r))
                            || (xx > x1 - r && yy > y1 - r && !corner(x1 - r, y1 - r)));
                    let tail = if below {
                        yy < y0 && yy >= 1 && (xx - tail_x).abs() <= (yy - 1) * 11 / tail_h.max(1)
                    } else {
                        yy > y1
                            && yy < bh - 1
                            && (xx - tail_x).abs() <= (bh - 2 - yy) * 11 / tail_h.max(1)
                    };
                    // Distancia al borde del cuerpo para un contorno de ~2.5 px.
                    let edge_dist = (xx - x0).min(x1 - xx).min(yy - y0).min(y1 - yy);
                    let i = ((yy * bw + xx) * 4) as usize;
                    if rounded || tail {
                        let is_edge = (rounded && edge_dist <= 2)
                            || (tail
                                && (xx - tail_x).abs()
                                    >= if below {
                                        (yy - 1) * 11 / tail_h.max(1) - 2
                                    } else {
                                        (bh - 2 - yy) * 11 / tail_h.max(1) - 2
                                    });
                        // BGRA premultiplicado, totalmente opaco. Paleta
                        // doc 02: superficie con borde mezclilla oscuro
                        // (acento claro en modo oscuro para que se lea).
                        let pal = ui_palette();
                        let c = if is_edge {
                            if pal.oscuro {
                                pal.acento
                            } else {
                                pal.acento_oscuro
                            }
                        } else {
                            pal.superficie
                        };
                        let (b, g, rr) = (c.2, c.1, c.0);
                        px[i] = b;
                        px[i + 1] = g;
                        px[i + 2] = rr;
                        px[i + 3] = 255;
                    } else {
                        px[i] = 0;
                        px[i + 1] = 0;
                        px[i + 2] = 0;
                        px[i + 3] = 0;
                    }
                }
            }
            SetBkMode(self.bubble_dc, 1); // TRANSPARENT
            SetTextColor(self.bubble_dc, ui_palette().tinta.colorref());
            let mut rect = Rect {
                left: pad_x,
                top: y0 + pad_y,
                right: bw - pad_x,
                bottom: y1 - pad_y + 1,
            };
            // DT_CENTER | DT_VCENTER | DT_WORDBREAK
            DrawTextW(
                self.bubble_dc,
                w.as_ptr(),
                -1,
                &mut rect,
                0x0001 | 0x0004 | 0x0010,
            );
            // GDI no mantiene el alfa del DIB al dibujar texto: restaurarlo
            // para que las letras no se vean lavadas sobre fondos oscuros.
            for yy in 0..bh {
                for xx in 0..bw {
                    let i = ((yy * bw + xx) * 4) as usize;
                    if px[i + 3] != 0 || (xx >= x0 && xx <= x1 && yy >= y0 && yy <= y1) {
                        if xx >= x0 && xx <= x1 && yy >= y0 && yy <= y1 {
                            // Solo dentro del cuerpo redondeado ya pintado.
                            if px[i] != 0 || px[i + 1] != 0 || px[i + 2] != 0 {
                                px[i + 3] = 255;
                            }
                        }
                    }
                }
            }
            if font != 0 {
                SelectObject(self.bubble_dc, old);
                DeleteObject(font);
            }
            let pos = Point { x: 0, y: 0 };
            // Dibujar en la posición que place_bubble calculó
            // (v1.5.5), no en la que la ventana reporta: en layered
            // el rectángulo y la superficie pueden ir desfasados.
            let dst = if self.bubble_x != i32::MIN {
                Point {
                    x: self.bubble_x,
                    y: self.bubble_y,
                }
            } else {
                let mut cur = Rect::default();
                GetWindowRect(self.bubble_hwnd, &mut cur);
                Point {
                    x: cur.left,
                    y: cur.top,
                }
            };
            let sz = Size { cx: bw, cy: bh };
            let blend = BlendFunction {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: 255,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(
                self.bubble_hwnd,
                0,
                &dst,
                &sz,
                self.bubble_dc,
                &pos,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }

    fn ground_y(&self) -> f32 {
        // La ventana queda completa dentro del área útil (antes bajaba 5.5%
        // bajo el borde y se cortaba con la barra arriba / sin barra abajo).
        // El aire inferior de la hoja se compensa corriendo el sprite hacia
        // abajo dentro de la ventana en present(), así las patas pisan el borde.
        (self.work.bottom - self.cfg.size) as f32
    }

    fn set_state(&mut self, state: State, duration: f32) {
        if matches!(
            state,
            State::Fall | State::Climb | State::Box | State::Sleep | State::Write | State::Drag
        ) {
            self.perch_hwnd = 0;
        }
        self.state = state;
        self.frame = 0;
        self.frame_clock = Instant::now();
        self.state_clock = Instant::now();
        self.state_duration = duration;
        if state == State::Fall {
            self.begin_fall();
        } else {
            self.landing_timer = 0.0;
        }
    }

    /// Tiempo estimado hasta tocar el piso con la gravedad de
    /// tick() (1500 px/s²): 750t² + vy·t − altura = 0.
    fn fall_duration(&self) -> f32 {
        let h = (self.ground_y() - self.y).max(0.0);
        (-self.vy + (self.vy * self.vy + 3000.0 * h).sqrt()) / 1500.0
    }

    /// Arranca la secuencia de caída mapeada al tiempo de impacto:
    /// ya no loopea a 110 ms (con gravedad rápida aterrizaba a
    /// media voltereta o regresaba al susto). Caídas cortas entran
    /// directo en recuperación; la pose de aterrizaje se alcanza
    /// antes del impacto y se mantiene hasta tocar el piso.
    fn begin_fall(&mut self) {
        let t = self.fall_duration();
        self.fall_phase = if t < 0.35 {
            0.52
        } else if t < 0.7 {
            0.30
        } else {
            0.0
        };
        self.fall_rate = (1.0 - self.fall_phase) / t.max(0.18);
        self.landing_timer = 0.0;
    }

    fn decide_next(&mut self) {
        // De vez en cuando se sube a la ventana activa.
        if self.rng.pick(100) < 18 && self.try_perch() {
            return;
        }
        let roll = self.rng.pick(100);
        // v1.5.4: escribir ya NO es acción aleatoria (antes el
        // tramo 86..=99 elegía Write y Rayas escribía sin que
        // Leoneel tecleara). Escribir solo lo dispara el
        // detector de tecleo; dormir, el de inactividad.
        match crate::activity::random_action(roll as u32) {
            crate::activity::RandomAction::Walk => {
                if self.rng.pick(2) == 0 {
                    self.facing_right = !self.facing_right;
                }
                let d = self.rng.range(3.0, 7.0);
                self.set_state(State::Walk, d);
            }
            crate::activity::RandomAction::Run => {
                let d = self.rng.range(1.6, 3.2);
                self.set_state(State::Run, d);
            }
            crate::activity::RandomAction::Box => {
                let d = self.rng.range(4.0, 7.0);
                self.set_state(State::Box, d);
            }
            crate::activity::RandomAction::Idle => {
                let d = self.rng.range(3.0, 8.0);
                self.set_state(State::Idle, d);
            }
        }
    }

    fn now_ms(&self) -> u64 {
        self.boot.elapsed().as_millis() as u64
    }

    /// Despertar externo (menú, cambio de estilo/configuración,
    /// arrastre, atajo, juego): despierta y reinicia el reloj
    /// de inactividad con gracia completa, para que no se
    /// redurerma al instante (v1.5.3).
    fn wake_external(&mut self) {
        self.idle_sleeping = false;
        let ms = self.now_ms();
        self.input_idle.note_activity(ms);
    }

    /// v1.5: sondea actividad global SIN registrar contenido.
    /// De las teclas solo se cuenta que hubo pulsación (borde de
    /// bajada); no se guarda qué tecla fue en ningún archivo ni
    /// registro. Devuelve (pulsaciones de escribir, clic nuevo,
    /// cualquier tecla nueva). La tercera es para el sueño por
    /// inactividad: cualquier tecla cuenta como actividad.
    fn poll_activity(&mut self) -> (u32, bool, bool) {
        let mut presses = 0u32;
        let mut clicked = false;
        let mut any_key = false;
        unsafe {
            for vk in 0..256i32 {
                let down = GetAsyncKeyState(vk) as u16 & 0x8000 != 0;
                let was = self.prev_keys[vk as usize];
                self.prev_keys[vk as usize] = down;
                if !down || was {
                    continue;
                }
                match vk {
                    // botones del mouse: cuentan como mouse, no tecleo
                    0x01 | 0x02 | 0x04 | 0x05 | 0x06 => clicked = true,
                    // cualquier otra tecla (incl. modificadores,
                    // flechas y F1-F12) es actividad de teclado
                    _ if !matches!(vk,
                        0x08 | 0x0D | 0x20 | 0x30..=0x39 | 0x41..=0x5A
                        | 0x60..=0x6F | 0xBA..=0xE2) =>
                    {
                        any_key = true
                    }
                    // teclas de escribir: letras, números, espacio,
                    // borrar, enter, numpad y puntuación OEM.
                    // Modificadores solos (shift/ctrl/alt/win) no.
                    0x08 | 0x0D | 0x20 | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xBA..=0xE2 => {
                        presses += 1;
                        any_key = true;
                    }
                    _ => {}
                }
            }
        }
        (presses, clicked, any_key)
    }

    /// ¿Puede interrumpir lo que hace para ponerse a escribir o
    /// reaccionar? Nunca arrastre, caída, trepar, juego ni enfoque.
    fn can_react(&self) -> bool {
        !self.hidden
            && !self.paused
            && !self.focus
            && self.game_until.is_none()
            && !matches!(self.state, State::Drag | State::Fall | State::Climb)
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().min(0.1);
        self.last_tick = now;
        // Globito: que expire también si Rayas está pausado.
        if let Some(until) = self.bubble_until {
            if now >= until {
                self.hide_bubble();
            } else if !self.hidden {
                self.place_bubble();
            }
        }
        // Tareas lentas (cada 2 s): recargar frases si cambió el archivo.
        if now.duration_since(self.slow_clock).as_secs() >= 2 {
            self.slow_clock = now;
            self.reload_phrases(false);
            // Estilos de temporada: entrar/salir de ventana y
            // cambio de día a medianoche, sin reiniciar.
            if let Some(msg) = self.check_seasonal() {
                self.say(&msg, 5.0);
            }
            // Estadísticas: tiempo abierto hoy.
            let hoy = today_key();
            if self.cfg.stats_day != hoy {
                self.cfg.stats_day = hoy;
                self.cfg.stats_secs = 0;
            } else {
                self.cfg.stats_secs += now.duration_since(self.last_stats).as_secs();
            }
            self.last_stats = now;
        }
        if let Some(until) = self.game_until {
            if now >= until {
                self.end_game(true);
            }
        }
        // Recordatorios y estirarse corren aunque esté pausado/oculto.
        self.check_reminders();
        self.check_stretch(now);
        // --- v1.5: actividad global (solo instantes, sin contenido)
        let (presses, clicked, any_key) = self.poll_activity();
        let now_ms = self.now_ms();
        // Si algo externo lo despertó (menú, arrastre, atajo),
        // sincroniza el temporizador para no redormirlo al instante.
        if !self.idle_sleeping && self.input_idle.is_sleeping() {
            self.input_idle.note_activity(now_ms);
        }
        let cursor_now = self.cursor();
        let mouse_moved = cursor_now.x != self.last_cursor.x || cursor_now.y != self.last_cursor.y;
        // Sueño por inactividad (v1.5.2): mouse Y teclado juntos.
        // Cualquiera de los dos reinicia el reloj y despierta,
        // teclee o no un mensaje completo.
        let mut woke = false;
        if mouse_moved || clicked {
            woke |= self.input_idle.note_mouse(now_ms);
            self.last_cursor = cursor_now;
            self.last_cursor_move = now;
        }
        if any_key {
            woke |= self.input_idle.note_key(now_ms);
        }
        if woke && self.idle_sleeping {
            self.idle_sleeping = false;
            if self.state == State::Sleep && !self.writing_active {
                self.set_state(State::Idle, 2.5);
                let f = self.event_phrase("despertar", "¿Qué onda, mi rey?");
                self.say(&f, 2.6);
            }
        }
        if self.hidden {
            return;
        }
        // Escribir cuando tecleas un mensaje (4-5 palabras):
        // prioridad sobre dormir; no interrumpe lo intocable.
        if self.cfg.type_write && presses > 0 {
            let mut triggered = false;
            for _ in 0..presses {
                triggered |= self.typing.note_press(now_ms);
            }
            if triggered && self.can_react() {
                if !self.writing_active {
                    self.writing_active = true;
                    self.idle_sleeping = false;
                    self.perch_hwnd = 0;
                    self.y = self.ground_y();
                    self.set_state(State::Write, 3600.0);
                    if now >= self.next_write_phrase && self.rng.pick(3) == 0 {
                        let f = self.event_phrase("escribir", "Yo también escribo, mi rey");
                        self.say(&f, 3.0);
                        self.next_write_phrase = now + std::time::Duration::from_secs(90);
                    }
                    self.present();
                }
            }
        }
        if self.state == State::Write && !self.writing_active && self.can_react() {
            // Escribir sin tecleo no debe pasar (v1.5.4).
            self.set_state(State::Idle, 2.0);
        }
        if self.writing_active {
            if !self.cfg.type_write || !self.typing.is_writing(now_ms) {
                // Dejó de teclear: vuelve a lo suyo y el reloj de
                // inactividad (mouse y teclado) arranca desde ahora.
                self.writing_active = false;
                self.input_idle.note_activity(now_ms);
                if self.state == State::Write && self.can_react() {
                    self.set_state(State::Idle, 2.0);
                }
            } else if self.can_react() && self.state != State::Write {
                self.perch_hwnd = 0;
                self.y = self.ground_y();
                self.set_state(State::Write, 3600.0);
            }
        }
        // Reacciones al mouse: mareo por sacudida y susto por clics.
        if self.cfg.mouse_reactions && self.can_react() && !self.writing_active {
            if self.mouse_shake.note_pos(now_ms, cursor_now.x) && self.y >= self.ground_y() - 6.0 {
                self.perch_hwnd = 0;
                self.y = self.ground_y();
                self.dizzy_until = Some(now + std::time::Duration::from_millis(1600));
                self.set_state(State::Idle, 2.2);
                self.spawn_hearts();
                let f = self.event_phrase("mareo", "¡Me mareé, mi rey!");
                self.say(&f, 2.6);
                self.sound(TONES_SOFT);
            } else if clicked
                && self.click_spam.note_click(now_ms)
                && self.y >= self.ground_y() - 6.0
            {
                let center = self.x + self.cfg.size as f32 / 2.0;
                let away = if (cursor_now.x as f32) < center {
                    1.0
                } else {
                    -1.0
                };
                self.perch_hwnd = 0;
                self.vx = away * 240.0;
                self.vy = -540.0;
                self.squash(0.08);
                self.set_state(State::Fall, 30.0);
                let f = self.event_phrase("susto", "¡Órale, mi rey!");
                self.say(&f, 2.4);
                self.sound(TONES_CLICK);
            }
        } else if clicked {
            // Aunque no reaccione, el clic ya contó como mouse.
            let _ = self.click_spam.note_click(now_ms);
        }
        if self.focus && self.state != State::Drag {
            // enfoque: quieto y callado, sin partículas ni squash
            self.particles.clear();
            self.squash_start = None;
            self.perch_hwnd = 0;
            self.y = self.ground_y();
            if self.state != State::Idle {
                self.set_state(State::Idle, 3600.0);
            }
            if self.frame_clock.elapsed().as_millis() >= State::Idle.frame_ms() {
                self.frame_clock = now;
                self.frame = self.frame.wrapping_add(1);
            }
            self.present();
            return;
        }
        // --- cursor (el movimiento ya se procesó arriba, v1.5:
        // despertar y el sueño cuentan mouse y teclado, v1.5.2)
        let cursor = cursor_now;
        self.update_particles(dt);
        if self.cfg.anim_extra && self.state == State::Sleep && now >= self.next_zzz {
            self.spawn_zzz();
            self.next_zzz = now + std::time::Duration::from_millis(1400);
        }
        if self.paused || self.state == State::Drag {
            if !self.particles.is_empty() {
                self.present();
            }
            return;
        }
        self.bob_phase += dt;
        if now.duration_since(self.work_clock).as_secs() >= 2 {
            self.work_clock = now;
            self.refresh_work_area();
        }
        if now.duration_since(self.pos_clock).as_secs() >= 10 {
            self.pos_clock = now;
            self.remember_pos();
        }
        // --- pomodoro
        if let Some(until) = self.pomodoro_until {
            if now >= until {
                match self.pomodoro {
                    Pomodoro::Work => {
                        self.pomodoro = Pomodoro::Break;
                        self.pomodoro_until = Some(now + std::time::Duration::from_secs(5 * 60));
                        self.set_state(State::Box, 5.0);
                        let f = self.event_phrase("pomodoro_descanso", "¡Descanso, mi rey! 5 min");
                        self.say_force(&f, 6.0);
                        self.sound(TONES_POMODORO);
                    }
                    Pomodoro::Break => {
                        self.pomodoro = Pomodoro::Work;
                        self.pomodoro_until = Some(now + std::time::Duration::from_secs(25 * 60));
                        self.vy = -560.0;
                        self.vx = 0.0;
                        self.set_state(State::Fall, 30.0);
                        let f = self.event_phrase("pomodoro_trabajo", "A darle, mi rey: 25 min");
                        self.say_force(&f, 6.0);
                        self.sound(TONES_POMODORO);
                    }
                    Pomodoro::Off => {
                        self.pomodoro_until = None;
                    }
                }
            }
        }
        // --- sueño por inactividad (v1.5.2): solo si el mouse Y
        // el teclado llevan quietos el tiempo configurado (1 min
        // por defecto). Nunca escribiendo, arrastrado, en caída/
        // trepar, jugando ni en modo enfoque.
        let sleep_blocked = self.writing_active
            || self.focus
            || self.paused
            || self.game_until.is_some()
            || matches!(self.state, State::Fall | State::Climb | State::Drag);
        if !self.idle_sleeping
            && self
                .input_idle
                .try_sleep(now_ms, self.cfg.idle_sleep_secs, sleep_blocked)
        {
            self.idle_sleeping = true;
            self.set_state(State::Sleep, 3600.0);
            let f = self.event_phrase("dormir", "Zzz…");
            self.say(&f, 3.0);
        }
        // --- globitos ocasionales (frases editables; 1 de cada 3 veces,
        // una frase según la hora si hay en frases.txt)
        if self.bubble_until.is_none()
            && self.cfg.phrases
            && now >= self.next_phrase
            && !self.idle_sleeping
        {
            let f = if self.rng.pick(3) == 0 {
                let key = time_phrase_key();
                let has = self.phrases_data.events.iter().any(|(k, _)| k == key);
                if has {
                    self.event_phrase(key, "")
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            let f = if f.is_empty() {
                let n = self.phrases_data.random.len();
                self.phrases_data.random[self.rng.pick(n as u64) as usize].clone()
            } else {
                f
            };
            self.say(&f, 3.4);
            let wait = self.rng.range(50.0, 110.0);
            self.next_phrase = now + std::time::Duration::from_secs_f32(wait);
        }

        let prev_x = self.x;
        // avance de frames
        if now.duration_since(self.frame_clock).as_millis() >= self.state.frame_ms() {
            self.frame_clock = now;
            self.frame = self.frame.wrapping_add(1);
        }

        let size = self.cfg.size as f32;
        let min_x = self.work.left as f32;
        let max_x = (self.work.right - self.cfg.size) as f32;
        let ground = self.ground_y();

        match self.state {
            State::Walk | State::Run => {
                let speed = (if self.state == State::Walk {
                    58.0
                } else {
                    165.0
                }) * self.speed_mult();
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                if self.perch_hwnd != 0 && self.state == State::Walk {
                    // Sobre el borde superior de la ventana activa.
                    let mut r = Rect::default();
                    let ok = unsafe {
                        GetForegroundWindow() == self.perch_hwnd
                            && GetWindowRect(self.perch_hwnd, &mut r) != 0
                            && IsIconic(self.perch_hwnd) == 0
                    };
                    if !ok || r.right - r.left < self.cfg.size + 80 {
                        self.end_perch_fall();
                    } else {
                        self.y = self.perch_y(r.top);
                        self.x += dir * speed * dt;
                        let lo = r.left.max(self.work.left) as f32;
                        let hi =
                            (r.right - self.cfg.size).min(self.work.right - self.cfg.size) as f32;
                        if hi <= lo {
                            self.end_perch_fall();
                            self.present();
                            return;
                        }
                        if self.x <= lo || self.x >= hi {
                            self.x = self.x.clamp(lo, hi);
                            self.facing_right = !self.facing_right;
                        }
                    }
                } else {
                    self.x += dir * speed * dt;
                    self.y = ground;
                    if self.x <= min_x || self.x >= max_x {
                        self.x = self.x.clamp(min_x, max_x);
                        // A veces, en vez de voltear, se trepa por el borde.
                        if matches!(self.cfg.mouse_mode, MouseMode::Free | MouseMode::Flee)
                            && self.rng.pick(100) < 38
                        {
                            self.set_state(State::Climb, 30.0);
                        } else {
                            self.facing_right = !self.facing_right;
                        }
                    }
                }
            }
            State::Climb => {
                self.y -= 72.0 * dt;
                let top = self.work.top as f32;
                if self.y <= top {
                    self.y = top;
                    // Se avienta de vuelta al escritorio.
                    self.facing_right = self.x < (self.work.left + self.work.right) as f32 / 2.0;
                    self.vy = 0.0;
                    self.vx = if self.facing_right { 90.0 } else { -90.0 };
                    self.set_state(State::Fall, 30.0);
                }
            }
            State::Fall => {
                if self.landing_timer > 0.0 {
                    // Ya de pie en el piso: pausa breve con el squash
                    // y el polvito antes de idle/caja, sin brinco.
                    self.landing_timer -= dt;
                    self.y = ground;
                    if self.landing_timer <= 0.0 {
                        if self.landing_box {
                            self.set_state(State::Box, 4.5);
                        } else {
                            self.set_state(State::Idle, 2.5);
                        }
                        self.remember_pos();
                    }
                } else {
                    self.fall_phase = (self.fall_phase + dt * self.fall_rate).min(1.0);
                    self.vy += 1500.0 * dt;
                    self.y += self.vy * dt;
                    self.x += self.vx * dt;
                    if self.vx.abs() > 12.0 {
                        self.facing_right = self.vx > 0.0;
                    }
                    // rebote suave en paredes y techo
                    if self.x <= min_x {
                        self.x = min_x;
                        self.vx = self.vx.abs() * 0.55;
                    } else if self.x >= max_x {
                        self.x = max_x;
                        self.vx = -self.vx.abs() * 0.55;
                    }
                    let top = self.work.top as f32;
                    if self.y < top {
                        self.y = top;
                        self.vy = self.vy.abs() * 0.4;
                        // Reestimar el resto de la caída desde el techo.
                        if self.fall_phase < 1.0 {
                            self.fall_rate =
                                (1.0 - self.fall_phase) / self.fall_duration().max(0.12);
                        }
                    }
                    if self.y >= ground {
                        self.y = ground;
                        if self.vy > 430.0 {
                            // rebota y se va calmando: la secuencia vuelve
                            // a recuperación y aterriza de pie en el
                            // siguiente contacto
                            self.squash(-0.085);
                            self.spawn_dust(0.7);
                            self.vy = -self.vy * 0.42;
                            self.vx *= 0.68;
                            self.fall_phase = 0.42;
                            self.fall_rate =
                                (1.0 - self.fall_phase) / self.fall_duration().max(0.12);
                        } else {
                            let impact = (self.vy / 620.0).clamp(0.35, 1.0);
                            self.squash(-0.11 * impact);
                            self.spawn_dust(impact);
                            self.vy = 0.0;
                            self.vx = 0.0;
                            self.fall_phase = 1.0;
                            self.landing_box = self.rng.pick(100) < 35;
                            self.landing_timer = 0.24;
                        }
                    }
                }
            }
            _ => {
                self.y = ground;
                let _ = size;
            }
        }

        // --- modos con el mouse (sobre el piso / barra de tareas)
        let modal = (self.cfg.mouse_mode != MouseMode::Free || self.game_until.is_some())
            && self.perch_hwnd == 0
            && !self.writing_active
            && !self.idle_sleeping
            && !matches!(self.state, State::Climb | State::Fall | State::Drag);
        if modal {
            let center = self.x + size / 2.0;
            let dx = cursor.x as f32 - center;
            let dy = cursor.y as f32 - (self.y + size / 2.0);
            if self.game_until.is_some() {
                // Atrapa a Rayas: huye más rápido y no se trepa.
                self.y = ground;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 460.0 {
                    let away = if dx >= 0.0 { -1.0 } else { 1.0 };
                    self.facing_right = away > 0.0;
                    let sp = 395.0 * self.speed_mult();
                    let nx = self.x + away * sp * dt;
                    if nx <= min_x || nx >= max_x {
                        // En la esquina se escapa pasando junto al cursor.
                        self.facing_right = !self.facing_right;
                        self.x = (self.x - away * sp * dt).clamp(min_x, max_x);
                    } else {
                        self.x = nx;
                    }
                    if self.state != State::Run {
                        self.set_state(State::Run, 3600.0);
                    }
                } else if self.state != State::Idle {
                    self.set_state(State::Idle, 3600.0);
                }
            } else {
                match self.cfg.mouse_mode {
                    MouseMode::Follow => {
                        self.y = ground;
                        if dx.abs() > 74.0
                            && !((dx < 0.0 && self.x <= min_x + 1.0)
                                || (dx > 0.0 && self.x >= max_x - 1.0))
                        {
                            self.facing_right = dx > 0.0;
                            let sp = (dx.abs() * 2.4).clamp(70.0, 300.0) * self.speed_mult();
                            self.x = (self.x + dx.signum() * sp * dt).clamp(min_x, max_x);
                            let want = if sp > 115.0 { State::Run } else { State::Walk };
                            if self.state != want {
                                self.set_state(want, 3600.0);
                            }
                        } else if self.state != State::Idle {
                            self.facing_right = dx >= 0.0;
                            self.set_state(State::Idle, 3600.0);
                        }
                    }
                    MouseMode::Flee => {
                        self.y = ground;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist < 300.0 {
                            let away = if dx >= 0.0 { -1.0 } else { 1.0 };
                            self.facing_right = away > 0.0;
                            let sp = 265.0 * self.speed_mult();
                            let nx = self.x + away * sp * dt;
                            if (nx <= min_x || nx >= max_x) && dist < 170.0 {
                                // acorralado: se trepa por el borde
                                self.x = nx.clamp(min_x, max_x);
                                self.set_state(State::Climb, 30.0);
                            } else {
                                self.x = nx.clamp(min_x, max_x);
                                if self.state != State::Run {
                                    self.set_state(State::Run, 3600.0);
                                }
                            }
                        } else if self.state != State::Idle {
                            self.set_state(State::Idle, 3600.0);
                        }
                    }
                    MouseMode::Watch => {
                        self.y = ground;
                        self.facing_right = dx >= 0.0;
                        if self.state != State::Idle {
                            self.set_state(State::Idle, 3600.0);
                        }
                    }
                    MouseMode::Free => {}
                }
            }
        } else if !self.idle_sleeping
            && !self.writing_active
            && !matches!(self.state, State::Climb | State::Fall)
            && self.state_clock.elapsed().as_secs_f32() >= self.state_duration
        {
            if self.perch_hwnd != 0 {
                self.end_perch_fall();
            } else {
                self.decide_next();
            }
        }
        if matches!(self.state, State::Walk | State::Run) {
            let stride = size * if self.state == State::Walk { 0.28 } else { 0.5 };
            self.gait_phase += (self.x - prev_x).abs() / stride.max(1.0);
        }
        self.clamp_pos();
        self.present();
    }

    fn current_col(&self) -> u32 {
        match self.state {
            State::Box => BOX_SEQUENCE[(self.frame as usize) % BOX_SEQUENCE.len()],
            // Caída: susto/voltereta al inicio, recuperación a mitad
            // y pose de aterrizaje de pie desde el 82% del progreso,
            // mantenida hasta tocar el piso (sin loop). fall_last
            // descarta los frames en clavado de la hoja nueva.
            State::Fall => {
                let last = self.sheet.fall_last;
                // v1.5: en el aire (caída o rebote) nunca el frame
                // final de aterrizaje: ese solo ya en el piso, en
                // la pausa de aterrizaje. Antes se alcanzaba al
                // 82% del progreso y Rayas rebotaba «sentado».
                let airborne = self.landing_timer <= 0.0
                    && self.y < self.ground_y() - self.cfg.size as f32 * 0.06;
                let phase = if airborne {
                    self.fall_phase.min(0.80)
                } else {
                    self.fall_phase
                };
                if phase >= 0.82 || last == 0 {
                    last
                } else {
                    ((phase / 0.82) * last as f32) as u32
                }
            }
            // Arrastrado: forcejeo en loop con los frames de susto,
            // sin llegar a la pose de aterrizaje mientras lo agarran.
            State::Drag => {
                let n = (self.sheet.fall_last.min(3) + 1).max(1);
                self.frame % n
            }
            State::Walk | State::Run => ((self.gait_phase * COLS as f32) as u32) % COLS,
            _ => self.frame % COLS,
        }
    }

    fn bob(&self) -> i32 {
        match self.state {
            State::Idle | State::Write => (self.bob_phase * 2.2).sin().round() as i32,
            State::Sleep => ((self.bob_phase * 1.4).sin() * 1.5).round() as i32,
            State::Walk => {
                ((self.gait_phase * std::f32::consts::TAU * 2.0).sin().abs() * -3.0).round() as i32
            }
            State::Run => {
                ((self.gait_phase * std::f32::consts::TAU * 2.0).sin().abs() * -4.0).round() as i32
            }
            _ => 0,
        }
    }

    /// Squash & stretch sutil: amp negativo al aterrizar (se aplasta),
    /// positivo al saltar (se estira). Dura ~0.32 s con rebote suave.
    fn squash(&mut self, amp: f32) {
        if self.cfg.anim_extra && !self.focus {
            self.squash_amp = amp;
            self.squash_start = Some(Instant::now());
        }
    }

    fn spawn_dust(&mut self, strength: f32) {
        if !self.cfg.anim_extra || self.focus {
            return;
        }
        let size = self.cfg.size as f32;
        let n = (6.0 + strength * 6.0) as usize;
        for _ in 0..n {
            let dir = if self.rng.pick(2) == 0 { -1.0 } else { 1.0 };
            self.particles.push(Particle {
                kind: ParticleKind::Dust,
                x: size * 0.5 + dir * size * self.rng.range(0.05, 0.22),
                y: size * 0.965,
                vx: dir * self.rng.range(24.0, 70.0) * (0.6 + strength),
                vy: -self.rng.range(6.0, 26.0),
                life: 0.0,
                max_life: self.rng.range(0.45, 0.8),
                size: size * self.rng.range(0.016, 0.03),
            });
        }
    }

    fn spawn_hearts(&mut self) {
        if !self.cfg.anim_extra || self.focus {
            return;
        }
        let size = self.cfg.size as f32;
        for i in 0..6 {
            self.particles.push(Particle {
                kind: if i % 2 == 0 {
                    ParticleKind::Heart
                } else {
                    ParticleKind::Star
                },
                x: size * self.rng.range(0.3, 0.7),
                y: size * self.rng.range(0.22, 0.4),
                vx: self.rng.range(-16.0, 16.0),
                vy: -self.rng.range(34.0, 58.0),
                life: 0.0,
                max_life: self.rng.range(0.9, 1.4),
                size: size * 0.045,
            });
        }
    }

    fn spawn_zzz(&mut self) {
        let size = self.cfg.size as f32;
        self.particles.push(Particle {
            kind: ParticleKind::Zzz,
            // Sobre la cabeza (en la fila dormir va a la izquierda,
            // abajo): antes nacía sobre el lomo y muy chica.
            x: size * 0.30,
            y: size * 0.44,
            vx: 11.0,
            vy: -30.0,
            life: 0.0,
            max_life: 2.4,
            size: size * 0.075,
        });
    }

    fn update_particles(&mut self, dt: f32) {
        if self.particles.is_empty() {
            return;
        }
        for pt in self.particles.iter_mut() {
            pt.life += dt;
            pt.x += pt.vx * dt;
            pt.y += pt.vy * dt;
            if pt.kind == ParticleKind::Dust {
                pt.vx *= 1.0 - 3.0 * dt.min(0.05);
                pt.vy -= 14.0 * dt; // el polvito flota un poco
            }
        }
        self.particles.retain(|pt| pt.life < pt.max_life);
    }

    /// Transformación procedural del momento: (escala_x, escala_y, ángulo).
    /// Todo sutil: respiración, inclinación al caminar/correr, estirón al
    /// caer y el squash de aterrizaje/salto. Anclado a los pies.
    fn anim_transform(&mut self) -> (f32, f32, f32) {
        if !self.cfg.anim_extra || self.focus {
            return (1.0, 1.0, 0.0);
        }
        let phase = self.anim_start.elapsed().as_secs_f32();
        let (mut sx, mut sy, mut angle) = (1.0f32, 1.0f32, 0.0f32);
        match self.state {
            State::Idle | State::Write | State::Box => {
                let b = (phase * std::f32::consts::TAU / 3.4).sin();
                sy += 0.011 * b;
                sx -= 0.006 * b;
                if self.dizzy_until.map_or(false, |u| Instant::now() < u) {
                    // Mareado por la sacudida del mouse (v1.5).
                    angle += (phase * 9.0).sin() * 0.07;
                }
            }
            State::Sleep => {
                let b = (phase * std::f32::consts::TAU / 4.6).sin();
                sy += 0.017 * b;
                sx -= 0.009 * b;
            }
            State::Walk | State::Run => {
                let run = self.state == State::Run;
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                let gp = self.gait_phase * std::f32::consts::TAU * 2.0;
                angle += dir * if run { 0.042 } else { 0.02 };
                angle += gp.sin() * 0.013;
                let b = gp.sin().abs();
                sy += if run { 0.02 } else { 0.012 } * b;
                sx -= if run { 0.011 } else { 0.007 } * b;
            }
            State::Fall => {
                let stretch = (self.vy.abs() / 4200.0).clamp(0.0, 0.075);
                sy += stretch;
                sx -= stretch * 0.55;
                angle += (self.vx / 6000.0).clamp(-0.05, 0.05);
                // Balanceo que se apaga al enderezarse: al llegar a
                // la pose de aterrizaje ya va derecho, de pie.
                angle += (self.fall_phase * 9.0).sin() * (1.0 - self.fall_phase) * 0.05;
            }
            State::Drag => {
                sy += 0.028;
                sx -= 0.016;
                angle += (phase * 2.6).sin() * 0.03;
            }
            State::Climb => {
                // Alcance alternado: las hojas generadas suelen traer
                // la misma pose copiada en los 8 frames de trepar.
                // El balanceo de lado a lado, sincronizado con el
                // avance de frames, lee como pata que alcanza y
                // pata que empuja sin deformar el dibujo.
                let b = (self.bob_phase * 7.0).sin();
                sx += 0.01 * b;
                sy -= 0.006 * b;
                angle += b * 0.032;
            }
        }
        if let Some(start) = self.squash_start {
            let t = start.elapsed().as_secs_f32() / 0.34;
            if t >= 1.0 {
                self.squash_start = None;
            } else {
                // pulso con un rebote chico al final, como gelatina discreta
                let k = (std::f32::consts::PI * t).sin() * (1.0 - 0.35 * t)
                    - 0.35 * (2.0 * std::f32::consts::PI * t).sin() * t * (1.0 - t);
                sy += self.squash_amp * k;
                sx -= self.squash_amp * 0.72 * k;
            }
        }
        (
            sx.clamp(0.86, 1.14),
            sy.clamp(0.84, 1.16),
            angle.clamp(-0.09, 0.09),
        )
    }

    /// Dibuja el frame actual en la ventana layered y la mueve.
    fn present(&mut self) {
        // v1.5.1: siempre al frente, igual que el globito. La ventana
        // nace WS_EX_TOPMOST, pero el render normal solo llamaba
        // UpdateLayeredWindow (no toca el orden Z) y el globito sí se
        // reafirmaba con SetWindowPos(HWND_TOPMOST) en cada frase:
        // por eso los mensajes salían sobre las ventanas y Rayas no,
        // cualquier app que se pusiera topmost después lo tapaba.
        // Se reafirma cada ~0.7 s sin activar (no roba el foco al
        // teclear en otras apps) y el globito se vuelve a poner
        // encima de Rayas si está visible.
        if !self.hidden && self.topmost_clock.elapsed().as_millis() >= 700 {
            self.topmost_clock = Instant::now();
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            if self.bubble_until.is_some() {
                self.place_bubble();
            }
        }
        let size = self.cfg.size;
        let row = self.state.row();
        let col = self.current_col();
        let flip = self
            .state
            .flip_mirror(self.facing_right, self.cfg.mouse_mode == MouseMode::Watch);
        let key = (row, col, flip, size);
        // Última red de seguridad: la ventana nunca fuera del área útil,
        // ni por el bob ni por una posición vieja.
        let pos = Point {
            x: (self.x.round() as i32)
                .clamp(self.work.left, (self.work.right - size).max(self.work.left)),
            y: (self.y.round() as i32 + self.bob())
                .clamp(self.work.top, (self.work.bottom - size).max(self.work.top)),
        };
        let key_changed = key != self.rendered_key;
        if key_changed {
            self.rendered_key = key;
            let frame = self.sheet.frame(row, col, size as u32, flip);
            self.alpha_map = frame.pixels().map(|p| p[3]).collect();
            // caché premultiplicada: muestrear así evita halos de color
            let mut premul = frame;
            for p in premul.pixels_mut() {
                let a = p[3] as u32;
                p[0] = ((p[0] as u32 * a + 127) / 255) as u8;
                p[1] = ((p[1] as u32 * a + 127) / 255) as u8;
                p[2] = ((p[2] as u32 * a + 127) / 255) as u8;
            }
            self.base_frame = Some(premul);
        }
        unsafe {
            if !key_changed && !self.cfg.anim_extra {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    pos.x,
                    pos.y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
                // El globito sigue a Rayas también en este camino
                // rápido (v1.5.5), encima de él en orden Z.
                self.follow_bubble();
                return;
            }
            self.ensure_dib(size);
            if self.dib_bits.is_null() || self.base_frame.is_none() {
                return;
            }
            let (sx, sy, angle) = self.anim_transform();
            let sz = size as usize;
            self.compose_buf.clear();
            self.compose_buf.resize(sz * sz * 4, 0);
            // --- sombra suave elíptica bajo los pies (con dither ordenado:
            // se ve suave con alfa por píxel y como semitono donde el
            // compositor recorta el alfa a forma binaria)
            if self.cfg.anim_extra && self.state != State::Climb {
                let h = (self.ground_y() - self.y).max(0.0);
                let shrink = (1.0 - h / (size as f32 * 3.0)).clamp(0.5, 1.0);
                let intensity = 0.44 * (1.0 - h / (size as f32 * 2.4)).clamp(0.3, 1.0);
                let (cx, cy) = (size as f32 * 0.5, size as f32 * 0.985);
                let (rx, ry) = (size as f32 * 0.31 * shrink, size as f32 * 0.032 * shrink);
                const BAYER: [[f32; 4]; 4] = [
                    [0.0, 8.0, 2.0, 10.0],
                    [12.0, 4.0, 14.0, 6.0],
                    [3.0, 11.0, 1.0, 9.0],
                    [15.0, 7.0, 13.0, 5.0],
                ];
                let y0 = ((cy - ry).floor() as i32).max(0);
                let y1 = ((cy + ry).ceil() as i32).min(size - 1);
                let x0 = ((cx - rx).floor() as i32).max(0);
                let x1 = ((cx + rx).ceil() as i32).min(size - 1);
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        let dx = (xx as f32 - cx) / rx;
                        let dy = (yy as f32 - cy) / ry;
                        let d2 = dx * dx + dy * dy;
                        if d2 < 1.0 {
                            let fall = (1.0 - d2) * (1.0 - d2);
                            if fall * intensity > BAYER[(yy & 3) as usize][(xx & 3) as usize] / 16.0
                            {
                                let i = (yy as usize * sz + xx as usize) * 4;
                                self.compose_buf[i + 3] = 150; // negro premultiplicado
                            }
                        }
                    }
                }
            }
            // --- sprite con transformación, muestreo bilineal premultiplicado
            {
                let base = self.base_frame.as_ref().unwrap();
                let (ax, ay) = (size as f32 * 0.5, size as f32 * 0.985);
                // La hoja trae aire bajo las patas: correr el sprite hacia
                // abajo dentro de la ventana para pisar el borde del área
                // útil sin que la ventana se salga de ella.
                let sprite_dy = size as f32 * 0.055;
                // Trepar pegado a la pared sin recorte (v1.5.1): se
                // corre el sprite para que el borde del cuerpo de la
                // fila trepar quede a ~3.5% del borde de la ventana
                // del lado de la pared (derecha sin espejar, izquierda
                // espejado). En hojas centradas lo acerca a la pared;
                // en la bípedo, que ya va pegada, casi no lo mueve y
                // nunca lo saca de la ventana.
                let sprite_dx = if self.state == State::Climb {
                    let edge = self.sheet.climb_max_x;
                    let dx = if flip {
                        (edge - 0.965) * size as f32
                    } else {
                        (0.965 - edge) * size as f32
                    };
                    dx.clamp(-size as f32 * 0.18, size as f32 * 0.18)
                } else {
                    0.0
                };
                // Caminar: en la hoja las patas traseras vienen casi fijas.
                // Balanceo procedural: la pata trasera cercana y la lejana se
                // mueven en contrafase (como al caminar de verdad), con
                // máscara suave para no desgarrar el dibujo.
                // En la hoja integrada las traseras ya alternan en la
                // hoja (v1.3.5) y el balanceo solo deformaba; en la
                // clásica y estilos del usuario se conserva reducido
                // y en fase continua con la marcha.
                let walk_phase = self.gait_phase * std::f32::consts::TAU;
                let leg_amp = if self.state == State::Walk && !self.sheet.walk_edited {
                    size as f32 * 0.028
                } else {
                    0.0
                };
                let smooth = |a: f32, b: f32, x: f32| -> f32 {
                    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                let (sin_a, cos_a) = angle.sin_cos();
                let raw = base.as_raw();
                let sample = |fx: f32, fy: f32, ch: usize| -> f32 {
                    let x0 = fx.floor() as i32;
                    let y0 = fy.floor() as i32;
                    let tx = fx - x0 as f32;
                    let ty = fy - y0 as f32;
                    let mut acc = 0.0f32;
                    for (ox, oy, wgt) in [
                        (0, 0, (1.0 - tx) * (1.0 - ty)),
                        (1, 0, tx * (1.0 - ty)),
                        (0, 1, (1.0 - tx) * ty),
                        (1, 1, tx * ty),
                    ] {
                        let (px, py) = (x0 + ox, y0 + oy);
                        if px >= 0 && py >= 0 && px < size && py < size {
                            acc += raw[(py as usize * sz + px as usize) * 4 + ch] as f32 * wgt;
                        }
                    }
                    acc
                };
                for yy in 0..size {
                    for xx in 0..size {
                        let dx = xx as f32 + 0.5 - ax;
                        let dy = yy as f32 + 0.5 - ay;
                        // rotación inversa y escala inversa
                        let rx = dx * cos_a + dy * sin_a;
                        let ry = -dx * sin_a + dy * cos_a;
                        let mut fx = ax + rx / sx - 0.5 - sprite_dx;
                        let mut fy = ay + ry / sy - 0.5 - sprite_dy;
                        if leg_amp > 0.0 {
                            // Coordenadas sin espejar: atrás = izquierda.
                            let u = if flip {
                                1.0 - (xx as f32 + 0.5) / size as f32
                            } else {
                                (xx as f32 + 0.5) / size as f32
                            };
                            let v = (yy as f32 + 0.5) / size as f32;
                            let y_mask = smooth(0.64, 0.78, v);
                            if y_mask > 0.0 && u < 0.52 {
                                let far = (1.0 - smooth(0.24, 0.32, u)) * smooth(0.02, 0.08, u);
                                let near = smooth(0.24, 0.32, u) * (1.0 - smooth(0.44, 0.52, u));
                                let dir = if flip { -1.0 } else { 1.0 };
                                let swing = walk_phase.sin();
                                // Contrafase: cuando una va adelante, la otra atrás.
                                let dx = dir * leg_amp * swing * (near - far) * y_mask;
                                let lift = size as f32
                                    * 0.016
                                    * y_mask
                                    * (walk_phase.cos().max(0.0) * near
                                        + (-walk_phase.cos()).max(0.0) * far);
                                fx -= dx;
                                fy += lift;
                            }
                        }
                        if fx < -1.0 || fy < -1.0 || fx > size as f32 || fy > size as f32 {
                            continue;
                        }
                        let sa = sample(fx, fy, 3);
                        if sa < 1.0 {
                            continue;
                        }
                        let i = (yy as usize * sz + xx as usize) * 4;
                        let inv = 1.0 - sa / 255.0;
                        // src-over premultiplicado, guardado en BGRA
                        self.compose_buf[i] =
                            (sample(fx, fy, 2) + self.compose_buf[i] as f32 * inv) as u8;
                        self.compose_buf[i + 1] =
                            (sample(fx, fy, 1) + self.compose_buf[i + 1] as f32 * inv) as u8;
                        self.compose_buf[i + 2] =
                            (sample(fx, fy, 0) + self.compose_buf[i + 2] as f32 * inv) as u8;
                        self.compose_buf[i + 3] = (sa + self.compose_buf[i + 3] as f32 * inv) as u8;
                    }
                }
            }
            // --- partículas encima, sin tapar de más
            if self.cfg.anim_extra && !self.particles.is_empty() {
                let particles = std::mem::take(&mut self.particles);
                for pt in &particles {
                    draw_particle(&mut self.compose_buf, sz, pt);
                }
                self.particles = particles;
            }
            let dst = std::slice::from_raw_parts_mut(self.dib_bits, sz * sz * 4);
            dst.copy_from_slice(&self.compose_buf);
            let src_pt = Point { x: 0, y: 0 };
            let sz_pt = Size { cx: size, cy: size };
            let blend = BlendFunction {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: 255,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(
                self.hwnd,
                0,
                &pos,
                &sz_pt,
                self.mem_dc,
                &src_pt,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
        // Ya con Rayas en su posición nueva, el globito lo sigue
        // en el mismo frame y queda encima en orden Z (v1.5.5):
        // caminar, correr, trepar, caer, arrastre y cambio de
        // tamaño pasan todos por present().
        self.follow_bubble();
    }

    unsafe fn ensure_dib(&mut self, size: i32) {
        if self.mem_dc == 0 {
            self.mem_dc = CreateCompatibleDC(0);
        }
        if self.dib_size == size && self.dib != 0 {
            return;
        }
        if self.dib != 0 {
            DeleteObject(self.dib);
            self.dib = 0;
            self.dib_bits = ptr::null_mut();
        }
        let bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: size,
                bi_height: -size, // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                ..Default::default()
            },
            bmi_colors: [0; 3],
        };
        let mut bits: *mut core::ffi::c_void = ptr::null_mut();
        self.dib = CreateDIBSection(self.mem_dc, &bmi, 0, &mut bits, 0, 0);
        self.dib_bits = bits as *mut u8;
        self.dib_size = size;
        if self.dib != 0 {
            SelectObject(self.mem_dc, self.dib);
        }
    }

    fn apply_click_through(&mut self) {
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let new = if self.cfg.click_through {
                ex | WS_EX_TRANSPARENT as isize
            } else {
                ex & !(WS_EX_TRANSPARENT as isize)
            };
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, new);
        }
    }

    fn set_size(&mut self, size: i32) {
        // Mantén los pies donde estaban.
        let ground_before = self.ground_y();
        self.cfg.size = size;
        if (self.y - ground_before).abs() < 2.0 {
            self.y = self.ground_y();
        }
        self.clamp_pos();
        self.rendered_key = (u32::MAX, 0, false, 0);
        save_config(&self.cfg);
        self.present();
    }

    /// Subir/cambiar la plantilla base: valida 8×8, muestra vista
    /// previa animada y solo si el usuario acepta la guarda como
    /// plantilla-base.png (y como estilo guardado con su nombre).
    fn load_custom_sheet(&mut self, path: &Path) {
        match Sheet::from_path(path) {
            Ok(sheet) => {
                let animated = sheet.animated_webp;
                let title = format!(
                    "Vista previa — plantilla de {}",
                    if self.profile.pet_name.trim().is_empty() {
                        "tu mascota"
                    } else {
                        self.profile.pet_name.trim()
                    }
                );
                if !preview_accept(self.hwnd, &title, sheet) {
                    return; // no le latió: se queda como estaba
                }
                let sheet = match take_preview_sheet() {
                    Some(sh) => sh,
                    None => return,
                };
                let _ = std::fs::create_dir_all(app_dir());
                let _ = sheet.save_png(&base_sheet_path());
                let name = sanitize_style_name(path);
                let _ = std::fs::create_dir_all(estilos_dir());
                let dest = estilos_dir().join(format!("{name}.png"));
                if dest != path {
                    let _ = sheet.save_png(&dest);
                }
                self.sheet = sheet;
                self.cfg.custom = false;
                self.cfg.style = String::new();
                save_config(&self.cfg);
                self.seasonal
                    .note_manual_choice(today(), &self.custom_themes);
                self.rendered_key = (u32::MAX, 0, false, 0);
                self.wake_external();
                self.set_state(State::Box, 4.0);
                if animated {
                    self.say_force("Era WebP animado: tomé el primer cuadro como hoja 8×8", 5.0);
                } else {
                    self.say_force("¡Plantilla nueva, {usuario}!", 3.0);
                }
                self.present();
            }
            Err(e) => msg_box(self.hwnd, &e, true),
        }
    }

    /// Cambia a un estilo guardado de estilos\.
    fn apply_style(&mut self, name: &str, path: &Path) {
        match Sheet::from_path(path) {
            Ok(sheet) => {
                let animated = sheet.animated_webp;
                let _ = std::fs::create_dir_all(app_dir());
                let _ = sheet.save_png(&custom_sheet_path());
                self.sheet = sheet;
                self.cfg.custom = true;
                self.cfg.style = name.to_string();
                save_config(&self.cfg);
                self.seasonal
                    .note_manual_choice(today(), &self.custom_themes);
                self.rendered_key = (u32::MAX, 0, false, 0);
                self.perch_hwnd = 0;
                self.wake_external();
                self.set_state(State::Box, 4.0);
                if animated {
                    self.say_force("Era WebP animado: tomé el primer cuadro como hoja 8×8", 5.0);
                } else {
                    self.say_force(&format!("Estilo: {name}"), 2.8);
                }
                self.present();
            }
            Err(e) => msg_box(self.hwnd, &e, true),
        }
    }

    /// Elige a mano una temática (fija o personalizada) como
    /// estilo base: se queda puesta también fuera de su fecha.
    /// Solo si el usuario ya subió su plantilla.
    fn apply_thematic_manual(&mut self, slug: &str, name: &str) {
        match Sheet::from_path(&theme_sheet_path(slug)) {
            Ok(sheet) => {
                self.sheet = sheet;
                self.cfg.custom = true;
                self.cfg.style = seasonal_style_name(slug);
                save_config(&self.cfg);
                self.seasonal.note_manual_choice(today(), &self.custom_themes);
                self.rendered_key = (u32::MAX, 0, false, 0);
                self.perch_hwnd = 0;
                self.wake_external();
                self.set_state(State::Box, 4.0);
                self.say_force(&format!("Temática: {name}"), 2.8);
                self.present();
            }
            Err(_) => msg_box(
                self.hwnd,
                &format!(
                    "Todavía no subes la plantilla de {name}. Ábrela en                      «Estilos y temáticas…», copia su prompt, genera la hoja                      y súbela ahí."
                ),
                false,
            ),
        }
    }

    /// Revisa la fecha y aplica/restaura el tema de temporada
    /// si toca. Devuelve la frase para el globito, si hay.
    /// Se llama al arrancar y en las tareas lentas del tick
    /// (cada 2 s), así el cambio de día con el programa abierto
    /// se detecta solo. El tema automático nunca se guarda en
    /// config: cfg sigue describiendo el estilo del usuario.
    fn check_seasonal(&mut self) -> Option<String> {
        let failed = self.seasonal_failed.clone();
        let customs = self.custom_themes.clone();
        let action = self.seasonal.evaluate(today(), &customs, |slug| {
            theme_sheet_available(slug) && !failed.iter().any(|f| f == slug)
        });
        self.apply_seasonal_action(action)
    }

    fn apply_seasonal_action(&mut self, action: crate::seasonal::SeasonalAction) -> Option<String> {
        use crate::seasonal::SeasonalAction;
        match action {
            SeasonalAction::None => None,
            SeasonalAction::Apply(theme) => {
                match Sheet::from_path(&theme_sheet_path(&theme.slug)) {
                    Ok(sheet) => {
                        self.sheet = sheet;
                        self.rendered_key = (u32::MAX, 0, false, 0);
                        self.present();
                        let key = format!("temporada_{}", theme.slug.replace('-', "_"));
                        Some(self.event_phrase(&key, &theme.greeting))
                    }
                    Err(_) => {
                        // Plantilla temática ilegible: no reintentar
                        // cada 2 s; se queda con el estilo base.
                        self.seasonal.note_apply_failed(&theme.slug);
                        if !self.seasonal_failed.contains(&theme.slug) {
                            self.seasonal_failed.push(theme.slug.clone());
                        }
                        None
                    }
                }
            }
            SeasonalAction::RestoreUserStyle => {
                match load_base_sheet(&self.cfg) {
                    Ok(sheet) => {
                        self.sheet = sheet;
                        self.rendered_key = (u32::MAX, 0, false, 0);
                        self.present();
                        Some("Volví a mi estilo de siempre, {usuario}".to_string())
                    }
                    Err(_) => {
                        // El estilo base se borró o se dañó mientras
                        // traía la temática: sin mascota por defecto
                        // no hay a qué volver; se queda la temática
                        // puesta y se avisa.
                        Some(
                            "Tu plantilla base no se pudo leer, {usuario}:                              revisa «Estilos y temáticas…»"
                                .to_string(),
                        )
                    }
                }
            }
        }
    }

    /// Interruptor «Temáticas automáticas» del menú.
    fn toggle_seasonal(&mut self) {
        self.cfg.seasonal = !self.cfg.seasonal;
        save_config(&self.cfg);
        let failed = self.seasonal_failed.clone();
        let customs = self.custom_themes.clone();
        let action = self
            .seasonal
            .set_enabled(self.cfg.seasonal, today(), &customs, |slug| {
                theme_sheet_available(slug) && !failed.iter().any(|f| f == slug)
            });
        let msg = self.apply_seasonal_action(action);
        match (self.cfg.seasonal, msg) {
            (true, Some(m)) => self.say_force(&m, 4.5),
            (true, None) => self.say_force("Temáticas automáticas activadas, {usuario}", 3.0),
            (false, Some(_)) => self.say_force(
                "Temáticas automáticas apagadas: volví a mi estilo, {usuario}",
                3.4,
            ),
            (false, None) => self.say_force("Temáticas automáticas apagadas, {usuario}", 3.0),
        }
        self.present();
    }

    /// Intenta subirse al borde superior de la ventana activa.
    /// Devuelve true si quedó trepado caminando sobre ella.
    fn try_perch(&mut self) -> bool {
        if !self.cfg.perch_enabled || self.focus || self.game_until.is_some() {
            return false;
        }
        unsafe {
            let fg = GetForegroundWindow();
            if fg == 0 || fg == self.hwnd || fg == self.bubble_hwnd {
                return false;
            }
            if IsWindowVisible(fg) == 0 || IsIconic(fg) != 0 {
                return false;
            }
            let mut cls = vec![0u16; 64];
            let n = GetClassNameW(fg, cls.as_mut_ptr(), cls.len() as i32);
            let class = if n > 0 {
                String::from_utf16_lossy(&cls[..n as usize])
            } else {
                String::new()
            };
            if matches!(
                class.as_str(),
                "Shell_TrayWnd" | "Progman" | "WorkerW" | "VirtualPetByRayas" | "VirtualPetBubble"
            ) {
                return false;
            }
            let mut r = Rect::default();
            if GetWindowRect(fg, &mut r) == 0 {
                return false;
            }
            let size = self.cfg.size;
            // Ventana suficientemente ancha y con el borde superior
            // a una altura donde Rayas quepa y se vea.
            if r.right - r.left < size + 160
                || r.top - size < self.work.top
                || r.top > self.work.bottom - 140
                || r.right - size < self.work.left
                || r.left > self.work.right - size
            {
                return false;
            }
            self.perch_hwnd = fg;
            let lo = r.left.max(self.work.left) as f32;
            let hi = (r.right - size).min(self.work.right - size) as f32;
            if hi <= lo {
                return false;
            }
            self.x = self.x.clamp(lo, hi);
            self.y = self.perch_y(r.top);
            self.facing_right = self.x < (r.left + r.right - size) as f32 / 2.0;
            let d = self.rng.range(6.0, 11.0);
            self.set_state(State::Walk, d);
            true
        }
    }

    fn perch_y(&self, top: i32) -> f32 {
        // Ventana completa sobre el borde de la ventana activa, sin salirse
        // del área útil; el sprite corrido en present() pisa el borde.
        (top - self.cfg.size).max(self.work.top) as f32
    }

    fn end_perch_fall(&mut self) {
        self.perch_hwnd = 0;
        self.vy = 0.0;
        self.vx = if self.facing_right { 110.0 } else { -110.0 };
        self.set_state(State::Fall, 30.0);
    }

    fn start_game(&mut self) {
        self.focus = false;
        self.idle_sleeping = false;
        self.perch_hwnd = 0;
        self.game_hits = 0;
        self.game_until = Some(Instant::now() + std::time::Duration::from_secs(30));
        self.y = self.ground_y();
        self.set_state(State::Run, 3600.0);
        self.say_force("¡Atrápame, mi rey! Tienes 30 segundos", 3.4);
        self.sound(TONES_POMODORO);
        self.present();
    }

    fn end_game(&mut self, completed: bool) {
        self.game_until = None;
        let hits = self.game_hits;
        if hits > self.cfg.game_best {
            self.cfg.game_best = hits;
            save_config(&self.cfg);
        }
        self.set_state(State::Idle, 3.0);
        if completed {
            self.say_force(
                &format!(
                    "¡Tiempo! Me atrapaste {hits} veces, mi rey. Tu marca: {}",
                    self.cfg.game_best
                ),
                6.0,
            );
            self.sound(TONES_POMODORO);
        } else {
            self.say_force(&format!("Juego detenido: {hits} aciertos"), 3.4);
        }
        self.present();
    }

    /// Acierto en el juego: cuenta y Rayas salta lejos.
    fn game_hit(&mut self) {
        self.game_hits += 1;
        let center = self.x + self.cfg.size as f32 / 2.0;
        let cursor = self.cursor();
        let away = if (cursor.x as f32) < center {
            1.0
        } else {
            -1.0
        };
        self.facing_right = away > 0.0;
        self.vx = away * 520.0;
        self.vy = -560.0;
        self.squash(0.08);
        self.spawn_hearts();
        self.set_state(State::Fall, 30.0);
        self.sound(TONES_CLICK);
        self.present();
    }

    /// Borra un estilo guardado de estilos\, con confirmación.
    /// Si era el activo, vuelve a la plantilla base.
    fn delete_style(&mut self, name: &str) {
        let active = self.cfg.custom && self.cfg.style == name;
        let text = if active {
            format!(
                "¿Borrar el estilo «{name}»?\n\nEs el que traes puesto:                  tu mascota volverá a su plantilla base. Esto no se puede deshacer."
            )
        } else {
            format!("¿Borrar el estilo «{name}»?\n\nEsto no se puede deshacer.")
        };
        if !confirm_box(self.hwnd, &text) {
            return;
        }
        let mut removed = false;
        for ext in ["png", "webp"] {
            let path = estilos_dir().join(format!("{name}.{ext}"));
            if path.exists() && std::fs::remove_file(&path).is_ok() {
                removed = true;
            }
        }
        if !removed {
            msg_box(
                self.hwnd,
                &format!("No pude borrar el estilo «{name}»."),
                true,
            );
            return;
        }
        if active {
            self.reset_sheet();
        }
        self.say_force(&format!("Estilo borrado: {name}"), 3.0);
        self.present();
    }

    /// Vuelve a la plantilla base que subió el usuario.
    fn reset_sheet(&mut self) {
        match Sheet::from_path(&base_sheet_path()) {
            Ok(sheet) => {
                self.sheet = sheet;
                self.cfg.custom = false;
                self.cfg.style = String::new();
                save_config(&self.cfg);
                self.seasonal
                    .note_manual_choice(today(), &self.custom_themes);
                self.rendered_key = (u32::MAX, 0, false, 0);
                self.wake_external();
                self.set_state(State::Idle, 3.0);
                self.present();
            }
            Err(e) => msg_box(self.hwnd, &e, true),
        }
    }

    /// Rehacer mascota: vuelve al asistente con los datos actuales.
    /// Si acepta una plantilla nueva, nace la mascota nueva; si
    /// cancela, todo se queda como estaba.
    fn redo_pet(&mut self) {
        // Confirmación antes de rehacer (docs 04/05): basta confirmar,
        // sin respaldo automático; si cancela, todo queda como estaba.
        if !confirm_box(
            self.hwnd,
            "¿Rehacer tu mascota? Vas a pasar otra vez por el asistente (nombre, descripción y plantilla). Si cancelas a mitad, tu mascota actual se queda como está.",
        ) {
            return;
        }
        let profile = self.profile.clone();
        match run_wizard(self.hwnd, profile, true, true) {
            Some((new_profile, new_sheet)) => {
                self.profile = new_profile;
                if let Some(sheet) = new_sheet {
                    let _ = std::fs::create_dir_all(app_dir());
                    let _ = sheet.save_png(&base_sheet_path());
                    self.sheet = sheet;
                    self.cfg.custom = false;
                    self.cfg.style = String::new();
                    save_config(&self.cfg);
                    self.seasonal
                        .note_manual_choice(today(), &self.custom_themes);
                    self.rendered_key = (u32::MAX, 0, false, 0);
                }
                ensure_frases_file();
                self.reload_phrases(true);
                self.wake_external();
                self.set_state(State::Box, 4.0);
                self.say_force("¡Hola, {usuario}! Soy {mascota}", 4.0);
                self.present();
            }
            None => {
                // Canceló: el perfil guardado pudo quedar a medias
                // en el asistente; se restaura el que traía.
                save_profile(&self.profile);
            }
        }
    }
}

// ------------------------------------------------ actualización (v1.2.0)
// Decisión de Leoneel: actualización automática que solo baja y pone
// lo necesario. Revisa GitHub Releases, avisa con globito y en el
// menú, y al aceptar baja SOLO el zip oficial, verifica su SHA-256
// publicado, extrae SOLO el .exe, reemplaza el propio ejecutable y
// se reabre. La guía no viaja. Los datos en %APPDATA% no se tocan.
// Sin telemetría: la petición no lleva datos del usuario, solo el
// User-Agent con nombre/versión del programa. Interruptor en
// Ajustes para apagar la revisión automática.
const WM_UPDATE: u32 = WM_APP + 2;
const UPDATE_API_URL: &str =
    "https://api.github.com/repos/LeoneelSerna/virtual-pet-by-rayas/releases/latest";

enum UpdateOutcome {
    Checked(
        Result<Option<crate::update::ReleaseInfo>, String>,
        bool, // manual: el usuario lo pidió desde el menú
    ),
    Downloaded(Result<(crate::update::ReleaseInfo, Vec<u8>), String>),
}

static UPDATE_RESULT: std::sync::Mutex<Option<UpdateOutcome>> = std::sync::Mutex::new(None);

fn post_update_outcome(hwnd: HWND, outcome: UpdateOutcome) {
    if let Ok(mut slot) = UPDATE_RESULT.lock() {
        *slot = Some(outcome);
    }
    unsafe { PostMessageW(hwnd, WM_UPDATE, 0, 0) };
}

/// GET por HTTPS con WinINet (el TLS y el proxy de Windows, sin
/// dependencias de red propias). Solo https, sin caché y con
/// límite de tamaño. Sigue las redirecciones de descarga de GitHub.
fn https_get(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://") {
        return Err("La dirección de actualización no es https.".to_string());
    }
    unsafe {
        let agent = wide(&format!(
            "VirtualPetByRayas/{}",
            crate::update::CURRENT_VERSION
        ));
        // INTERNET_OPEN_TYPE_PRECONFIG = 0: proxy del sistema.
        let session = InternetOpenW(agent.as_ptr(), 0, ptr::null(), ptr::null(), 0);
        if session == 0 {
            return Err(format!(
                "No pude abrir la conexión de actualización (error {}).",
                GetLastError()
            ));
        }
        let result = (|| {
            let url_w = wide(url);
            let headers = wide("Accept: application/vnd.github+json\r\n");
            // RELOAD | NO_CACHE_WRITE | PRAGMA_NOCACHE: nada de caché,
            // la última release siempre fresca.
            let flags: u32 = 0x8000_0000 | 0x0400_0000 | 0x0000_0100;
            let request = InternetOpenUrlW(
                session,
                url_w.as_ptr(),
                headers.as_ptr(),
                (headers.len() - 1) as u32,
                flags,
                0,
            );
            if request == 0 {
                return Err(format!(
                    "No pude pedir la actualización a GitHub (error {}).",
                    GetLastError()
                ));
            }
            let result = (|| {
                // HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER
                let mut status: u32 = 0;
                let mut status_len = 4u32;
                HttpQueryInfoW(
                    request,
                    19 | 0x2000_0000,
                    &mut status as *mut u32 as *mut core::ffi::c_void,
                    &mut status_len,
                    ptr::null_mut(),
                );
                if status != 200 {
                    return Err(format!(
                        "GitHub respondió {status} al revisar actualizaciones."
                    ));
                }
                let mut body: Vec<u8> = Vec::new();
                let mut buf = vec![0u8; 16 * 1024];
                loop {
                    let mut read: u32 = 0;
                    if InternetReadFile(
                        request,
                        buf.as_mut_ptr() as *mut core::ffi::c_void,
                        buf.len() as u32,
                        &mut read,
                    ) == 0
                    {
                        return Err(format!(
                            "Se cortó la descarga de la actualización (error {}).",
                            GetLastError()
                        ));
                    }
                    if read == 0 {
                        break;
                    }
                    if body.len() + read as usize > max_bytes {
                        return Err(
                            "La respuesta de GitHub es demasiado grande; no actualizo.".to_string()
                        );
                    }
                    body.extend_from_slice(&buf[..read as usize]);
                }
                Ok(body)
            })();
            InternetCloseHandle(request);
            result
        })();
        InternetCloseHandle(session);
        result
    }
}

fn check_latest_release() -> Result<Option<crate::update::ReleaseInfo>, String> {
    let json = https_get(UPDATE_API_URL, 1024 * 1024)?;
    let json = String::from_utf8_lossy(&json);
    let current = crate::update::parse_version(crate::update::CURRENT_VERSION).unwrap_or((0, 0, 0));
    crate::update::parse_latest_release(&json, current)
}

/// Baja el zip oficial, verifica su SHA-256 publicado y extrae
/// solo el .exe. Si algo no cuadra, error y no se toca nada.
fn download_update_exe(info: &crate::update::ReleaseInfo) -> Result<Vec<u8>, String> {
    let sha_text = https_get(&info.sha_url, 4096)?;
    let expected =
        crate::update::parse_sha256_file(&String::from_utf8_lossy(&sha_text), &info.zip_name)?;
    let zip = https_get(&info.zip_url, 32 * 1024 * 1024)?;
    let actual = crate::update::sha256_hex(&zip);
    if actual != expected {
        return Err(
            "El zip bajado no coincide con su SHA-256 publicado; no actualizo.".to_string(),
        );
    }
    crate::update::extract_exe_from_zip(&zip)
}

fn spawn_update_check(hwnd: HWND, manual: bool, delay_secs: u64) {
    std::thread::spawn(move || {
        if delay_secs > 0 {
            std::thread::sleep(std::time::Duration::from_secs(delay_secs));
        }
        let result = check_latest_release();
        post_update_outcome(hwnd, UpdateOutcome::Checked(result, manual));
    });
}

fn spawn_update_download(hwnd: HWND, info: crate::update::ReleaseInfo) {
    std::thread::spawn(move || {
        let result = download_update_exe(&info).map(|exe| (info, exe));
        post_update_outcome(hwnd, UpdateOutcome::Downloaded(result));
    });
}

/// Pide confirmación y arranca la descarga de la versión nueva.
fn start_update_download(app: &mut App, info: crate::update::ReleaseInfo) {
    if app.update_busy {
        return;
    }
    let text = format!(
        "Hay una versión nueva: {} (tienes v{}).\n\n¿Actualizo ahora? Solo bajo el zip oficial de GitHub, verifico su huella y reemplazo el programa. Tu mascota y tus datos se quedan como están.",
        info.version_label(),
        crate::update::CURRENT_VERSION
    );
    if !confirm_box(app.hwnd, &text) {
        return;
    }
    app.update_busy = true;
    app.say_force("Bajando la actualización…", 4.0);
    spawn_update_download(app.hwnd, info);
}

/// Reemplaza el propio .exe por el nuevo ya verificado y se reabre.
/// Windows deja renombrar el ejecutable en uso: el actual pasa a
/// respaldo `.old`, el nuevo toma su nombre y se lanza con
/// `--actualizado` (espera a que este proceso suelte el mutex y
/// borra el respaldo al arrancar bien). Si algo falla antes de
/// lanzar, se revierte y la instalación queda como estaba.
fn apply_update(app: &mut App, info: &crate::update::ReleaseInfo, exe: &[u8]) {
    let current = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => {
            msg_box(
                app.hwnd,
                "No pude ubicar el programa para actualizarlo. Tu mascota sigue como estaba.",
                true,
            );
            return;
        }
    };
    let dir = current
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let name = current
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| crate::update::EXE_NAME.to_string());
    let new_path = dir.join(format!(".{name}.new"));
    let old_path = dir.join(format!(".{name}.old"));
    let fail = |app: &App, why: &str| {
        msg_box(
            app.hwnd,
            &format!(
                "No pude actualizar: {why}\nTu mascota sigue como estaba, con la v{}.",
                crate::update::CURRENT_VERSION
            ),
            true,
        );
    };
    if std::fs::write(&new_path, exe).is_err() {
        fail(app, "no pude escribir el programa nuevo junto al actual (¿carpeta sin permiso de escritura?).");
        return;
    }
    let _ = std::fs::remove_file(&old_path);
    if std::fs::rename(&current, &old_path).is_err() {
        let _ = std::fs::remove_file(&new_path);
        fail(app, "no pude apartar el programa actual.");
        return;
    }
    if std::fs::rename(&new_path, &current).is_err() {
        let _ = std::fs::rename(&old_path, &current);
        let _ = std::fs::remove_file(&new_path);
        fail(app, "no pude poner el programa nuevo en su lugar.");
        return;
    }
    match std::process::Command::new(&current)
        .arg("--actualizado")
        .spawn()
    {
        Ok(_) => {
            app.say_force(
                &format!("¡Listo! Me reabro en la {}…", info.version_label()),
                3.0,
            );
            app.remember_pos();
            unsafe { DestroyWindow(app.hwnd) };
        }
        Err(_) => {
            // Revertir: fuera el nuevo, de vuelta el de siempre.
            let _ = std::fs::rename(&current, &new_path);
            let _ = std::fs::rename(&old_path, &current);
            let _ = std::fs::remove_file(&new_path);
            fail(app, "el programa nuevo no quiso abrir.");
        }
    }
}

/// Al arrancar tras actualizar bien, borra el respaldo `.old`.
fn cleanup_update_backup() {
    if let Ok(current) = std::env::current_exe() {
        if let (Some(dir), Some(name)) = (current.parent(), current.file_name()) {
            let old = dir.join(format!(".{}.old", name.to_string_lossy()));
            let _ = std::fs::remove_file(old);
        }
    }
}

fn handle_update_outcome(app: &mut App) {
    let outcome = UPDATE_RESULT.lock().ok().and_then(|mut slot| slot.take());
    let Some(outcome) = outcome else { return };
    match outcome {
        UpdateOutcome::Checked(Ok(Some(info)), manual) => {
            app.update_busy = false;
            app.update_available = Some(info.clone());
            if manual {
                start_update_download(app, info);
            } else {
                app.say_force(
                    &format!(
                        "Hay versión nueva {}: clic derecho → Ajustes → Actualizar",
                        info.version_label()
                    ),
                    6.0,
                );
            }
        }
        UpdateOutcome::Checked(Ok(None), manual) => {
            app.update_busy = false;
            app.update_available = None;
            if manual {
                app.say_force(
                    &format!(
                        "Ya tienes la última versión, v{}",
                        crate::update::CURRENT_VERSION
                    ),
                    3.5,
                );
            }
        }
        UpdateOutcome::Checked(Err(e), manual) => {
            app.update_busy = false;
            // La revisión automática falla en silencio (sin conexión,
            // GitHub caído): la mascota no molesta por eso.
            if manual {
                msg_box(
                    app.hwnd,
                    &format!("No pude revisar actualizaciones: {e}"),
                    true,
                );
            }
        }
        UpdateOutcome::Downloaded(Ok((info, exe))) => {
            app.update_busy = false;
            apply_update(app, &info, &exe);
        }
        UpdateOutcome::Downloaded(Err(e)) => {
            app.update_busy = false;
            msg_box(
                app.hwnd,
                &format!("No pude actualizar: {e}\nTu mascota sigue como estaba."),
                true,
            );
        }
    }
}

// ------------------------------------------------------------------ menús
fn show_menu(app: &mut App, x: i32, y: i32) {
    // Menú compacto en 4 grupos (doc 02, aprobado por Leoneel):
    // Mascota / Estilos y temáticas / Herramientas / Ajustes, más
    // Pausar/Reanudar y Salir. Solo texto, marcas ✓/○ en los
    // interruptores y ✓ del sistema en opciones excluyentes.
    // Ninguna función de la v1.0.0 se pierde: solo se reagrupa.
    unsafe {
        fn add_to(menu: HMENU, flags: u32, id: usize, label: &str) {
            let w = wide(label);
            unsafe { AppendMenuW(menu, flags, id, w.as_ptr()) };
        }
        fn sub_of(parent: HMENU, label: &str) -> HMENU {
            unsafe {
                let sub = CreatePopupMenu();
                let w = wide(label);
                AppendMenuW(parent, MF_POPUP, sub as usize, w.as_ptr());
                sub
            }
        }
        fn toggle(menu: HMENU, id: usize, on: bool, label: &str) {
            add_to(
                menu,
                MF_STRING,
                id,
                &format!("{} {label}", if on { "✓" } else { "○" }),
            );
        }
        fn radio(menu: HMENU, id: usize, on: bool, label: &str) {
            add_to(menu, MF_STRING | if on { MF_CHECKED } else { 0 }, id, label);
        }

        let menu = CreatePopupMenu();
        let pet_label = if app.profile.pet_name.trim().is_empty() {
            "tu mascota".to_string()
        } else {
            app.profile.pet_name.trim().to_string()
        };
        add_to(
            menu,
            MF_STRING | MF_GRAYED,
            0,
            &format!("{pet_label} — Virtual Pet - By Rayas"),
        );
        add_to(menu, MF_SEPARATOR, 0, "");
        let seasonal_active = app.seasonal.active_slug().map(|v| v.to_string());

        // --- Mascota
        {
            let g = sub_of(menu, "Mascota");
            add_to(g, MF_STRING, CMD_CALL, "Llamar junto al cursor\tCtrl+Alt+R");
            add_to(
                g,
                MF_STRING,
                CMD_HIDE,
                if app.hidden {
                    "Mostrar\tCtrl+Alt+H"
                } else {
                    "Esconder\tCtrl+Alt+H"
                },
            );
            add_to(g, MF_SEPARATOR, 0, "");
            add_to(
                g,
                MF_STRING
                    | if app.cfg.custom || seasonal_active.is_some() {
                        0
                    } else {
                        MF_GRAYED
                    },
                CMD_DEFAULT,
                "Volver a mi plantilla base",
            );
            add_to(
                g,
                MF_STRING,
                CMD_UPLOAD,
                "Cambiar plantilla base (subir PNG/WebP)…",
            );
            add_to(
                g,
                MF_STRING,
                CMD_COPY_BASE_PROMPT,
                "Copiar prompt de la plantilla base",
            );
            add_to(g, MF_SEPARATOR, 0, "");
            add_to(g, MF_STRING, CMD_REDO, "Rehacer mascota…");
        }

        // --- Estilos y temáticas
        {
            let g = sub_of(menu, "Estilos y temáticas");
            add_to(g, MF_STRING, CMD_THEMES, "Estilos y temáticas…");
            toggle(
                g,
                CMD_SEASONAL_TOGGLE,
                app.cfg.seasonal,
                "Temáticas automáticas",
            );
            add_to(g, MF_SEPARATOR, 0, "");
            let styles = list_styles();
            let base_showing = seasonal_active.is_none();
            {
                let elegir = sub_of(g, "Elegir estilo");
                radio(
                    elegir,
                    CMD_DEFAULT,
                    base_showing && !app.cfg.custom,
                    "Mi plantilla base",
                );
                for (i, (name, _)) in styles.iter().enumerate() {
                    let checked = base_showing && app.cfg.custom && &app.cfg.style == name;
                    radio(elegir, CMD_STYLE_BASE + i, checked, name);
                }
                let tsub = sub_of(elegir, "Temáticas");
                for (i, theme) in crate::seasonal::THEMES.iter().enumerate() {
                    let has_sheet = theme_sheet_available(theme.slug);
                    let checked = seasonal_active.as_deref() == Some(theme.slug)
                        || (base_showing
                            && app.cfg.custom
                            && app.cfg.style == seasonal_style_name(theme.slug));
                    let label = if has_sheet {
                        theme.name.to_string()
                    } else {
                        format!("{} (sin plantilla)", theme.name)
                    };
                    add_to(
                        tsub,
                        MF_STRING
                            | if checked { MF_CHECKED } else { 0 }
                            | if has_sheet { 0 } else { MF_GRAYED },
                        CMD_SEASONAL_BASE + i,
                        &label,
                    );
                }
                for (j, theme) in app.custom_themes.iter().enumerate() {
                    let has_sheet = theme_sheet_available(&theme.slug);
                    let checked = seasonal_active.as_deref() == Some(theme.slug.as_str())
                        || (base_showing
                            && app.cfg.custom
                            && app.cfg.style == seasonal_style_name(&theme.slug));
                    let label = if has_sheet {
                        theme.name.clone()
                    } else {
                        format!("{} (sin plantilla)", theme.name)
                    };
                    add_to(
                        tsub,
                        MF_STRING
                            | if checked { MF_CHECKED } else { 0 }
                            | if has_sheet { 0 } else { MF_GRAYED },
                        CMD_SEASONAL_BASE + crate::seasonal::THEMES.len() + j,
                        &label,
                    );
                }
            }
            if styles.is_empty() {
                add_to(
                    g,
                    MF_STRING | MF_GRAYED,
                    0,
                    "Borrar estilo (no hay guardados)",
                );
            } else {
                let borrar = sub_of(g, "Borrar estilo");
                for (i, (name, _)) in styles.iter().enumerate() {
                    add_to(borrar, MF_STRING, CMD_DELETE_STYLE_BASE + i, name);
                }
            }
        }

        // --- Herramientas
        {
            let g = sub_of(menu, "Herramientas");
            let pomodoro_label = match (app.pomodoro, app.pomodoro_until) {
                (Pomodoro::Work, Some(u)) => format!(
                    "Pomodoro: trabajando ({}:{:02}) — detener",
                    u.saturating_duration_since(Instant::now()).as_secs() / 60,
                    u.saturating_duration_since(Instant::now()).as_secs() % 60
                ),
                (Pomodoro::Break, Some(u)) => format!(
                    "Pomodoro: descanso ({}:{:02}) — detener",
                    u.saturating_duration_since(Instant::now()).as_secs() / 60,
                    u.saturating_duration_since(Instant::now()).as_secs() % 60
                ),
                _ => "Pomodoro 25/5: iniciar".to_string(),
            };
            add_to(g, MF_STRING, CMD_POMODORO, &pomodoro_label);
            {
                let label = if app.reminders.is_empty() {
                    "Recordatorios".to_string()
                } else {
                    format!("Recordatorios ({})", app.reminders.len())
                };
                let sub = sub_of(g, &label);
                add_to(sub, MF_STRING, CMD_REM_5, "En 5 minutos");
                add_to(sub, MF_STRING, CMD_REM_15, "En 15 minutos");
                add_to(sub, MF_STRING, CMD_REM_30, "En 30 minutos");
                add_to(sub, MF_STRING, CMD_REM_60, "En 1 hora");
                add_to(sub, MF_STRING, CMD_REM_CUSTOM, "Personalizado…");
                if !app.reminders.is_empty() {
                    add_to(sub, MF_SEPARATOR, 0, "");
                    let now = now_unix();
                    for (i, r) in app.reminders.iter().take(20).enumerate() {
                        let mins = ((r.due_unix - now).max(0) + 59) / 60;
                        let txt: String = r.text.chars().take(36).collect();
                        let label = if mins <= 1 {
                            format!("Cancelar: ya casi — {txt}")
                        } else if mins < 60 {
                            format!("Cancelar: en {mins} min — {txt}")
                        } else {
                            format!(
                                "Cancelar: en {} h {:02} min — {}",
                                mins / 60,
                                mins % 60,
                                txt
                            )
                        };
                        add_to(sub, MF_STRING, CMD_REM_CANCEL_BASE + i, &label);
                    }
                    add_to(sub, MF_STRING, CMD_REM_CANCEL_ALL, "Cancelar todos");
                }
            }
            add_to(g, MF_STRING, CMD_NOTE, "Nota rápida…");
            add_to(g, MF_STRING, CMD_OPEN_NOTES, "Abrir notas");
            let hoy = if app.cfg.water_day == today_key() {
                app.cfg.water_count
            } else {
                0
            };
            add_to(g, MF_STRING, CMD_WATER, &format!("Tomé agua (hoy: {hoy})"));
            {
                let sub = sub_of(g, "Lanzador rápido");
                add_to(sub, MF_STRING, CMD_LAUNCH_NOTEPAD, "Bloc de notas");
                add_to(sub, MF_STRING, CMD_LAUNCH_CALC, "Calculadora");
                add_to(
                    sub,
                    MF_STRING,
                    CMD_LAUNCH_EXPLORER,
                    "Explorador de archivos",
                );
            }
            toggle(g, CMD_FOCUS, app.focus, "Modo enfoque (quieto y callado)");
            let game_label = if app.game_until.is_some() {
                format!("Atrapa a {pet_label}: {} aciertos — detener", app.game_hits)
            } else if app.cfg.game_best > 0 {
                format!(
                    "Atrapa a {pet_label} (30 s) — tu marca: {}",
                    app.cfg.game_best
                )
            } else {
                format!("Atrapa a {pet_label} (30 s)")
            };
            add_to(g, MF_STRING, CMD_GAME, &game_label);
            add_to(g, MF_STRING, CMD_STATS, "Estadísticas de hoy");
        }

        // --- Ajustes
        {
            let g = sub_of(menu, "Ajustes");
            {
                let sub = sub_of(g, "Tamaño");
                radio(sub, CMD_SIZE_XS, app.cfg.size == 96, "Mini");
                radio(sub, CMD_SIZE_S, app.cfg.size == 128, "Pequeño");
                radio(sub, CMD_SIZE_M, app.cfg.size == 192, "Mediano");
                radio(sub, CMD_SIZE_L, app.cfg.size == 256, "Grande");
                radio(sub, CMD_SIZE_XL, app.cfg.size == 320, "Gigante");
            }
            {
                let sub = sub_of(g, "Modo con el mouse");
                let m = app.cfg.mouse_mode;
                radio(
                    sub,
                    CMD_MODE_FREE,
                    m == MouseMode::Free,
                    "Libre (como siempre)",
                );
                radio(
                    sub,
                    CMD_MODE_FOLLOW,
                    m == MouseMode::Follow,
                    "Seguir el cursor",
                );
                radio(sub, CMD_MODE_FLEE, m == MouseMode::Flee, "Huir del cursor");
                radio(
                    sub,
                    CMD_MODE_WATCH,
                    m == MouseMode::Watch,
                    "Sentarse a ver el cursor",
                );
            }
            {
                let sub = sub_of(g, "Velocidad");
                radio(sub, CMD_SPEED_SLOW, app.cfg.speed_pct == 60, "Lento");
                radio(sub, CMD_SPEED_NORMAL, app.cfg.speed_pct == 100, "Normal");
                radio(sub, CMD_SPEED_FAST, app.cfg.speed_pct == 160, "Rápido");
            }
            {
                let sub = sub_of(g, "Dormir sin mouse ni teclado");
                let v = app.cfg.idle_sleep_secs;
                radio(sub, CMD_IDLE_OFF, v == 0, "Nunca");
                radio(sub, CMD_IDLE_1, v == 60, "Tras 1 minuto");
                radio(sub, CMD_IDLE_2, v == 120, "Tras 2 minutos");
                radio(sub, CMD_IDLE_5, v == 300, "Tras 5 minutos");
            }
            add_to(g, MF_SEPARATOR, 0, "");
            toggle(
                g,
                CMD_TYPE_WRITE,
                app.cfg.type_write,
                "Escribir cuando tecleas",
            );
            toggle(
                g,
                CMD_MOUSE_REACTIONS,
                app.cfg.mouse_reactions,
                "Reacciones al mouse (mareo y susto)",
            );
            toggle(g, CMD_PHRASES, app.cfg.phrases, "Globitos con frases");
            add_to(g, MF_STRING, CMD_EDIT_PHRASES, "Editar frases…");
            add_to(g, MF_STRING, CMD_RELOAD_PHRASES, "Recargar frases");
            add_to(g, MF_SEPARATOR, 0, "");
            {
                let sub = sub_of(g, "Aviso para estirarse");
                let v = app.cfg.stretch_mins;
                radio(sub, CMD_STRETCH_OFF, v == 0, "Nunca");
                radio(sub, CMD_STRETCH_30, v == 30, "Cada 30 minutos");
                radio(sub, CMD_STRETCH_45, v == 45, "Cada 45 minutos");
                radio(sub, CMD_STRETCH_60, v == 60, "Cada hora");
            }
            toggle(
                g,
                CMD_ANIM_EXTRA,
                app.cfg.anim_extra,
                "Animaciones extra (sombra, partículas, rebote)",
            );
            toggle(
                g,
                CMD_PERCH,
                app.cfg.perch_enabled,
                "Subirse a la ventana activa",
            );
            toggle(g, CMD_SOUNDS, app.cfg.sounds, "Soniditos");
            toggle(g, CMD_AUTOSTART, app.cfg.autostart, "Arrancar con Windows");
            toggle(
                g,
                CMD_CLICKTHROUGH,
                app.cfg.click_through,
                "Atravesar clics",
            );
            add_to(g, MF_SEPARATOR, 0, "");
            toggle(
                g,
                CMD_UPDATE_AUTO,
                app.cfg.auto_update,
                "Revisar actualizaciones solo",
            );
            let update_label = match &app.update_available {
                Some(info) => format!("Actualizar a {}…", info.version_label()),
                None => "Buscar actualización…".to_string(),
            };
            add_to(
                g,
                MF_STRING | if app.update_busy { MF_GRAYED } else { 0 },
                CMD_UPDATE_CHECK,
                &update_label,
            );
            add_to(g, MF_SEPARATOR, 0, "");
            add_to(g, MF_STRING, CMD_OPEN_FOLDER, "Carpeta de ajustes");
        }

        add_to(menu, MF_SEPARATOR, 0, "");
        add_to(
            menu,
            MF_STRING,
            CMD_PAUSE,
            if app.paused {
                "Reanudar\tCtrl+Alt+P"
            } else {
                "Pausar\tCtrl+Alt+P"
            },
        );
        add_to(menu, MF_STRING, CMD_EXIT, "Salir");

        SetForegroundWindow(app.hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD,
            x,
            y,
            0,
            app.hwnd,
            ptr::null(),
        );
        DestroyMenu(menu);
        PostMessageW(app.hwnd, 0, 0, 0); // WM_NULL, para que el menú cierre bien
        if cmd > 0 {
            handle_command(app, cmd as usize);
        }
    }
}

fn handle_command(app: &mut App, cmd: usize) {
    match cmd {
        CMD_CALL => {
            app.hidden = false;
            unsafe { ShowWindow(app.hwnd, SW_SHOWNOACTIVATE) };
            let pt = app.cursor();
            app.x = (pt.x - app.cfg.size / 2) as f32;
            app.y = app.ground_y();
            app.x = app
                .x
                .clamp(app.work.left as f32, (app.work.right - app.cfg.size) as f32);
            app.vx = 0.0;
            app.vy = 0.0;
            app.idle_sleeping = false;
            app.set_state(State::Idle, 2.5);
            app.remember_pos();
            app.present();
            let f = app.event_phrase("llamado", "¿Me llamaste, mi rey?");
            app.say(&f, 2.8);
        }
        CMD_HIDE => {
            app.hidden = !app.hidden;
            unsafe {
                if app.hidden {
                    app.hide_bubble();
                    ShowWindow(app.hwnd, SW_HIDE);
                } else {
                    ShowWindow(app.hwnd, SW_SHOWNOACTIVATE);
                    app.present();
                }
            }
        }
        CMD_UPLOAD => {
            if let Some(path) = pick_sheet(app.hwnd) {
                app.load_custom_sheet(&path);
            }
        }
        CMD_DEFAULT => app.reset_sheet(),
        CMD_THEMES => open_themes_window(app),
        CMD_REDO => app.redo_pet(),
        CMD_COPY_BASE_PROMPT => {
            let prompt = crate::prompt::base_prompt(&app.profile);
            let _ = std::fs::create_dir_all(app_dir());
            let _ = std::fs::write(prompt_path(), &prompt);
            if copy_to_clipboard(app.hwnd, &prompt) {
                app.say_force("Prompt copiado, {usuario}", 3.0);
            } else {
                msg_box(app.hwnd, "No pude copiar el prompt. Quedó guardado en prompt.txt en la carpeta de ajustes.", true);
            }
        }
        CMD_SEASONAL_TOGGLE => app.toggle_seasonal(),
        c if (CMD_SEASONAL_BASE..CMD_SEASONAL_BASE + crate::seasonal::THEMES.len() + 64)
            .contains(&c) =>
        {
            let i = c - CMD_SEASONAL_BASE;
            if i < crate::seasonal::THEMES.len() {
                let theme = &crate::seasonal::THEMES[i];
                app.apply_thematic_manual(theme.slug, theme.name);
            } else if let Some(theme) = app
                .custom_themes
                .get(i - crate::seasonal::THEMES.len())
                .cloned()
            {
                app.apply_thematic_manual(&theme.slug, &theme.name);
            }
        }
        CMD_SIZE_XS => app.set_size(96),
        CMD_SIZE_S => app.set_size(128),
        CMD_SIZE_M => app.set_size(192),
        CMD_SIZE_L => app.set_size(256),
        CMD_SIZE_XL => app.set_size(320),
        CMD_MODE_FREE | CMD_MODE_FOLLOW | CMD_MODE_FLEE | CMD_MODE_WATCH => {
            app.cfg.mouse_mode = match cmd {
                CMD_MODE_FOLLOW => MouseMode::Follow,
                CMD_MODE_FLEE => MouseMode::Flee,
                CMD_MODE_WATCH => MouseMode::Watch,
                _ => MouseMode::Free,
            };
            app.idle_sleeping = false;
            app.set_state(State::Idle, 2.5);
            app.remember_pos();
            app.present();
        }
        CMD_IDLE_OFF | CMD_IDLE_1 | CMD_IDLE_2 | CMD_IDLE_5 => {
            app.cfg.idle_sleep_secs = match cmd {
                CMD_IDLE_1 => 60,
                CMD_IDLE_5 => 300,
                CMD_IDLE_OFF => 0,
                _ => 120,
            };
            app.idle_sleeping = false;
            app.last_cursor_move = Instant::now();
            let ms = app.now_ms();
            app.input_idle.note_activity(ms);
            save_config(&app.cfg);
        }
        CMD_SPEED_SLOW | CMD_SPEED_NORMAL | CMD_SPEED_FAST => {
            app.cfg.speed_pct = match cmd {
                CMD_SPEED_SLOW => 60,
                CMD_SPEED_FAST => 160,
                _ => 100,
            };
            save_config(&app.cfg);
        }
        CMD_TYPE_WRITE => {
            app.cfg.type_write = !app.cfg.type_write;
            if !app.cfg.type_write {
                app.typing.reset();
                app.writing_active = false;
                if app.state == State::Write {
                    app.set_state(State::Idle, 2.0);
                }
            }
            save_config(&app.cfg);
            app.say_force(
                if app.cfg.type_write {
                    "Escribo contigo cuando teclees, mi rey"
                } else {
                    "Ya no escribo cuando tecleas"
                },
                3.0,
            );
            app.present();
        }
        CMD_MOUSE_REACTIONS => {
            app.cfg.mouse_reactions = !app.cfg.mouse_reactions;
            save_config(&app.cfg);
            app.say_force(
                if app.cfg.mouse_reactions {
                    "Reacciones al mouse activadas"
                } else {
                    "Reacciones al mouse apagadas"
                },
                2.6,
            );
        }
        CMD_PHRASES => {
            app.cfg.phrases = !app.cfg.phrases;
            if !app.cfg.phrases {
                app.hide_bubble();
            }
            save_config(&app.cfg);
            if app.cfg.phrases {
                let f = app.event_phrase("despertar", "¿Qué onda, mi rey?");
                app.say(&f, 3.0);
            }
        }
        CMD_POMODORO => {
            if app.pomodoro == Pomodoro::Off {
                app.pomodoro = Pomodoro::Work;
                app.pomodoro_until = Some(Instant::now() + std::time::Duration::from_secs(25 * 60));
                let f = app.event_phrase("pomodoro_trabajo", "A darle, mi rey: 25 min");
                app.say_force(&f, 4.0);
                app.sound(TONES_SOFT);
            } else {
                app.pomodoro = Pomodoro::Off;
                app.pomodoro_until = None;
                app.say_force("Pomodoro detenido", 2.6);
            }
        }
        CMD_AUTOSTART => {
            let want = !app.cfg.autostart;
            if set_autostart(want) {
                app.cfg.autostart = want;
                save_config(&app.cfg);
                app.say(
                    if want {
                        "Arranco con Windows"
                    } else {
                        "Ya no arranco solo"
                    },
                    3.0,
                );
            } else {
                msg_box(app.hwnd, "No pude cambiar el arranque con Windows.", true);
            }
        }
        CMD_REM_5 => app.add_reminder(5, String::new()),
        CMD_REM_15 => app.add_reminder(15, String::new()),
        CMD_REM_30 => app.add_reminder(30, String::new()),
        CMD_REM_60 => app.add_reminder(60, String::new()),
        CMD_REM_CUSTOM => {
            if let Some((text, mins)) = prompt_dialog(
                app,
                "Recordatorio",
                "¿Qué te recuerdo?",
                "¡Recordatorio!",
                true,
                "Poner recordatorio",
            ) {
                app.add_reminder(mins.unwrap_or(15), text);
            }
        }
        CMD_REM_CANCEL_ALL => {
            app.reminders.clear();
            save_reminders(&app.reminders);
            app.say_force("Recordatorios cancelados", 2.6);
        }
        c if (CMD_REM_CANCEL_BASE..CMD_REM_CANCEL_BASE + 20).contains(&c) => {
            let i = c - CMD_REM_CANCEL_BASE;
            if i < app.reminders.len() {
                let r = app.reminders.remove(i);
                save_reminders(&app.reminders);
                app.say_force(&format!("Cancelado: {}", r.text), 2.6);
            }
        }
        CMD_NOTE => {
            if let Some((text, _)) = prompt_dialog(
                app,
                "Nota rápida",
                "¿Qué apunto?",
                "",
                false,
                "Guardar nota",
            ) {
                if text.trim().is_empty() {
                    app.say_force("Nota vacía, no guardé nada", 2.6);
                } else if append_note(&text) {
                    app.say_force("Nota guardada, mi rey", 2.8);
                    app.sound(TONES_SOFT);
                } else {
                    msg_box(app.hwnd, "No pude guardar la nota.", true);
                }
            }
        }
        CMD_OPEN_NOTES => {
            let _ = std::fs::create_dir_all(app_dir());
            if !notas_path().exists() {
                let _ = std::fs::write(notas_path(), "# Notas de tu mascota\n");
            }
            shell_open(
                "notepad.exe",
                Some(&format!("\"{}\"", notas_path().display())),
            );
        }
        CMD_WATER => {
            let hoy = today_key();
            if app.cfg.water_day != hoy {
                app.cfg.water_day = hoy;
                app.cfg.water_count = 0;
            }
            app.cfg.water_count += 1;
            let n = app.cfg.water_count;
            save_config(&app.cfg);
            app.say_force(
                &format!(
                    "¡Eso, mi rey! Van {n} vaso{} de agua hoy",
                    if n == 1 { "" } else { "s" }
                ),
                3.4,
            );
            app.sound(TONES_SOFT);
        }
        CMD_LAUNCH_NOTEPAD => shell_open("notepad.exe", None),
        CMD_LAUNCH_CALC => shell_open("calc.exe", None),
        CMD_LAUNCH_EXPLORER => shell_open("explorer.exe", None),
        CMD_OPEN_FOLDER => {
            let _ = std::fs::create_dir_all(app_dir());
            shell_open(&app_dir().display().to_string(), None);
        }
        CMD_EDIT_PHRASES => {
            ensure_frases_file();
            shell_open(
                "notepad.exe",
                Some(&format!("\"{}\"", frases_path().display())),
            );
        }
        CMD_RELOAD_PHRASES => {
            app.reload_phrases(true);
            let n = app.phrases_data.random.len();
            app.say_force(&format!("Frases recargadas: {n}"), 2.8);
        }
        CMD_SOUNDS => {
            app.cfg.sounds = !app.cfg.sounds;
            save_config(&app.cfg);
            if app.cfg.sounds {
                app.sound(TONES_SOFT);
                app.say_force("Soniditos activados", 2.4);
            } else {
                app.say_force("Soniditos apagados", 2.4);
            }
        }
        CMD_STRETCH_OFF | CMD_STRETCH_30 | CMD_STRETCH_45 | CMD_STRETCH_60 => {
            app.cfg.stretch_mins = match cmd {
                CMD_STRETCH_30 => 30,
                CMD_STRETCH_45 => 45,
                CMD_STRETCH_60 => 60,
                _ => 0,
            };
            if app.cfg.stretch_mins > 0 {
                app.next_stretch = Instant::now()
                    + std::time::Duration::from_secs(app.cfg.stretch_mins as u64 * 60);
            }
            save_config(&app.cfg);
        }
        c if (CMD_STYLE_BASE..CMD_STYLE_BASE + 30).contains(&c) => {
            let styles = list_styles();
            if let Some((name, path)) = styles.get(c - CMD_STYLE_BASE) {
                let (name, path) = (name.clone(), path.clone());
                app.apply_style(&name, &path);
            }
        }
        c if (CMD_DELETE_STYLE_BASE..CMD_DELETE_STYLE_BASE + 30).contains(&c) => {
            let styles = list_styles();
            if let Some((name, _)) = styles.get(c - CMD_DELETE_STYLE_BASE) {
                let name = name.clone();
                app.delete_style(&name);
            }
        }
        CMD_FOCUS => {
            app.focus = !app.focus;
            if app.focus {
                app.hide_bubble();
                app.perch_hwnd = 0;
                app.y = app.ground_y();
                app.set_state(State::Idle, 3600.0);
                // Aviso único antes de callarse: say_always a propósito.
                app.say_always("Modo enfoque: me quedo quieto y callado", 3.0);
            } else {
                app.set_state(State::Idle, 2.0);
                app.say_force("¿Qué onda, mi rey? Ya volví", 2.8);
                app.sound(TONES_SOFT);
            }
            app.present();
        }
        CMD_GAME => {
            if app.game_until.is_some() {
                app.end_game(false);
            } else {
                app.start_game();
            }
        }
        CMD_STATS => {
            let hoy = today_key();
            let secs = if app.cfg.stats_day == hoy {
                app.cfg.stats_secs
            } else {
                0
            };
            let agua = if app.cfg.water_day == hoy {
                app.cfg.water_count
            } else {
                0
            };
            let tiempo = if secs >= 3600 {
                format!("{} h {:02} min", secs / 3600, (secs % 3600) / 60)
            } else if secs >= 60 {
                format!("{} min", secs / 60)
            } else {
                "menos de 1 min".to_string()
            };
            app.say_force(
                &format!(
                    "Hoy con tu mascota: {tiempo} • Agua: {agua} vaso{}",
                    if agua == 1 { "" } else { "s" }
                ),
                5.0,
            );
        }
        CMD_ANIM_EXTRA => {
            app.cfg.anim_extra = !app.cfg.anim_extra;
            if !app.cfg.anim_extra {
                app.particles.clear();
                app.squash_start = None;
            }
            save_config(&app.cfg);
            app.rendered_key = (u32::MAX, 0, false, 0);
            app.present();
        }
        CMD_PERCH => {
            app.cfg.perch_enabled = !app.cfg.perch_enabled;
            if !app.cfg.perch_enabled && app.perch_hwnd != 0 {
                app.end_perch_fall();
            }
            save_config(&app.cfg);
        }
        CMD_PAUSE => {
            app.paused = !app.paused;
            app.last_tick = Instant::now();
        }
        CMD_CLICKTHROUGH => {
            app.cfg.click_through = !app.cfg.click_through;
            app.apply_click_through();
            save_config(&app.cfg);
            if app.cfg.click_through {
                msg_box(
                    app.hwnd,
                    "Los clics ahora atraviesan a tu mascota. Para volver a tocarla, \
                     usa el icono de la bandeja del sistema (junto al reloj).",
                    false,
                );
            }
        }
        CMD_UPDATE_AUTO => {
            app.cfg.auto_update = !app.cfg.auto_update;
            save_config(&app.cfg);
            app.say_force(
                if app.cfg.auto_update {
                    "Reviso actualizaciones solo al abrir"
                } else {
                    "Ya no reviso actualizaciones solo"
                },
                3.0,
            );
        }
        CMD_UPDATE_CHECK => {
            if app.update_busy {
                app.say_force("Ya estoy en eso, dame un momento…", 2.6);
            } else if let Some(info) = app.update_available.clone() {
                start_update_download(app, info);
            } else {
                app.update_busy = true;
                app.say_force("Revisando si hay versión nueva…", 3.0);
                spawn_update_check(app.hwnd, true, 0);
            }
        }
        CMD_EXIT => {
            app.remember_pos();
            unsafe {
                DestroyWindow(app.hwnd);
            }
        }
        _ => {}
    }
}

// ------------------------------------------- diálogo de texto (v1.2)
// Ventanita simple para recordatorio personalizado y nota rápida.
static mut DLG_TEXT: HWND = 0;
static mut DLG_MINS: HWND = 0;
static mut DLG_RESULT: Option<(String, Option<u32>)> = None;
static mut DLG_DONE: bool = false;

fn dlg_read(hwnd: HWND) -> String {
    let mut buf = vec![0u16; 512];
    let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

extern "system" fn dlg_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint_header(hwnd, "Virtual Pet - By Rayas", 56);
                0
            }
            WM_ERASEBKGND => erase_bg(w, hwnd),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
                ctl_color(msg, w).unwrap_or(0)
            }
            WM_COMMAND => {
                match w & 0xFFFF {
                    1 => {
                        // Aceptar
                        let text = dlg_read(DLG_TEXT);
                        let mins = if DLG_MINS != 0 {
                            Some(
                                dlg_read(DLG_MINS)
                                    .trim()
                                    .parse::<u32>()
                                    .unwrap_or(15)
                                    .clamp(1, 10080),
                            )
                        } else {
                            None
                        };
                        *std::ptr::addr_of_mut!(DLG_RESULT) = Some((text, mins));
                        DestroyWindow(hwnd);
                    }
                    2 => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                DLG_DONE = true;
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

/// Pide un texto (y minutos si `with_minutes`). Devuelve None si cancela.
fn prompt_dialog(
    app: &App,
    title: &str,
    label: &str,
    default_text: &str,
    with_minutes: bool,
    ok_label: &str,
) -> Option<(String, Option<u32>)> {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetDialogo");
        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(dlg_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: LoadIconW(instance, 1 as *const u16),
            h_cursor: LoadCursorW(0, 32512 as *const u16),
            hbr_background: ui_brush(0),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc); // si ya existe, no pasa nada
        let (dw, dh) = (430, if with_minutes { 285 } else { 235 });
        let dx = app.work.left + ((app.work.right - app.work.left) - dw) / 2;
        let dy = app.work.top + ((app.work.bottom - app.work.top) - dh) / 2;
        let wtitle = wide(title);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            wtitle.as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            dx,
            dy,
            dw,
            dh,
            app.hwnd,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return None;
        }
        let child = |class: &str,
                     text: &str,
                     style: u32,
                     x: i32,
                     y: i32,
                     w: i32,
                     h: i32,
                     id: usize|
         -> HWND {
            let c = wide(class);
            let t = wide(text);
            let hnd = CreateWindowExW(
                0,
                c.as_ptr(),
                t.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                x,
                y,
                w,
                h,
                hwnd,
                id as HMENU,
                instance,
                ptr::null_mut(),
            );
            set_ui_font(hnd, 15, 400);
            hnd
        };
        let (cw, ch) = client_size(hwnd);
        child("STATIC", label, 0, 16, 74, cw - 32, 20, 0);
        DLG_TEXT = child(
            "EDIT",
            default_text,
            WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
            16,
            100,
            cw - 32,
            26,
            10,
        );
        DLG_MINS = 0;
        let mut by = 142;
        if with_minutes {
            child("STATIC", "¿En cuántos minutos?", 0, 16, 138, cw - 32, 20, 0);
            DLG_MINS = child(
                "EDIT",
                "15",
                WS_BORDER | ES_NUMBER | ES_AUTOHSCROLL | WS_TABSTOP,
                16,
                162,
                90,
                26,
                11,
            );
            by = 204;
        }
        let by = by.min(ch - 46);
        child("BUTTON", ok_label, 1, cw - 250, by, 150, 30, 1); // BS_DEFPUSHBUTTON
        child("BUTTON", "Cancelar", 0, cw - 90, by, 74, 30, 2);
        *std::ptr::addr_of_mut!(DLG_RESULT) = None;
        DLG_DONE = false;
        EnableWindow(app.hwnd, 0);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        // Bucle modal propio (sin PostQuit: no debe cerrar Rayas).
        let mut msg = Msg::default();
        while !DLG_DONE {
            let r = GetMessageW(&mut msg, 0, 0, 0);
            if r <= 0 {
                if r == 0 {
                    PostQuitMessage(0);
                }
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        EnableWindow(app.hwnd, 1);
        SetForegroundWindow(app.hwnd);
        (*std::ptr::addr_of_mut!(DLG_RESULT)).take()
    }
}

fn pick_sheet(hwnd: HWND) -> Option<PathBuf> {
    let filter: Vec<u16> =
        "Sprite sheet PNG/WebP (*.png;*.webp)\0*.png;*.webp\0Todos los archivos\0*.*\0\0"
            .encode_utf16()
            .collect();
    let title = wide("Elige tu sprite sheet PNG o WebP (8 columnas × 8 filas)");
    let mut file_buf = vec![0u16; 4096];
    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: hwnd,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: ptr::null(),
        pv_reserved: ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
}

fn tray_icon(hwnd: HWND, add: bool) {
    let mut data = NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        h_wnd: hwnd,
        u_id: 1,
        u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        u_callback_message: WM_TRAY,
        h_icon: 0,
        sz_tip: [0; 128],
        dw_state: 0,
        dw_state_mask: 0,
        sz_info: [0; 256],
        u_timeout_or_version: 0,
        sz_info_title: [0; 64],
        dw_info_flags: 0,
        guid_item: [0; 16],
        h_balloon_icon: 0,
    };
    let tip = wide("Virtual Pet - By Rayas — clic derecho para opciones");
    for (i, c) in tip.iter().take(127).enumerate() {
        data.sz_tip[i] = *c;
    }
    unsafe {
        // Icono propio si el .exe trae recurso; si no, el de la app.
        let instance = GetModuleHandleW(ptr::null());
        data.h_icon = LoadIconW(instance, 1 as *const u16);
        if data.h_icon == 0 {
            data.h_icon = LoadIconW(0, 32512 as *const u16); // IDI_APPLICATION
        }
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &mut data);
    }
}

// -------------------------------------------------------------- wndproc
unsafe fn app_from(hwnd: HWND) -> Option<&'static mut App> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                if let Some(app) = app_from(hwnd) {
                    app.tick();
                }
                0
            }
            WM_NCHITTEST => {
                // Solo el gato recibe clics; lo transparente los deja pasar.
                if let Some(app) = app_from(hwnd) {
                    if app.cfg.click_through {
                        return HTTRANSPARENT;
                    }
                    let sx = (l & 0xFFFF) as i16 as i32;
                    let sy = ((l >> 16) & 0xFFFF) as i16 as i32;
                    let mut rect = Rect::default();
                    GetWindowRect(hwnd, &mut rect);
                    let cx = sx - rect.left;
                    let cy = sy - rect.top;
                    let size = app.cfg.size;
                    if cx >= 0 && cy >= 0 && cx < size && cy < size {
                        let idx = (cy * size + cx) as usize;
                        if app.alpha_map.get(idx).copied().unwrap_or(0) > 24 {
                            return HTCLIENT;
                        }
                    }
                    HTTRANSPARENT
                } else {
                    HTCLIENT
                }
            }
            WM_LBUTTONDOWN => {
                if let Some(app) = app_from(hwnd) {
                    if app.game_until.is_some() {
                        app.game_hit();
                        return 0;
                    }
                    let mut pt = Point::default();
                    GetCursorPos(&mut pt);
                    app.drag_offset = Point {
                        x: pt.x - app.x.round() as i32,
                        y: pt.y - app.y.round() as i32,
                    };
                    app.set_state(State::Drag, 9999.0);
                    app.paused = false;
                    app.idle_sleeping = false;
                    app.vx = 0.0;
                    app.vy = 0.0;
                    app.drag_trail.clear();
                    app.drag_trail.push_back((Instant::now(), app.x, app.y));
                    SetCapture(hwnd);
                    app.present();
                }
                0
            }
            WM_MOUSEMOVE => {
                if let Some(app) = app_from(hwnd) {
                    if app.state == State::Drag {
                        let mut pt = Point::default();
                        GetCursorPos(&mut pt);
                        app.x = (pt.x - app.drag_offset.x) as f32;
                        app.y = (pt.y - app.drag_offset.y) as f32;
                        app.clamp_pos();
                        let now = Instant::now();
                        app.drag_trail.push_back((now, app.x, app.y));
                        while app.drag_trail.len() > 2
                            && now.duration_since(app.drag_trail[0].0).as_millis() > 140
                        {
                            app.drag_trail.pop_front();
                        }
                        app.place_bubble();
                        if now_frame_due(app) {
                            app.frame = app.frame.wrapping_add(1);
                        }
                        app.present();
                    }
                }
                0
            }
            WM_LBUTTONUP => {
                if let Some(app) = app_from(hwnd) {
                    if app.state == State::Drag {
                        ReleaseCapture();
                        // velocidad al soltar, según el arrastre reciente
                        let (mut vx, mut vy) = (0.0f32, 0.0f32);
                        if app.drag_trail.len() >= 2 {
                            let (t0, x0, y0) = app.drag_trail[0];
                            let (t1, x1, y1) = *app.drag_trail.back().unwrap();
                            let dt = t1.duration_since(t0).as_secs_f32();
                            if dt > 0.016 {
                                vx = ((x1 - x0) / dt).clamp(-1900.0, 1900.0);
                                vy = ((y1 - y0) / dt).clamp(-1500.0, 1500.0);
                            }
                        }
                        app.drag_trail.clear();
                        let speed = (vx * vx + vy * vy).sqrt();
                        if speed > 380.0 {
                            // ¡aventado! física simple con rebote en tick()
                            app.vx = vx;
                            app.vy = vy;
                            app.facing_right = vx >= 0.0;
                            app.set_state(State::Fall, 30.0);
                            let f = app.event_phrase("aventado", "¡Órale!");
                            app.say(&f, 2.2);
                        } else if app.y >= app.ground_y() - 4.0 {
                            app.vx = 0.0;
                            app.vy = 0.0;
                            app.y = app.ground_y();
                            app.set_state(State::Idle, 2.5);
                            app.remember_pos();
                        } else {
                            app.vx = vx * 0.6;
                            app.vy = vy.min(0.0);
                            app.set_state(State::Fall, 30.0);
                        }
                        app.present();
                    }
                }
                0
            }
            WM_LBUTTONDBLCLK => {
                if let Some(app) = app_from(hwnd) {
                    if app.game_until.is_some() {
                        app.game_hit();
                        return 0;
                    }
                    // salto de reacción (si está en el piso)
                    app.idle_sleeping = false;
                    if app.y >= app.ground_y() - 6.0 {
                        app.vy = -640.0;
                        app.vx = if app.facing_right { 130.0 } else { -130.0 };
                        app.squash(0.09);
                        app.spawn_hearts();
                        app.set_state(State::Fall, 30.0);
                        let f = app.event_phrase("doble_clic", "¡Eso, mi rey!");
                        app.say(&f, 2.4);
                        app.sound(TONES_CLICK);
                    } else {
                        app.set_state(State::Box, 5.0);
                    }
                    app.present();
                }
                0
            }
            WM_HOTKEY => {
                if let Some(app) = app_from(hwnd) {
                    match w {
                        // Ctrl+Alt+R: llamarlo (aparece junto al cursor)
                        1 => {
                            app.hidden = false;
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                            let pt = app.cursor();
                            app.x = (pt.x - app.cfg.size / 2) as f32;
                            app.y = app.ground_y();
                            app.x = app.x.clamp(
                                app.work.left as f32,
                                (app.work.right - app.cfg.size) as f32,
                            );
                            app.vx = 0.0;
                            app.vy = 0.0;
                            app.idle_sleeping = false;
                            app.set_state(State::Idle, 2.5);
                            app.remember_pos();
                            app.present();
                            let f = app.event_phrase("llamado", "¿Me llamaste, mi rey?");
                            app.say(&f, 2.8);
                        }
                        // Ctrl+Alt+H: esconder / mostrar
                        2 => {
                            app.hidden = !app.hidden;
                            if app.hidden {
                                app.hide_bubble();
                                ShowWindow(hwnd, SW_HIDE);
                            } else {
                                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                                app.present();
                            }
                        }
                        // Ctrl+Alt+P: pausar / reanudar
                        3 => {
                            app.paused = !app.paused;
                            app.last_tick = Instant::now();
                            if !app.paused {
                                app.say("A darle", 2.2);
                            }
                        }
                        _ => {}
                    }
                }
                0
            }
            WM_RBUTTONUP => {
                if let Some(app) = app_from(hwnd) {
                    let mut pt = Point::default();
                    GetCursorPos(&mut pt);
                    show_menu(app, pt.x, pt.y);
                }
                0
            }
            WM_UPDATE => {
                if let Some(app) = app_from(hwnd) {
                    handle_update_outcome(app);
                }
                0
            }
            WM_TRAY => {
                let event = (l & 0xFFFF) as u32;
                if event == WM_RBUTTONUP || event == WM_LBUTTONUP {
                    if let Some(app) = app_from(hwnd) {
                        let mut pt = Point::default();
                        GetCursorPos(&mut pt);
                        show_menu(app, pt.x, pt.y);
                    }
                } else if event == WM_LBUTTONDBLCLK {
                    if let Some(app) = app_from(hwnd) {
                        app.paused = !app.paused;
                    }
                }
                0
            }
            WM_DROPFILES => {
                if let Some(app) = app_from(hwnd) {
                    let hdrop = w as isize;
                    let mut buf = vec![0u16; 4096];
                    let n = DragQueryFileW(hdrop, 0, buf.as_mut_ptr(), buf.len() as u32);
                    DragFinish(hdrop);
                    if n > 0 {
                        let path = PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]));
                        app.load_custom_sheet(&path);
                    }
                }
                0
            }
            WM_DESTROY => {
                if let Some(app) = app_from(hwnd) {
                    app.remember_pos();
                    if app.bubble_hwnd != 0 {
                        DestroyWindow(app.bubble_hwnd);
                        app.bubble_hwnd = 0;
                    }
                }
                UnregisterHotKey(hwnd, 1);
                UnregisterHotKey(hwnd, 2);
                UnregisterHotKey(hwnd, 3);
                tray_icon(hwnd, false);
                KillTimer(hwnd, 1);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

fn now_frame_due(app: &mut App) -> bool {
    if app.frame_clock.elapsed().as_millis() >= State::Drag.frame_ms() {
        app.frame_clock = Instant::now();
        true
    } else {
        false
    }
}

extern "system" fn bubble_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

// ------------------------------------------------------------------- run
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(-4); // PER_MONITOR_AWARE_V2
        let after_update = std::env::args().any(|a| a == "--actualizado");
        let mutex_name = wide("VirtualPetByRayas_Unico");
        let mut _mutex = CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !after_update {
                return; // ya hay una mascota en el escritorio
            }
            // Recién actualizado: el proceso anterior aún se está
            // cerrando; esperar a que suelte el mutex (hasta ~10 s).
            let mut acquired = false;
            for _ in 0..100 {
                CloseHandle(_mutex);
                std::thread::sleep(std::time::Duration::from_millis(100));
                _mutex = CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr());
                if GetLastError() != ERROR_ALREADY_EXISTS {
                    acquired = true;
                    break;
                }
            }
            if !acquired {
                return;
            }
            cleanup_update_backup();
        }

        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetByRayas");
        let wc = WndClassW {
            style: CS_DBLCLKS,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: LoadIconW(instance, 1 as *const u16),
            h_cursor: LoadCursorW(0, 32512 as *const u16), // IDC_ARROW
            hbr_background: 0,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        ensure_app_dir_writable();
        let mut cfg = load_config();
        // SIN mascota por defecto: si falta el perfil completo o la
        // plantilla base no carga como hoja 8×8, corre el asistente
        // (retoma donde quedó, todo guardado) y el programa espera
        // ahí hasta que el usuario suba su plantilla. Si cierra el
        // asistente sin terminar, no nace ninguna mascota.
        let mut profile = load_profile();
        let base_ok = Sheet::from_path(&base_sheet_path()).is_ok();
        if !profile.is_complete() || !base_ok {
            match run_wizard(0, profile.clone(), base_ok, false) {
                Some((new_profile, new_sheet)) => {
                    profile = new_profile;
                    if let Some(sheet) = new_sheet {
                        let _ = std::fs::create_dir_all(app_dir());
                        let _ = sheet.save_png(&base_sheet_path());
                    }
                    cfg.custom = false;
                    cfg.style = String::new();
                    save_config(&cfg);
                }
                None => return,
            }
        }
        let sheet = match load_base_sheet(&cfg) {
            Ok(sheet) => sheet,
            Err(_) => match Sheet::from_path(&base_sheet_path()) {
                Ok(sheet) => {
                    cfg.custom = false;
                    cfg.style = String::new();
                    save_config(&cfg);
                    sheet
                }
                Err(_) => return,
            },
        };
        let custom_themes = load_custom_themes();

        let mut work = Rect::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut work as *mut Rect as *mut core::ffi::c_void,
            0,
        );
        if work.right <= work.left {
            work = Rect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            };
        }

        let title = wide("Virtual Pet - By Rayas");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_ACCEPTFILES,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            work.right - cfg.size - 60,
            work.bottom - cfg.size,
            cfg.size,
            cfg.size,
            0,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return;
        }
        DragAcceptFiles(hwnd, 1);

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        // globito de diálogo: ventana layered aparte, atraviesa clics
        let bubble_class = wide("VirtualPetBubble");
        let bwc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(bubble_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: 0,
            h_cursor: LoadCursorW(0, 32512 as *const u16),
            hbr_background: 0,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: bubble_class.as_ptr(),
        };
        RegisterClassW(&bwc);
        let bubble_title = wide("Virtual Pet - By Rayas");
        let bubble_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT,
            bubble_class.as_ptr(),
            bubble_title.as_ptr(),
            WS_POPUP,
            0,
            0,
            230,
            64,
            0,
            0,
            instance,
            ptr::null_mut(),
        );
        if bubble_hwnd != 0 {
            ShowWindow(bubble_hwnd, SW_HIDE);
        }

        cfg.autostart = autostart_enabled();
        let (phrases_data, frases_mtime) = load_phrases();
        let reminders = load_reminders();
        let stretch_dur = if cfg.stretch_mins > 0 {
            cfg.stretch_mins as u64 * 60
        } else {
            45 * 60
        };
        let seasonal_enabled = cfg.seasonal;
        let mut app = Box::new(App {
            hwnd,
            sheet,
            cfg,
            state: State::Idle,
            frame: 0,
            frame_clock: Instant::now(),
            state_clock: Instant::now(),
            state_duration: 2.5,
            x: (work.right - 252) as f32,
            y: (work.bottom - 192) as f32,
            vx: 0.0,
            vy: 0.0,
            hidden: false,
            last_cursor: Point::default(),
            last_cursor_move: Instant::now(),
            idle_sleeping: false,
            drag_trail: VecDeque::new(),
            work_clock: Instant::now(),
            pos_clock: Instant::now(),
            topmost_clock: Instant::now(),
            bubble_hwnd,
            bubble_until: None,
            next_phrase: Instant::now() + std::time::Duration::from_secs(90),
            bubble_dc: 0,
            bubble_dib: 0,
            bubble_bits: ptr::null_mut(),
            bubble_w: 230,
            bubble_h: 64,
            bubble_dib_w: 0,
            bubble_dib_h: 0,
            bubble_below: false,
            bubble_tail_x: 115,
            bubble_x: i32::MIN,
            bubble_y: i32::MIN,
            bubble_text: String::new(),
            phrases_data,
            frases_mtime,
            reminders,
            slow_clock: Instant::now(),
            focus: false,
            game_until: None,
            game_hits: 0,
            perch_hwnd: 0,
            last_stats: Instant::now(),
            next_stretch: Instant::now() + std::time::Duration::from_secs(stretch_dur),
            pomodoro: Pomodoro::Off,
            pomodoro_until: None,
            facing_right: false,
            paused: false,
            drag_offset: Point::default(),
            work,
            rng: Rng(seed),
            last_tick: Instant::now(),
            mem_dc: 0,
            dib: 0,
            dib_bits: ptr::null_mut(),
            dib_size: 0,
            alpha_map: Vec::new(),
            rendered_key: (u32::MAX, 0, false, 0),
            bob_phase: 0.0,
            gait_phase: 0.0,
            base_frame: None,
            compose_buf: Vec::new(),
            anim_start: Instant::now(),
            squash_amp: 0.0,
            squash_start: None,
            fall_phase: 0.0,
            fall_rate: 1.0,
            landing_timer: 0.0,
            landing_box: false,
            particles: Vec::new(),
            next_zzz: Instant::now(),
            typing: crate::activity::TypingTracker::new(),
            input_idle: crate::activity::InputIdle::new(0), // now_ms() cuenta desde boot: 0 = arranque
            mouse_shake: crate::activity::MouseShake::new(),
            click_spam: crate::activity::ClickSpam::new(),
            prev_keys: [false; 256],
            writing_active: false,
            next_write_phrase: Instant::now(),
            dizzy_until: None,
            boot: Instant::now(),
            seasonal: crate::seasonal::SeasonalController::new(seasonal_enabled),
            seasonal_failed: Vec::new(),
            profile,
            custom_themes,
            update_available: None,
            update_busy: false,
        });
        app.x = (work.right - app.cfg.size - 60) as f32;
        app.y = app.ground_y();
        if let (Some(px), Some(py)) = (app.cfg.pos_x, app.cfg.pos_y) {
            app.x = px.clamp(work.left as f32, (work.right - app.cfg.size) as f32);
            app.y = py.clamp(work.top as f32, app.ground_y());
            if app.y < app.ground_y() - 4.0 {
                app.set_state(State::Fall, 30.0);
            }
        }
        app.last_cursor = app.cursor();
        // Estilos de temporada al arrancar: si hoy cae en una
        // ventana, Rayas amanece con el tema puesto (el estilo
        // del usuario sigue en config, intacto).
        let seasonal_greeting = app.check_seasonal();
        // Gracia de arranque (v1.5.3): el reloj de inactividad
        // empieza al abrir, con el tiempo completo configurado
        // por delante, aunque el sistema llevara quieto antes.
        app.wake_external();
        app.apply_click_through();
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *app as *mut App as isize);
        // El Box vive hasta que se cierra el programa.
        let app_ptr = Box::into_raw(app);
        (*app_ptr).present();
        ShowWindow(hwnd, SW_SHOW);
        // Saludo: temático si tocó temática, si no según la hora
        // y con el nombre del usuario.
        if after_update {
            (*app_ptr).say_force(
                &format!(
                    "¡Actualizada a la v{}! Tu mascota sigue igual",
                    crate::update::CURRENT_VERSION
                ),
                5.0,
            );
        } else if let Some(msg) = &seasonal_greeting {
            (*app_ptr).say(msg, 5.0);
        } else {
            let g = greeting(&(*app_ptr).profile.user_name.clone());
            (*app_ptr).say(&g, 4.5);
        }
        tray_icon(hwnd, true);
        // atajos: Ctrl+Alt+R llamarlo, Ctrl+Alt+H esconder, Ctrl+Alt+P pausar
        RegisterHotKey(hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x52); // R
        RegisterHotKey(hwnd, 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x48); // H
        RegisterHotKey(hwnd, 3, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50); // P
        SetTimer(hwnd, 1, 33, 0);
        // Revisión de actualización al abrir (v1.2.0), con calma para
        // no pisar el saludo; si falla, en silencio.
        if (*app_ptr).cfg.auto_update {
            (*app_ptr).update_busy = true;
            spawn_update_check(hwnd, false, 6);
        }

        let mut msg = Msg::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        // Limpieza al salir.
        let app = Box::from_raw(app_ptr);
        if app.dib != 0 {
            DeleteObject(app.dib);
        }
        if app.mem_dc != 0 {
            DeleteDC(app.mem_dc);
        }
        if app.bubble_dib != 0 {
            DeleteObject(app.bubble_dib);
        }
        if app.bubble_dc != 0 {
            DeleteDC(app.bubble_dc);
        }
        drop(app);
    }
}

// ------------------------------------------- asistente, vista previa
// y ventana de temáticas (Virtual Pet - By Rayas)
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_READONLY: u32 = 0x0800;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BM_SETCHECK: u32 = 0x00F1;
const LBS_NOTIFY: u32 = 0x0001;
const LBS_HASSTRINGS: u32 = 0x0040;
const LB_ADDSTRING: u32 = 0x0180;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const LBN_SELCHANGE: usize = 1;
const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;
const ROW_LABELS: [&str; 8] = [
    "Idle", "Caminar", "Correr", "Trepar", "Caer", "Dormir", "Caja", "Escribir",
];
const MONTH_NAMES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

fn copy_to_clipboard(owner: HWND, text: &str) -> bool {
    unsafe {
        if OpenClipboard(owner) == 0 {
            return false;
        }
        EmptyClipboard();
        let wide_text = wide(text);
        let bytes = wide_text.len() * 2;
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if mem == 0 {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(mem);
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide_text.as_ptr(), ptr, wide_text.len());
        GlobalUnlock(mem);
        let ok = SetClipboardData(CF_UNICODETEXT, mem) != 0;
        if !ok {
            GlobalFree(mem);
        }
        CloseClipboard();
        ok
    }
}

fn read_text(hwnd: HWND, cap: usize) -> String {
    let mut buf = vec![0u16; cap];
    let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

fn set_text(hwnd: HWND, text: &str) {
    let w = wide(text);
    unsafe { SetWindowTextW(hwnd, w.as_ptr()) };
}

fn register_ui_class(name: &str, proc_: extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide(name);
        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(proc_),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: LoadIconW(instance, 1 as *const u16),
            h_cursor: LoadCursorW(0, 32512 as *const u16),
            hbr_background: ui_brush(0),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    }
}

fn make_child(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
) -> HWND {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let c = wide(class);
        let t = wide(text);
        let hwnd = CreateWindowExW(
            0,
            c.as_ptr(),
            t.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            x,
            y,
            w,
            h,
            parent,
            id as HMENU,
            instance,
            ptr::null_mut(),
        );
        set_ui_font(hwnd, 15, 400);
        hwnd
    }
}

/// Tamaño real del área cliente (sin barra de título ni bordes).
/// Los layouts se calculan desde aquí, no desde el tamaño exterior:
/// usar el exterior encimaba el contenido sobre los botones.
fn client_size(hwnd: HWND) -> (i32, i32) {
    let mut r = Rect::default();
    unsafe { GetClientRect(hwnd, &mut r) };
    ((r.right - r.left).max(1), (r.bottom - r.top).max(1))
}

/// Mueve/redimensiona un control y lo deja encima en el orden Z
/// (los botones se mueven al final para que nada los tape).
fn move_child(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(hwnd, 0, x, y, w.max(1), h.max(1), SWP_NOACTIVATE);
    }
}

fn centered_pos(w: i32, h: i32) -> (i32, i32) {
    let mut work = Rect::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut work as *mut Rect as *mut core::ffi::c_void,
            0,
        );
    }
    if work.right <= work.left {
        work = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
    }
    (
        work.left + ((work.right - work.left) - w).max(0) / 2,
        work.top + ((work.bottom - work.top) - h).max(0) / 2,
    )
}

fn modal_loop(done: &dyn Fn() -> bool) {
    unsafe {
        let mut msg = Msg::default();
        while !done() {
            let r = GetMessageW(&mut msg, 0, 0, 0);
            if r <= 0 {
                if r == 0 {
                    PostQuitMessage(0);
                }
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

// --- vista previa animada de una hoja (8 filas, frame actual) ---
static mut PREVIEW_SHEET_PTR: *const Sheet = ptr::null();
static mut PREVIEW_FRAME: u32 = 0;
static mut PREVIEW_ACCEPTED: Option<Sheet> = None;
static mut PREVIEW_RESULT: bool = false;
static mut PREVIEW_DONE: bool = false;

fn set_preview_ptr(sheet: Option<&Sheet>) {
    unsafe {
        PREVIEW_SHEET_PTR = sheet.map(|s| s as *const Sheet).unwrap_or(ptr::null());
    }
}

fn take_preview_sheet() -> Option<Sheet> {
    unsafe { (*std::ptr::addr_of_mut!(PREVIEW_ACCEPTED)).take() }
}

extern "system" fn preview_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                PREVIEW_FRAME = PREVIEW_FRAME.wrapping_add(1);
                InvalidateRect(hwnd, ptr::null(), 0);
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint_preview(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

fn paint_preview(hwnd: HWND) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: 0,
            erase: 0,
            rc_paint: Rect::default(),
            restore: 0,
            inc_update: 0,
            reserved: [0; 32],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        if hdc == 0 {
            return;
        }
        let mut rect = Rect::default();
        GetClientRect(hwnd, &mut rect);
        let (cw, ch) = (rect.right.max(1), rect.bottom.max(1));
        // Fondo ajedrez para que se vea la transparencia.
        let mut buf = vec![0u8; (cw * ch * 4) as usize];
        for y in 0..ch {
            for x in 0..cw {
                let i = ((y * cw + x) * 4) as usize;
                let pal = ui_palette();
                let c = if ((x / 16) + (y / 16)) % 2 == 0 {
                    pal.ajedrez_a
                } else {
                    pal.ajedrez_b
                };
                buf[i] = c.2;
                buf[i + 1] = c.1;
                buf[i + 2] = c.0;
                buf[i + 3] = 255;
            }
        }
        let sheet_ptr = PREVIEW_SHEET_PTR;
        let label_w = 84i32;
        if !sheet_ptr.is_null() {
            let sheet = &*sheet_ptr;
            let cell = ((ch / 8).min(cw - label_w - 8)).clamp(24, 96);
            let col = PREVIEW_FRAME % COLS;
            for row in 0..8u32 {
                let frame = sheet.frame(row, col, cell as u32, false);
                let ox = label_w + 4;
                let oy = row as i32 * (ch / 8) + ((ch / 8) - cell) / 2;
                for fy in 0..cell {
                    for fx in 0..cell {
                        let p = frame.get_pixel(fx as u32, fy as u32);
                        let a = p[3] as u32;
                        if a == 0 {
                            continue;
                        }
                        let (x, y) = (ox + fx, oy + fy);
                        if x < 0 || y < 0 || x >= cw || y >= ch {
                            continue;
                        }
                        let i = ((y * cw + x) * 4) as usize;
                        let inv = 255 - a;
                        buf[i] = ((p[2] as u32 * a + buf[i] as u32 * inv) / 255) as u8;
                        buf[i + 1] = ((p[1] as u32 * a + buf[i + 1] as u32 * inv) / 255) as u8;
                        buf[i + 2] = ((p[0] as u32 * a + buf[i + 2] as u32 * inv) / 255) as u8;
                        buf[i + 3] = 255;
                    }
                }
            }
        }
        let bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: cw,
                bi_height: -ch,
                bi_planes: 1,
                bi_bit_count: 32,
                ..Default::default()
            },
            bmi_colors: [0; 3],
        };
        StretchDIBits(
            hdc,
            0,
            0,
            cw,
            ch,
            0,
            0,
            cw,
            ch,
            buf.as_ptr() as *const core::ffi::c_void,
            &bmi,
            0,
            0x00CC_0020, // SRCCOPY
        );
        // Etiquetas de fila / texto de «sin plantilla».
        SetBkMode(hdc, 1);
        SetTextColor(hdc, ui_palette().tinta.colorref());
        if sheet_ptr.is_null() {
            let t = wide("Sin plantilla todavía");
            let mut r = Rect {
                left: 0,
                top: ch / 2 - 12,
                right: cw,
                bottom: ch / 2 + 12,
            };
            DrawTextW(hdc, t.as_ptr(), -1, &mut r, 0x0001 | 0x0004);
        } else {
            for (row, label) in ROW_LABELS.iter().enumerate() {
                let t = wide(label);
                let top = row as i32 * (ch / 8);
                let mut r = Rect {
                    left: 6,
                    top,
                    right: label_w,
                    bottom: top + ch / 8,
                };
                DrawTextW(hdc, t.as_ptr(), -1, &mut r, 0x0004);
            }
        }
        EndPaint(hwnd, &ps);
    }
}

/// Ventana de vista previa con Aceptar/Cancelar. Si acepta, la hoja
/// queda en `take_preview_sheet()`.
fn preview_accept(owner: HWND, title: &str, sheet: Sheet) -> bool {
    register_ui_class("VirtualPetPreview", preview_proc);
    register_ui_class("VirtualPetDialogo2", preview_dialog_proc);
    let boxed = Box::new(sheet);
    set_preview_ptr(Some(&boxed));
    unsafe {
        PREVIEW_RESULT = false;
        PREVIEW_DONE = false;
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetDialogo2");
        let (dw, dh) = (420, 700);
        let (dx, dy) = centered_pos(dw, dh);
        let wtitle = wide(title);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            wtitle.as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            dx,
            dy,
            dw,
            dh,
            owner,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            set_preview_ptr(None);
            return false;
        }
        let (cw, ch) = client_size(hwnd);
        let btn_y = ch - 16 - 34;
        make_child(
            hwnd,
            "STATIC",
            "Así se ven las 8 filas animadas. Si te late, acepta; si no, cancela y genera otra.",
            0,
            16,
            72,
            cw - 32,
            32,
            0,
        );
        let preview = make_child(
            hwnd,
            "VirtualPetPreview",
            "",
            WS_BORDER,
            16,
            108,
            cw - 32,
            (btn_y - 14 - 108).max(80),
            0,
        );
        SetTimer(preview, 7, 150, 0);
        make_child(
            hwnd,
            "BUTTON",
            "Aceptar plantilla",
            1,
            cw - 290,
            btn_y,
            170,
            34,
            1,
        );
        make_child(hwnd, "BUTTON", "Cancelar", 0, cw - 108, btn_y, 92, 34, 2);
        if owner != 0 {
            EnableWindow(owner, 0);
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        modal_loop(&|| PREVIEW_DONE);
        if owner != 0 {
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        set_preview_ptr(None);
        if PREVIEW_RESULT {
            *std::ptr::addr_of_mut!(PREVIEW_ACCEPTED) = Some(*boxed);
            true
        } else {
            drop(boxed);
            false
        }
    }
}

extern "system" fn preview_dialog_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint_header(hwnd, "Vista previa", 56);
                0
            }
            WM_ERASEBKGND => erase_bg(w, hwnd),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
                ctl_color(msg, w).unwrap_or(0)
            }
            WM_COMMAND => {
                match w & 0xFFFF {
                    1 => {
                        PREVIEW_RESULT = true;
                        DestroyWindow(hwnd);
                    }
                    2 => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PREVIEW_DONE = true;
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

// Campo de nombre de una sola línea (pasos 1 y 2): Enter avanza
// como «Siguiente» y nunca mete salto de línea.
static mut NAME_EDIT_OLD_PROC: isize = 0;
extern "system" fn name_edit_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_KEYDOWN && w == VK_RETURN {
            let parent = GetParent(hwnd);
            if parent != 0 {
                PostMessageW(parent, WM_COMMAND, 1, 0);
            }
            return 0;
        }
        if msg == WM_CHAR && (w == 13 || w == 10) {
            return 0;
        }
        CallWindowProcW(NAME_EDIT_OLD_PROC, hwnd, msg, w, l)
    }
}

// --- asistente de primera vez / rehacer mascota ---
struct WizardState {
    step: u8,
    profile: crate::prompt::Profile,
    has_existing: bool,
    pending: Option<Sheet>,
    result: Option<(crate::prompt::Profile, Option<Sheet>)>,
    done: bool,
    hwnd: HWND,
    label: HWND,
    error_label: HWND,
    edit: HWND,
    name_edit: HWND,
    prompt_edit: HWND,
    preview: HWND,
    btn_back: HWND,
    btn_next: HWND,
    btn_copy: HWND,
    btn_upload: HWND,
}

impl WizardState {
    fn capture_edit(&mut self) {
        match self.step {
            0 => {
                self.profile.user_name =
                    crate::ui_model::normalize_name(&read_text(self.name_edit, 256))
            }
            1 => {
                self.profile.pet_name =
                    crate::ui_model::normalize_name(&read_text(self.name_edit, 256))
            }
            2 => self.profile.description = read_text(self.edit, 4096).trim().to_string(),
            _ => {}
        }
    }

    /// Layout desde el área cliente real: la fila de botones queda
    /// pegada abajo y el contenido (prompt/vista previa/campos)
    /// termina siempre antes, con hueco, sin taparla.
    fn layout(&self) {
        let (cw, ch) = client_size(self.hwnd);
        let margin = 20;
        let btn_h = 36;
        let content_y = 152;
        let (btn_y, content_h) = crate::ui_model::bottom_buttons_layout(ch, content_y, btn_h);
        move_child(self.label, margin, 76, cw - margin * 2, 68);
        // Pasos 1 y 2: una sola línea, bien ajustada.
        move_child(self.name_edit, margin, content_y, cw - margin * 2, 38);
        // Paso 3: descripción multilínea.
        move_child(self.edit, margin, content_y, cw - margin * 2, 120);
        let error_y = if self.step <= 1 {
            content_y + 46
        } else {
            content_y + 128
        };
        move_child(self.error_label, margin, error_y, cw - margin * 2, 40);
        move_child(
            self.prompt_edit,
            margin,
            content_y,
            cw - margin * 2,
            content_h,
        );
        let preview_w = 368.min(cw - margin * 2);
        move_child(
            self.preview,
            (cw - preview_w) / 2,
            content_y,
            preview_w,
            content_h,
        );
        // Botones al final: quedan encima y siempre al alcance.
        move_child(self.btn_back, margin, btn_y, 90, btn_h);
        move_child(self.btn_copy, 120, btn_y, 140, btn_h);
        move_child(self.btn_upload, 270, btn_y, 160, btn_h);
        move_child(self.btn_next, cw - margin - 180, btn_y, 180, btn_h);
    }

    fn refresh(&mut self) {
        let pet = if self.profile.pet_name.trim().is_empty() {
            "tu mascota".to_string()
        } else {
            self.profile.pet_name.trim().to_string()
        };
        let (label, edit_text, show_name, show_edit, show_prompt, show_preview) = match self.step {
            0 => (
                "¡Hola! Soy Virtual Pet - By Rayas.\n\n¿Cómo quieres que te llame tu mascota?".to_string(),
                self.profile.user_name.clone(), true, false, false, false,
            ),
            1 => (
                format!(
                    "¿Cómo se va a llamar tu mascota, {}?",
                    self.profile.user_name.trim()
                ),
                self.profile.pet_name.clone(), true, false, false, false,
            ),
            2 => (
                format!(
                    "Describe brevemente a {pet}: qué es, colores, ropa, accesorios y personalidad.\nEjemplo: «un ajolote rosa con sombrero de paja, mochila azul y cara de travieso»."
                ),
                self.profile.description.clone(), false, true, false, false,
            ),
            3 => (
                format!(
                    "Este es el prompt para crear la plantilla de {pet}.\nCópialo, pégalo en tu generador de imágenes favorito y sube aquí la hoja 8×8 que te dé. El programa espera guardando todo: si lo cierras, al volver sigues en este paso."
                ),
                String::new(), false, false, true, false,
            ),
            _ => (
                format!(
                    "Vista previa de {pet}: así se ven las 8 filas animadas (idle, caminar, correr, trepar, caer, dormir, caja, escribir). Si te late, que nazca; si no, cambia la plantilla."
                ),
                String::new(), false, false, false, true,
            ),
        };
        self.layout();
        set_text(self.label, &label);
        set_text(self.error_label, "");
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), 0);
            ShowWindow(
                self.error_label,
                if show_name || show_edit {
                    SW_SHOW
                } else {
                    SW_HIDE
                },
            );
            ShowWindow(self.name_edit, if show_name { SW_SHOW } else { SW_HIDE });
            ShowWindow(self.edit, if show_edit { SW_SHOW } else { SW_HIDE });
            ShowWindow(
                self.prompt_edit,
                if show_prompt { SW_SHOW } else { SW_HIDE },
            );
            ShowWindow(self.preview, if show_preview { SW_SHOW } else { SW_HIDE });
            ShowWindow(
                self.btn_copy,
                if self.step == 3 { SW_SHOW } else { SW_HIDE },
            );
            ShowWindow(
                self.btn_upload,
                if self.step >= 3 { SW_SHOW } else { SW_HIDE },
            );
            EnableWindow(self.btn_back, if self.step > 0 { 1 } else { 0 });
        }
        if show_name {
            set_text(self.name_edit, &edit_text);
            unsafe { SetFocus(self.name_edit) };
        }
        if show_edit {
            set_text(self.edit, &edit_text);
            unsafe { SetFocus(self.edit) };
        }
        if show_prompt {
            let prompt = crate::prompt::base_prompt(&self.profile);
            set_text(self.prompt_edit, &prompt);
            let _ = std::fs::create_dir_all(app_dir());
            let _ = std::fs::write(prompt_path(), &prompt);
        }
        set_text(
            self.btn_upload,
            if self.step == 4 {
                "Cambiar plantilla…"
            } else {
                "Subir plantilla…"
            },
        );
        let next_label = match self.step {
            3 if self.has_existing => Some("Usar mi plantilla actual"),
            3 => None,
            4 => Some("¡Que nazca mi mascota!"),
            _ => Some("Siguiente"),
        };
        unsafe {
            match next_label {
                Some(t) => {
                    set_text(self.btn_next, t);
                    ShowWindow(self.btn_next, SW_SHOW);
                }
                None => {
                    ShowWindow(self.btn_next, SW_HIDE);
                }
            }
        }
        if show_preview {
            set_preview_ptr(self.pending.as_ref());
            unsafe { InvalidateRect(self.preview, ptr::null(), 0) };
        }
    }

    fn next(&mut self) {
        self.capture_edit();
        if self.step <= 2 {
            let value = match self.step {
                0 => self.profile.user_name.clone(),
                1 => self.profile.pet_name.clone(),
                _ => self.profile.description.clone(),
            };
            if let Some(err) = crate::ui_model::wizard_field_error(self.step, &value) {
                // Mensaje junto al campo, sin culpar (doc 02).
                set_text(self.error_label, err);
                unsafe {
                    SetFocus(if self.step <= 1 {
                        self.name_edit
                    } else {
                        self.edit
                    })
                };
                return;
            }
            save_profile(&self.profile);
            self.step += 1;
            self.refresh();
            return;
        }
        // Paso 4 (con plantilla actual) y 5 (vista previa aceptada).
        save_profile(&self.profile);
        set_preview_ptr(None);
        self.result = Some((self.profile.clone(), self.pending.take()));
        unsafe { DestroyWindow(self.hwnd) };
    }

    fn back(&mut self) {
        self.capture_edit();
        save_profile(&self.profile);
        if self.step > 0 {
            self.step -= 1;
            self.refresh();
        }
    }

    fn upload(&mut self) {
        if let Some(path) = pick_sheet(self.hwnd) {
            match Sheet::from_path(&path) {
                Ok(sheet) => {
                    set_preview_ptr(None);
                    self.pending = Some(sheet);
                    self.step = 4;
                    self.refresh();
                }
                Err(e) => msg_box(self.hwnd, &e, true),
            }
        }
    }

    fn close(&mut self) {
        self.capture_edit();
        save_profile(&self.profile);
        set_preview_ptr(None);
        self.result = None;
        unsafe { DestroyWindow(self.hwnd) };
    }
}

extern "system" fn wizard_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WizardState;
        match msg {
            WM_PAINT => {
                let step = if state_ptr.is_null() {
                    0
                } else {
                    (*state_ptr).step
                };
                paint_header_progress(hwnd, "Virtual Pet - By Rayas", 64, Some(step));
                0
            }
            WM_ERASEBKGND => erase_bg(w, hwnd),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
                // El mensaje de error va en rojo junto al campo.
                if msg == WM_CTLCOLORSTATIC
                    && !state_ptr.is_null()
                    && l as HWND == (*state_ptr).error_label
                {
                    let pal = ui_palette();
                    SetTextColor(w as HDC, pal.error.colorref());
                    SetBkColor(w as HDC, pal.fondo.colorref());
                    return ui_brush(0);
                }
                ctl_color(msg, w).unwrap_or(0)
            }
            WM_COMMAND => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    match w & 0xFFFF {
                        1 => state.next(),
                        2 => state.back(),
                        3 => {
                            let prompt = crate::prompt::base_prompt(&state.profile);
                            if copy_to_clipboard(hwnd, &prompt) {
                                msg_box(
                                    hwnd,
                                    "Prompt copiado. Pégalo en tu generador de imágenes y luego sube la plantilla aquí.",
                                    false,
                                );
                            } else {
                                msg_box(
                                    hwnd,
                                    "No pude copiarlo, pero quedó guardado en prompt.txt en la carpeta de ajustes.",
                                    true,
                                );
                            }
                        }
                        4 => state.upload(),
                        5 => state.close(),
                        _ => {}
                    }
                }
                0
            }
            WM_CLOSE => {
                if !state_ptr.is_null() {
                    (*state_ptr).close();
                } else {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_DESTROY => {
                if !state_ptr.is_null() {
                    (*state_ptr).done = true;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

/// Corre el asistente. Devuelve el perfil y la plantilla nueva
/// aceptada (o None en la plantilla si se quedó la actual).
/// `None` = canceló/cerró sin terminar: no nace mascota nueva.
fn run_wizard(
    owner: HWND,
    profile: crate::prompt::Profile,
    has_existing: bool,
    start_at_beginning: bool,
) -> Option<(crate::prompt::Profile, Option<Sheet>)> {
    register_ui_class("VirtualPetPreview", preview_proc);
    register_ui_class("VirtualPetAsistente", wizard_proc);
    let step = if start_at_beginning {
        0
    } else if profile.is_complete() {
        3
    } else if profile.user_name.trim().is_empty() {
        0
    } else if profile.pet_name.trim().is_empty() {
        1
    } else {
        2
    };
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetAsistente");
        let (dw, dh) = (640, 664);
        let (dx, dy) = centered_pos(dw, dh);
        let title = wide("Virtual Pet - By Rayas — Crea tu mascota");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            dx,
            dy,
            dw,
            dh,
            owner,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return None;
        }
        let label = make_child(hwnd, "STATIC", "", 0, 20, 76, dw - 40, 68, 0);
        set_ui_font(label, 16, 400);
        let error_label = make_child(hwnd, "STATIC", "", 0, 20, 198, dw - 40, 40, 0);
        set_ui_font(error_label, 14, 600);
        // Pasos 1 y 2: una sola línea (sin ES_MULTILINE), Enter avanza.
        let name_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
            20,
            152,
            dw - 40,
            38,
            12,
        );
        SendMessageW(name_edit, EM_SETLIMITTEXT, 40, 0);
        NAME_EDIT_OLD_PROC = SetWindowLongPtrW(
            name_edit,
            GWLP_WNDPROC,
            name_edit_proc as *const () as isize,
        );
        let edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_MULTILINE | ES_AUTOVSCROLL | WS_VSCROLL,
            20,
            152,
            dw - 40,
            120,
            10,
        );
        let prompt_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL,
            20,
            152,
            dw - 40,
            400,
            11,
        );
        let preview = make_child(
            hwnd,
            "VirtualPetPreview",
            "",
            WS_BORDER,
            136,
            152,
            368,
            400,
            0,
        );
        SetTimer(preview, 7, 150, 0);
        let btn_back = make_child(hwnd, "BUTTON", "Atrás", WS_TABSTOP, 20, dh - 88, 90, 36, 2);
        let btn_copy = make_child(
            hwnd,
            "BUTTON",
            "Copiar prompt",
            WS_TABSTOP,
            120,
            dh - 88,
            140,
            36,
            3,
        );
        let btn_upload = make_child(
            hwnd,
            "BUTTON",
            "Subir plantilla…",
            WS_TABSTOP,
            270,
            dh - 88,
            160,
            36,
            4,
        );
        let btn_next = make_child(
            hwnd,
            "BUTTON",
            "Siguiente",
            1 | WS_TABSTOP,
            440,
            dh - 88,
            180,
            36,
            1,
        );

        let mut state = Box::new(WizardState {
            step,
            profile,
            has_existing,
            pending: None,
            result: None,
            done: false,
            hwnd,
            label,
            error_label,
            edit,
            name_edit,
            prompt_edit,
            preview,
            btn_back,
            btn_next,
            btn_copy,
            btn_upload,
        });
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            &mut *state as *mut WizardState as isize,
        );
        state.refresh();
        if owner != 0 {
            EnableWindow(owner, 0);
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        let state_ptr = Box::into_raw(state);
        modal_loop(&|| (*state_ptr).done);
        if owner != 0 {
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        set_preview_ptr(None);
        let mut state = Box::from_raw(state_ptr);
        state.result.take()
    }
}

// --- ventana de estilos y temáticas ---
struct ThemeEntry {
    slug: String,
    name: String,
    date_label: String,
    outfit: String,
    custom: bool,
}

struct ThemesState {
    app: *mut App,
    profile: crate::prompt::Profile,
    customs: Vec<crate::seasonal::CustomTheme>,
    entries: Vec<ThemeEntry>,
    selected: usize,
    preview_sheet: Option<Sheet>,
    done: bool,
    hwnd: HWND,
    list: HWND,
    status: HWND,
    prompt_edit: HWND,
    preview: HWND,
    chk_auto: HWND,
    btn_use: HWND,
    btn_remove: HWND,
    btn_delete_custom: HWND,
}

fn theme_entries(customs: &[crate::seasonal::CustomTheme]) -> Vec<ThemeEntry> {
    let mut out: Vec<ThemeEntry> = crate::seasonal::THEMES
        .iter()
        .map(|t| ThemeEntry {
            slug: t.slug.to_string(),
            name: t.name.to_string(),
            date_label: if t.third_sunday_june {
                "tercer domingo de junio".to_string()
            } else if t.span_days == 2 {
                format!(
                    "{}-{} {}",
                    t.day,
                    t.day + 1,
                    MONTH_NAMES[(t.month - 1) as usize]
                )
            } else {
                format!("{} {}", t.day, MONTH_NAMES[(t.month - 1) as usize])
            },
            outfit: crate::prompt::theme_outfit(t.slug).to_string(),
            custom: false,
        })
        .collect();
    for c in customs {
        out.push(ThemeEntry {
            slug: c.slug.clone(),
            name: c.name.clone(),
            date_label: format!("{} {}", c.day, MONTH_NAMES[(c.month - 1) as usize]),
            outfit: if c.extra.trim().is_empty() {
                format!(
                    "festive outfit for {} matching the celebration, keeping its face and identity fully visible",
                    c.name
                )
            } else {
                c.extra.trim().to_string()
            },
            custom: true,
        });
    }
    out
}

impl ThemesState {
    fn refresh_list(&mut self, select: usize) {
        self.entries = theme_entries(&self.customs);
        unsafe {
            SendMessageW(self.list, LB_RESETCONTENT, 0, 0);
            for e in &self.entries {
                let estado = if theme_sheet_available(&e.slug) {
                    "✓ Lista"
                } else {
                    "○ Sin plantilla"
                };
                let label = format!("{} ({}) — {}", e.name, e.date_label, estado);
                let w = wide(&label);
                SendMessageW(self.list, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
            }
            self.selected = select.min(self.entries.len().saturating_sub(1));
            SendMessageW(self.list, LB_SETCURSEL, self.selected, 0);
        }
        self.refresh_selection();
    }

    fn refresh_selection(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        let (slug, name, date_label, outfit, custom) = (
            entry.slug.clone(),
            entry.name.clone(),
            entry.date_label.clone(),
            entry.outfit.clone(),
            entry.custom,
        );
        let has = theme_sheet_available(&slug);
        set_text(
            self.status,
            &format!(
                "{name} — {date_label}. Estado: {}. Se pone sola 2 días antes, el día y 1 después, solo si ya subiste su plantilla.",
                if has { "✓ Lista" } else { "○ Sin plantilla" }
            ),
        );
        let prompt = crate::prompt::theme_prompt(&self.profile, &name, &outfit);
        set_text(self.prompt_edit, &prompt);
        set_preview_ptr(None);
        self.preview_sheet = if has {
            Sheet::from_path(&theme_sheet_path(&slug)).ok()
        } else {
            None
        };
        set_preview_ptr(self.preview_sheet.as_ref());
        unsafe {
            InvalidateRect(self.preview, ptr::null(), 0);
            EnableWindow(self.btn_use, if has { 1 } else { 0 });
            EnableWindow(self.btn_remove, if has { 1 } else { 0 });
            ShowWindow(
                self.btn_delete_custom,
                if custom { SW_SHOW } else { SW_HIDE },
            );
        }
    }

    fn current_prompt(&self) -> String {
        match self.entries.get(self.selected) {
            Some(e) => crate::prompt::theme_prompt(&self.profile, &e.name, &e.outfit),
            None => String::new(),
        }
    }

    fn upload(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        let (slug, name) = (entry.slug.clone(), entry.name.clone());
        let Some(path) = pick_sheet(self.hwnd) else {
            return;
        };
        match Sheet::from_path(&path) {
            Ok(sheet) => {
                if !preview_accept(self.hwnd, &format!("Vista previa — {name}"), sheet) {
                    return;
                }
                let Some(sheet) = take_preview_sheet() else {
                    return;
                };
                let _ = std::fs::create_dir_all(tematicas_dir());
                match sheet.save_png(&theme_sheet_path(&slug)) {
                    Ok(()) => {
                        unsafe {
                            let app = &mut *self.app;
                            app.seasonal_failed.retain(|f| f != &slug);
                            // Si esa temática está puesta (automática o
                            // a mano), se refresca en pantalla.
                            if app.seasonal.active_slug() == Some(slug.as_str())
                                || app.cfg.style == seasonal_style_name(&slug)
                            {
                                if let Ok(sh) = Sheet::from_path(&theme_sheet_path(&slug)) {
                                    app.sheet = sh;
                                    app.rendered_key = (u32::MAX, 0, false, 0);
                                    app.present();
                                }
                            } else if let Some(msg) = app.check_seasonal() {
                                app.say_force(&msg, 4.5);
                            }
                        }
                        let sel = self.selected;
                        self.refresh_list(sel);
                    }
                    Err(e) => msg_box(
                        self.hwnd,
                        &format!("No pude guardar la plantilla de {name}: {e}"),
                        true,
                    ),
                }
            }
            Err(e) => msg_box(self.hwnd, &e, true),
        }
    }

    fn remove_sheet(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        let (slug, name) = (entry.slug.clone(), entry.name.clone());
        if !confirm_box(
            self.hwnd,
            &format!("¿Quitar la plantilla de {name}? Podrás subir otra cuando quieras."),
        ) {
            return;
        }
        let _ = std::fs::remove_file(theme_sheet_path(&slug));
        unsafe {
            let app = &mut *self.app;
            if app.seasonal.active_slug() == Some(slug.as_str())
                || app.cfg.style == seasonal_style_name(&slug)
            {
                app.reset_sheet();
            }
        }
        let sel = self.selected;
        self.refresh_list(sel);
    }

    fn use_now(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        let (slug, name) = (entry.slug.clone(), entry.name.clone());
        unsafe {
            (*self.app).apply_thematic_manual(&slug, &name);
        }
        self.close();
    }

    fn add_custom(&mut self) {
        let Some((name, month, day, extra)) = custom_theme_dialog(self.hwnd) else {
            return;
        };
        let base_slug = format!("personalizada-{}", slugify(&name));
        let mut slug = base_slug.clone();
        let mut n = 2;
        while self.customs.iter().any(|c| c.slug == slug)
            || crate::seasonal::theme_by_slug(&slug).is_some()
        {
            slug = format!("{base_slug}-{n}");
            n += 1;
        }
        self.customs.push(crate::seasonal::CustomTheme {
            slug,
            name,
            month,
            day,
            extra,
        });
        save_custom_themes(&self.customs);
        unsafe {
            (*self.app).custom_themes = self.customs.clone();
        }
        let sel = self.entries.len();
        self.refresh_list(sel);
    }

    fn delete_custom(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        if !entry.custom {
            return;
        }
        let (slug, name) = (entry.slug.clone(), entry.name.clone());
        if !confirm_box(
            self.hwnd,
            &format!("¿Borrar la temática personalizada «{name}» y su plantilla?"),
        ) {
            return;
        }
        let _ = std::fs::remove_file(theme_sheet_path(&slug));
        self.customs.retain(|c| c.slug != slug);
        save_custom_themes(&self.customs);
        unsafe {
            let app = &mut *self.app;
            app.custom_themes = self.customs.clone();
            if app.seasonal.active_slug() == Some(slug.as_str())
                || app.cfg.style == seasonal_style_name(&slug)
            {
                app.reset_sheet();
            }
        }
        let sel = self.selected.saturating_sub(1);
        self.refresh_list(sel);
    }

    fn close(&mut self) {
        set_preview_ptr(None);
        unsafe { DestroyWindow(self.hwnd) };
    }
}

extern "system" fn themes_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ThemesState;
        match msg {
            WM_PAINT => {
                paint_header(hwnd, "Estilos y temáticas", 56);
                0
            }
            WM_ERASEBKGND => erase_bg(w, hwnd),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
                ctl_color(msg, w).unwrap_or(0)
            }
            WM_COMMAND => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let id = w & 0xFFFF;
                    let notify = w >> 16;
                    match id {
                        20 if notify == LBN_SELCHANGE => {
                            let sel = SendMessageW(state.list, LB_GETCURSEL, 0, 0);
                            if sel >= 0 {
                                state.selected = sel as usize;
                                state.refresh_selection();
                            }
                        }
                        1 => {
                            let prompt = state.current_prompt();
                            if copy_to_clipboard(hwnd, &prompt) {
                                msg_box(hwnd, "Prompt de la temática copiado.", false);
                            } else {
                                msg_box(hwnd, "No pude copiar el prompt.", true);
                            }
                        }
                        2 => state.upload(),
                        3 => state.use_now(),
                        4 => state.remove_sheet(),
                        5 => state.add_custom(),
                        6 => state.delete_custom(),
                        7 => {
                            let app = &mut *state.app;
                            app.toggle_seasonal();
                            SendMessageW(
                                state.chk_auto,
                                BM_SETCHECK,
                                if app.cfg.seasonal { 1 } else { 0 },
                                0,
                            );
                        }
                        8 => state.close(),
                        _ => {}
                    }
                }
                0
            }
            WM_CLOSE => {
                if !state_ptr.is_null() {
                    (*state_ptr).close();
                } else {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_DESTROY => {
                if !state_ptr.is_null() {
                    (*state_ptr).done = true;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

fn open_themes_window(app: &mut App) {
    register_ui_class("VirtualPetPreview", preview_proc);
    register_ui_class("VirtualPetTematicas", themes_proc);
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetTematicas");
        let (dw, dh) = (860, 784);
        let (dx, dy) = centered_pos(dw, dh);
        let pet = if app.profile.pet_name.trim().is_empty() {
            "tu mascota".to_string()
        } else {
            app.profile.pet_name.trim().to_string()
        };
        let title = wide(&format!(
            "Estilos y temáticas de {pet} — Virtual Pet - By Rayas"
        ));
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            dx,
            dy,
            dw,
            dh,
            app.hwnd,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return;
        }
        let (cw, ch) = client_size(hwnd);
        let btn_y = ch - 16 - 36;
        let prompt_h = 110;
        let prompt_y = btn_y - 14 - prompt_h;
        let list_h = (prompt_y - 32 - 116).max(120);
        make_child(hwnd, "STATIC",
            "Elige una temática, copia su prompt, genera la hoja 8×8 con tu descripción y súbela. Solo se pone sola si ya subiste su plantilla.",
            0, 16, 72, cw - 32, 34, 0);
        let list = make_child(
            hwnd,
            "LISTBOX",
            "",
            WS_BORDER | WS_VSCROLL | WS_TABSTOP | LBS_NOTIFY | LBS_HASSTRINGS,
            16,
            116,
            330,
            list_h,
            20,
        );
        let preview = make_child(
            hwnd,
            "VirtualPetPreview",
            "",
            WS_BORDER,
            362,
            116,
            230,
            list_h,
            0,
        );
        SetTimer(preview, 7, 150, 0);
        let side_w = (cw - 608 - 16).max(120);
        let status = make_child(hwnd, "STATIC", "", 0, 608, 116, side_w, 110, 0);
        let btn_use = make_child(
            hwnd,
            "BUTTON",
            "Usar ahora",
            WS_TABSTOP,
            608,
            234,
            side_w,
            34,
            3,
        );
        let btn_remove = make_child(
            hwnd,
            "BUTTON",
            "Quitar plantilla",
            WS_TABSTOP,
            608,
            276,
            side_w,
            34,
            4,
        );
        let btn_delete_custom = make_child(
            hwnd,
            "BUTTON",
            "Borrar temática",
            WS_TABSTOP,
            608,
            318,
            side_w,
            34,
            6,
        );
        let chk_auto = make_child(
            hwnd,
            "BUTTON",
            "Temáticas automáticas",
            BS_AUTOCHECKBOX | WS_TABSTOP,
            608,
            364,
            side_w,
            28,
            7,
        );
        SendMessageW(
            chk_auto,
            BM_SETCHECK,
            if app.cfg.seasonal { 1 } else { 0 },
            0,
        );
        make_child(
            hwnd,
            "STATIC",
            "Prompt de la temática elegida:",
            0,
            16,
            prompt_y - 24,
            330,
            20,
            0,
        );
        let prompt_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL,
            16,
            prompt_y,
            cw - 32,
            prompt_h,
            21,
        );
        make_child(
            hwnd,
            "BUTTON",
            "Copiar prompt",
            WS_TABSTOP,
            16,
            btn_y,
            150,
            36,
            1,
        );
        make_child(
            hwnd,
            "BUTTON",
            "Subir plantilla…",
            1 | WS_TABSTOP,
            176,
            btn_y,
            180,
            36,
            2,
        );
        make_child(
            hwnd,
            "BUTTON",
            "Temática personalizada…",
            WS_TABSTOP,
            366,
            btn_y,
            220,
            36,
            5,
        );
        make_child(
            hwnd,
            "BUTTON",
            "Cerrar",
            WS_TABSTOP,
            cw - 126,
            btn_y,
            110,
            36,
            8,
        );
        let mut state = Box::new(ThemesState {
            app: app as *mut App,
            profile: app.profile.clone(),
            customs: app.custom_themes.clone(),
            entries: Vec::new(),
            selected: 0,
            preview_sheet: None,
            done: false,
            hwnd,
            list,
            status,
            prompt_edit,
            preview,
            chk_auto,
            btn_use,
            btn_remove,
            btn_delete_custom,
        });
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            &mut *state as *mut ThemesState as isize,
        );
        state.refresh_list(0);
        EnableWindow(app.hwnd, 0);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        let state_ptr = Box::into_raw(state);
        modal_loop(&|| (*state_ptr).done);
        EnableWindow(app.hwnd, 1);
        SetForegroundWindow(app.hwnd);
        set_preview_ptr(None);
        drop(Box::from_raw(state_ptr));
    }
}

// --- diálogo: temática personalizada ---
struct CustomThemeForm {
    error_label: HWND,
    name_edit: HWND,
    day_edit: HWND,
    month_edit: HWND,
    extra_edit: HWND,
    result: Option<(String, u32, u32, String)>,
    done: bool,
}

extern "system" fn custom_theme_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut CustomThemeForm;
        match msg {
            WM_PAINT => {
                paint_header(hwnd, "Temática personalizada", 56);
                0
            }
            WM_ERASEBKGND => erase_bg(w, hwnd),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
                if msg == WM_CTLCOLORSTATIC
                    && !state_ptr.is_null()
                    && l as HWND == (*state_ptr).error_label
                {
                    let pal = ui_palette();
                    SetTextColor(w as HDC, pal.error.colorref());
                    SetBkColor(w as HDC, pal.fondo.colorref());
                    return ui_brush(0);
                }
                ctl_color(msg, w).unwrap_or(0)
            }
            WM_COMMAND => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    match w & 0xFFFF {
                        1 => {
                            let name = read_text(state.name_edit, 256).trim().to_string();
                            let day: u32 =
                                read_text(state.day_edit, 16).trim().parse().unwrap_or(0);
                            let month: u32 =
                                read_text(state.month_edit, 16).trim().parse().unwrap_or(0);
                            let extra = read_text(state.extra_edit, 2048).trim().to_string();
                            if let Some(err) =
                                crate::ui_model::custom_theme_error(&name, day, month)
                            {
                                set_text(state.error_label, err);
                            } else {
                                state.result = Some((name, month, day, extra));
                                DestroyWindow(hwnd);
                            }
                        }
                        2 => {
                            DestroyWindow(hwnd);
                        }
                        _ => {}
                    }
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                if !state_ptr.is_null() {
                    (*state_ptr).done = true;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

fn custom_theme_dialog(owner: HWND) -> Option<(String, u32, u32, String)> {
    register_ui_class("VirtualPetPersonalizada", custom_theme_proc);
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("VirtualPetPersonalizada");
        let (dw, dh) = (480, 500);
        let (dx, dy) = centered_pos(dw, dh);
        let title = wide("Temática personalizada — Virtual Pet - By Rayas");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            dx,
            dy,
            dw,
            dh,
            owner,
            0,
            instance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return None;
        }
        let (cw, ch) = client_size(hwnd);
        let btn_y = ch - 16 - 36;
        make_child(
            hwnd,
            "STATIC",
            "Nombre de la temática (ej. Mi cumpleaños):",
            0,
            16,
            74,
            cw - 32,
            20,
            0,
        );
        let name_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
            16,
            98,
            cw - 32,
            28,
            10,
        );
        make_child(hwnd, "STATIC", "Día:", 0, 16, 138, 60, 20, 0);
        let day_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_NUMBER | ES_AUTOHSCROLL,
            76,
            134,
            70,
            28,
            11,
        );
        make_child(hwnd, "STATIC", "Mes (1-12):", 0, 170, 138, 90, 20, 0);
        let month_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_NUMBER | ES_AUTOHSCROLL,
            264,
            134,
            70,
            28,
            12,
        );
        make_child(
            hwnd,
            "STATIC",
            "Descripción extra para el prompt (outfit, accesorios, ambiente):",
            0,
            16,
            176,
            cw - 32,
            20,
            0,
        );
        let extra_edit = make_child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | ES_MULTILINE | ES_AUTOVSCROLL | WS_VSCROLL,
            16,
            200,
            cw - 32,
            (btn_y - 58 - 200).max(60),
            13,
        );
        let error_label = make_child(hwnd, "STATIC", "", 0, 16, btn_y - 50, cw - 32, 36, 0);
        set_ui_font(error_label, 14, 600);
        make_child(
            hwnd,
            "BUTTON",
            "Crear temática",
            1 | WS_TABSTOP,
            cw - 270,
            btn_y,
            160,
            36,
            1,
        );
        make_child(
            hwnd,
            "BUTTON",
            "Cancelar",
            WS_TABSTOP,
            cw - 100,
            btn_y,
            84,
            36,
            2,
        );
        let mut state = Box::new(CustomThemeForm {
            error_label,
            name_edit,
            day_edit,
            month_edit,
            extra_edit,
            result: None,
            done: false,
        });
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            &mut *state as *mut CustomThemeForm as isize,
        );
        if owner != 0 {
            EnableWindow(owner, 0);
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        SetFocus(name_edit);
        let state_ptr = Box::into_raw(state);
        modal_loop(&|| (*state_ptr).done);
        if owner != 0 {
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        let mut state = Box::from_raw(state_ptr);
        state.result.take()
    }
}
