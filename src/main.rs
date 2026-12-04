#![windows_subsystem = "windows"]
#![allow(non_snake_case, static_mut_refs)]

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicU32, AtomicU64, AtomicUsize, Ordering};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HANDLE = *mut c_void;
type HMENU = *mut c_void;

const PROCESS_ALL_ACCESS: u32 = 0x001F0FFF;
const MEM_COMMIT: u32 = 0x1000;
const PAGE_READWRITE: u32 = 0x04;

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const ES_NUMBER: u32 = 0x2000;
const BS_PUSHBUTTON: u32 = 0;
const SS_LEFT: u32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_HSCROLL: u32 = 0x0114;
const WM_SETFONT: u32 = 0x0030;
const WM_GETTEXT: u32 = 0x000D;
const WM_GETTEXTLENGTH: u32 = 0x000E;
const COLOR_WINDOW: i32 = 5;
const EN_CHANGE: usize = 0x0300;

const BM_SETCHECK: usize = 0x00F1;
const BM_GETCHECK: usize = 0x00F0;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const TBM_SETRANGEMIN: usize = 0x0407;
const TBM_SETRANGEMAX: usize = 0x0408;
const TBM_SETPOS: usize = 0x0405;
const TBM_GETPOS: usize = 0x0400;

const ID_BROWSE: usize = 1001;
const ID_LAUNCH: usize = 1002;
const ID_EDIT: usize = 1003;
const ID_FOV: usize = 1004;
const ID_FOVCHK: usize = 1005;

const GAME_EXE: &str = "petitplanet.exe";

static FPS: AtomicI32 = AtomicI32::new(240);
static FOV: AtomicI32 = AtomicI32::new(70);
static FOV_ON: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(true);
static INIT_GUARD: AtomicBool = AtomicBool::new(false);
static GAME_PID: AtomicU32 = AtomicU32::new(0);
static mut H_PATH: HWND = null_mut();
static mut H_EDIT: HWND = null_mut();
static mut H_SLIDER: HWND = null_mut();
static mut H_FOVVAL: HWND = null_mut();
static mut H_FOVCHK: HWND = null_mut();
static mut H_BG: HANDLE = null_mut();
static mut GAME_DIR: Option<String> = None;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(p: *const u16) -> String {
    let mut n = 0usize;
    unsafe {
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}

fn cfg_dir() -> String {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    format!("{}\\StarryFps", base)
}

fn load_cfg() -> (Option<String>, i32, i32, bool) {
    let mut dir = None;
    let mut fps = 240;
    let mut fov = 70;
    let mut fov_on = false;
    if let Ok(s) = std::fs::read_to_string(format!("{}\\config.ini", cfg_dir())) {
        for line in s.lines() {
            let l = line.trim();
            if let Some(v) = l.strip_prefix("dir=") {
                if !v.is_empty() {
                    dir = Some(v.to_string());
                }
            } else if let Some(v) = l.strip_prefix("fps=") {
                if let Ok(n) = v.parse::<i32>() {
                    if n > 0 && n <= 1000 {
                        fps = n;
                    }
                }
            } else if let Some(v) = l.strip_prefix("fov=") {
                if let Ok(n) = v.parse::<i32>() {
                    if n >= 30 && n <= 120 {
                        fov = n;
                    }
                }
            } else if let Some(v) = l.strip_prefix("fov_on=") {
                fov_on = v.trim() == "1";
            }
        }
    }
    (dir, fps, fov, fov_on)
}

fn save_cfg() {
    unsafe {
        let d = GAME_DIR.clone().unwrap_or_default();
        let _ = std::fs::create_dir_all(cfg_dir());
        let _ = std::fs::write(
            format!("{}\\config.ini", cfg_dir()),
            format!(
                "dir={}\nfps={}\nfov={}\nfov_on={}\n",
                d,
                FPS.load(Ordering::Relaxed),
                FOV.load(Ordering::Relaxed),
                if FOV_ON.load(Ordering::Relaxed) { 1 } else { 0 }
            ),
        );
    }
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const WNDCLASSEXW) -> u16;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, inst: HINSTANCE, param: *mut c_void) -> HWND;
    fn DefWindowProcW(h: HWND, msg: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut MSG, h: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn DispatchMessageW(m: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn SendMessageW(h: HWND, msg: usize, w: usize, l: isize) -> isize;
    fn SetWindowTextW(h: HWND, s: *const u16) -> i32;
    fn ShowWindow(h: HWND, cmd: i32) -> i32;
    fn UpdateWindow(h: HWND) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn MessageBoxW(h: HWND, text: *const u16, cap: *const u16, ty: u32) -> i32;
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetLastError() -> u32;
    fn GetDC(h: HWND) -> HANDLE;
    fn ReleaseDC(h: HWND, dc: HANDLE) -> i32;
    fn LoadCursorW(h: HINSTANCE, name: *const u16) -> HANDLE;
    fn FindWindowW(class: *const u16, name: *const u16) -> HWND;
    fn SetForegroundWindow(h: HWND) -> i32;
    fn DestroyWindow(h: HWND) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn IsWindowEnabled(h: HWND) -> i32;
    fn EnableWindow(h: HWND, b: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, outprec: u32, clipprec: u32, quality: u32, pitch: u32, face: *const u16) -> HANDLE;
    fn GetDeviceCaps(dc: HANDLE, index: i32) -> i32;
    fn CreateSolidBrush(c: u32) -> HANDLE;
    fn SetTextColor(dc: HANDLE, c: u32) -> u32;
    fn SetBkMode(dc: HANDLE, m: i32) -> i32;
    fn FillRect(dc: HANDLE, r: *const RECT, b: HANDLE) -> i32;
    fn GetClientRect(h: HWND, r: *mut RECT) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> HINSTANCE;
    fn SHBrowseForFolderW(bi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, path: *mut u16) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(p: *mut c_void);
}

#[link(name = "advapi32")]
extern "system" {
    fn IsUserAnAdmin() -> i32;
    fn RegOpenKeyExW(k: HANDLE, sub: *const u16, opt: u32, acc: u32, out: *mut HANDLE) -> i32;
    fn RegEnumKeyExW(k: HANDLE, i: u32, name: *mut u16, len: *mut u32, res: *mut u32, class: *mut u16, clen: *mut u32, ft: *mut c_void) -> i32;
    fn RegQueryValueExW(k: HANDLE, name: *const u16, res: *mut u32, ty: *mut u32, data: *mut u8, len: *mut u32) -> i32;
    fn RegCloseKey(k: HANDLE) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn CloseHandle(h: HANDLE) -> i32;
    fn ReadProcessMemory(h: HANDLE, addr: *const c_void, buf: *mut c_void, size: usize, read: *mut usize) -> i32;
    fn WriteProcessMemory(h: HANDLE, addr: *mut c_void, buf: *const c_void, size: usize, written: *mut usize) -> i32;
    fn VirtualProtectEx(h: HANDLE, addr: *mut c_void, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAllocEx(h: HANDLE, addr: *mut c_void, size: usize, alloc: u32, prot: u32) -> *mut c_void;
    fn VirtualQueryEx(h: HANDLE, addr: *const c_void, info: *mut MemInfo, len: usize) -> usize;
    fn K32GetModuleFileNameExW(h_process: HANDLE, h_module: HANDLE, buf: *mut u16, size: u32) -> u32;
    fn K32EnumProcessModulesEx(h_process: HANDLE, list: *mut HANDLE, size: u32, needed: *mut u32, filter: u32) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(h: HANDLE, e: *mut PEntry) -> i32;
    fn Process32NextW(h: HANDLE, e: *mut PEntry) -> i32;
    fn Sleep(ms: u32);
    fn SetThreadPriority(t: HANDLE, p: i32) -> i32;
    fn GetCurrentThread() -> HANDLE;
    fn SetThreadAffinityMask(t: HANDLE, m: usize) -> usize;
    fn CreateThread(attr: *mut c_void, stack: usize, start: usize, param: *mut c_void, flags: u32, tid: *mut u32) -> HANDLE;
    fn QueryPerformanceFrequency(o: *mut i64) -> i32;
    fn QueryPerformanceCounter(o: *mut i64) -> i32;
    fn Thread32First(h: HANDLE, e: *mut TEntry) -> i32;
    fn Thread32Next(h: HANDLE, e: *mut TEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, tid: u32) -> HANDLE;
    fn SuspendThread(h: HANDLE) -> u32;
    fn ResumeThread(h: HANDLE) -> u32;
}

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: usize,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HANDLE,
    hCursor: HANDLE,
    hbrBackground: HANDLE,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: HANDLE,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: usize,
    lParam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct MemInfo {
    base: usize,
    alloc_base: usize,
    alloc_protect: u32,
    _p0: u32,
    region_size: usize,
    state: u32,
    protect: u32,
    ty: u32,
    _p1: u32,
}

#[repr(C)]
struct PEntry {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[repr(C)]
struct TEntry {
    dw_size: u32,
    cnt_usage: u32,
    th32_thread_id: u32,
    owner_pid: u32,
    base_pri: i32,
    delta_pri: i32,
    flags: u32,
}

#[repr(C)]
struct BROWSEINFOW {
    hwnd: HWND,
    pidl_root: *mut c_void,
    display_name: *mut u16,
    title: *const u16,
    flags: u32,
    callback: *mut c_void,
    lparam: isize,
    image: i32,
}

struct Pe {
    data: Vec<u8>,
    secs: Vec<(usize, usize, usize, usize, u32)>,
}

impl Pe {
    fn load(path: &str) -> Option<Pe> {
        let data = std::fs::read(path).ok()?;
        let e = u32::from_le_bytes(data.get(0x3c..0x40)?.try_into().ok()?) as usize;
        let coff = e + 4;
        let nsec = u16::from_le_bytes(data.get(coff + 2..coff + 4)?.try_into().ok()?) as usize;
        let optsz = u16::from_le_bytes(data.get(coff + 16..coff + 18)?.try_into().ok()?) as usize;
        let opt = coff + 20;
        let mut secs = Vec::new();
        let so = opt + optsz;
        for i in 0..nsec {
            let o = so + i * 40;
            let vsize = u32::from_le_bytes(data.get(o + 8..o + 12)?.try_into().ok()?) as usize;
            let vaddr = u32::from_le_bytes(data.get(o + 12..o + 16)?.try_into().ok()?) as usize;
            let rsize = u32::from_le_bytes(data.get(o + 16..o + 20)?.try_into().ok()?) as usize;
            let raddr = u32::from_le_bytes(data.get(o + 20..o + 24)?.try_into().ok()?) as usize;
            let chars = u32::from_le_bytes(data.get(o + 36..o + 40)?.try_into().ok()?) as u32;
            secs.push((vaddr, vsize, raddr, rsize, chars));
        }
        Some(Pe { data, secs })
    }

    fn candidates(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let d = &self.data;
        let mut i = 0usize;
        while i + 6 <= d.len() {
            if d[i] == 0x89 && d[i + 1] == 0x0D {
                let disp = i32::from_le_bytes([d[i + 2], d[i + 3], d[i + 4], d[i + 5]]);
                if let Some(sec) = self.secs.iter().find(|s| i >= s.2 && i < s.2 + s.3) {
                    let mov_rva = sec.0 + (i - sec.2);
                    let tgt = (mov_rva as i64 + 6 + disp as i64) as usize;
                    if let Some(ts) = self.secs.iter().find(|s| tgt >= s.0 && tgt < s.0 + s.1.max(s.3)) {
                        if ts.4 & 0x8000_0000 != 0 {
                            out.push((mov_rva, tgt));
                        }
                    }
                }
                i += 2;
            } else {
                i += 1;
            }
        }
        out
    }

    fn find_cave(&self) -> Option<usize> {
        let (va, vsize, raddr, rsize, _) = *self.secs.iter().find(|s| s.0 == 0x1000)?;
        let n = vsize.min(rsize);
        let mut run = 0usize;
        let mut i = 0usize;
        while i < n {
            if self.data.get(raddr + i).copied().unwrap_or(0) == 0xCC {
                run += 1;
                if run >= 0x100 {
                    let start = i + 1 - run;
                    if start % 0x10 == 0 || true {
                        return Some(va + start);
                    }
                }
            } else {
                run = 0;
            }
            i += 1;
        }
        None
    }
}
fn find_game_pid() -> Option<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x2, 0);
        if snap as isize == -1 {
            return None;
        }
        let mut e: PEntry = std::mem::zeroed();
        e.dw_size = std::mem::size_of::<PEntry>() as u32;
        let mut found = None;
        if Process32FirstW(snap, &mut e) != 0 {
            loop {
                let name = String::from_utf16_lossy(&e.sz_exe_file).trim_end_matches('\0').to_lowercase();
                if name == GAME_EXE {
                    found = Some(e.th32_process_id);
                    break;
                }
                if Process32NextW(snap, &mut e) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

fn module_base(h: HANDLE, want: &str) -> Option<(usize, String)> {
    unsafe {
        let mut mods = vec![null_mut::<c_void>(); 2048];
        let mut needed = 0u32;
        if K32EnumProcessModulesEx(h, mods.as_mut_ptr(), (mods.len() * 8) as u32, &mut needed, 0x03) == 0 {
            return None;
        }
        for i in 0..(needed as usize / 8).min(mods.len()) {
            let mut buf = [0u16; 320];
            let l = K32GetModuleFileNameExW(h, mods[i], buf.as_mut_ptr(), 320);
            if l == 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&buf[..l as usize]);
            if name.to_lowercase().ends_with(&format!("\\{}", want.to_lowercase())) {
                return Some((mods[i] as usize, name));
            }
        }
    }
    None
}

fn read_i32(h: HANDLE, addr: usize) -> Option<i32> {
    let mut b = [0u8; 4];
    let mut read = 0usize;
    unsafe {
        if ReadProcessMemory(h, addr as *const c_void, b.as_mut_ptr() as *mut c_void, 4, &mut read) != 0 && read == 4 {
            return Some(i32::from_le_bytes(b));
        }
    }
    None
}

fn write_i32(h: HANDLE, addr: usize, v: i32) -> bool {
    unsafe {
        let mut mi: MemInfo = std::mem::zeroed();
        if VirtualQueryEx(h, addr as *const c_void, &mut mi, std::mem::size_of::<MemInfo>()) == 0 || mi.state != MEM_COMMIT {
            return false;
        }
        let mut old = 0u32;
        if VirtualProtectEx(h, addr as *mut c_void, 4, PAGE_READWRITE, &mut old) == 0 {
            return false;
        }
        let bytes = v.to_le_bytes();
        let mut written = 0usize;
        let ok = WriteProcessMemory(h, addr as *mut c_void, bytes.as_ptr() as *const c_void, 4, &mut written) != 0;
        let mut tmp = 0u32;
        VirtualProtectEx(h, addr as *mut c_void, 4, old, &mut tmp);
        ok
    }
}

fn reg_paths() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut k: HANDLE = null_mut();
        if RegOpenKeyExW((0x80000001u64) as HANDLE, wide("Software\\miHoYo").as_ptr(), 0, 0x0001 | 0x0008, &mut k) != 0 {
            return out;
        }
        let mut i = 0u32;
        loop {
            let mut name = [0u16; 256];
            let mut nlen = 256u32;
            if RegEnumKeyExW(k, i, name.as_mut_ptr(), &mut nlen, null_mut(), null_mut(), null_mut(), null_mut()) != 0 {
                break;
            }
            i += 1;
            let sub = format!("Software\\miHoYo\\{}", from_wide(name.as_ptr()));
            let mut sk: HANDLE = null_mut();
            if RegOpenKeyExW((0x80000001u64) as HANDLE, wide(&sub).as_ptr(), 0, 0x0001, &mut sk) == 0 {
                for key in ["GameInstallPath", "InstallPath"] {
                    let mut ty = 0u32;
                    let mut buf = [0u16; 1024];
                    let mut len = (buf.len() * 2) as u32;
                    if RegQueryValueExW(sk, wide(key).as_ptr(), null_mut(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut len) == 0 && len > 2 {
                        let s = from_wide(buf.as_ptr());
                        if !s.is_empty() {
                            out.push(s);
                        }
                    }
                }
                RegCloseKey(sk);
            }
        }
        RegCloseKey(k);
    }
    out
}

fn game_exe_in(dir: &str) -> bool {
    std::path::Path::new(dir).join("PetitPlanet.exe").exists()
}

fn detect_game_dir() -> Option<String> {
    for p in reg_paths() {
        if p.to_lowercase().ends_with("\\petitplanet game") {
            if game_exe_in(&p) {
                return Some(p);
            }
        } else if p.to_lowercase().ends_with("\\mihoyo launcher") {
            let cand = format!("{}\\games\\PetitPlanet Game", p);
            if game_exe_in(&cand) {
                return Some(cand);
            }
        }
    }
    let drives = ["C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];
    let subs = [
        "\\yuanshen\\miHoYo Launcher\\games\\PetitPlanet Game",
        "\\Program Files\\miHoYo Launcher\\games\\PetitPlanet Game",
        "\\Program Files (x86)\\miHoYo Launcher\\games\\PetitPlanet Game",
        "\\Games\\PetitPlanet Game",
        "\\PetitPlanet Game",
        "\\miHoYo Launcher\\games\\PetitPlanet Game",
    ];
    for d in drives {
        for s in subs {
            let cand = format!("{}:{}", d, s);
            if game_exe_in(&cand) {
                return Some(cand);
            }
        }
    }
    None
}

fn set_path_text() {
    unsafe {
        let d = GAME_DIR.clone().unwrap_or_default();
        let show = if d.is_empty() { "(未找到)".to_string() } else { d };
        SetWindowTextW(H_PATH, wide(&show).as_ptr());
    }
}

unsafe fn set_fov_label() {
    SetWindowTextW(H_FOVVAL, wide("不建议使用，实验功能容易崩").as_ptr());
}

fn browse() {
    unsafe {
        let mut title = wide("选择游戏目录（含 PetitPlanet.exe）");
        let mut bi: BROWSEINFOW = std::mem::zeroed();
        bi.title = title.as_mut_ptr();
        bi.flags = 0x0001 | 0x0040;
        let pidl = SHBrowseForFolderW(&mut bi);
        if !pidl.is_null() {
            let mut buf = [0u16; 1024];
            if SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) != 0 {
                let p = from_wide(buf.as_ptr());
                let mut ok = false;
                if game_exe_in(&p) {
                    GAME_DIR = Some(p.clone());
                    ok = true;
                } else {
                    let sub = format!("{}\\PetitPlanet Game", p);
                    if game_exe_in(&sub) {
                        GAME_DIR = Some(sub);
                        ok = true;
                    }
                }
                if ok {
                    set_path_text();
                    save_cfg();
                } else {
                    MessageBoxW(null_mut(), wide("该目录下没有 PetitPlanet.exe").as_ptr(), wide("").as_ptr(), 0x30);
                }
            }
            CoTaskMemFree(pidl);
        }
    }
}

fn launch() {
    unsafe {
        if find_game_pid().is_some() {
            let hwnd = FindWindowW(null_mut(), wide("星布谷地").as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
                return;
            }
        }
        let dir = match GAME_DIR.clone() {
            Some(d) => d,
            None => {
                MessageBoxW(null_mut(), wide("未找到游戏目录，请点「浏览」选择").as_ptr(), wide("").as_ptr(), 0x30);
                return;
            }
        };
        let game = std::path::Path::new(&dir).join("PetitPlanet.exe");
        if !game.exists() {
            MessageBoxW(null_mut(), wide("目录里没有 PetitPlanet.exe").as_ptr(), wide("").as_ptr(), 0x10);
            return;
        }
        let r = ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(&game.to_string_lossy()).as_ptr(),
            wide("-channel=1 -sub_channel=1 -cps=hyp_mihoyo --game_biz=hyg_cn").as_ptr(),
            wide(&dir).as_ptr(),
            SW_SHOW,
        );
        if r as isize <= 32 {
            MessageBoxW(null_mut(), wide("启动失败").as_ptr(), wide("").as_ptr(), 0x10);
        }
    }
}





const FOV_RVA: usize = 0x343DA0;
const FOV_COVER: usize = 20;
const FOV_ORIG: [u8; 20] = [
    0x40, 0x53, 0x48, 0x81, 0xEC, 0xF0, 0x00, 0x00, 0x00, 0x48,
    0x8B, 0xD9, 0x0F, 0x29, 0xBC, 0x24, 0xD0, 0x00, 0x00, 0x00,
];

static TRAMP: AtomicUsize = AtomicUsize::new(0);
static HOOKED: AtomicBool = AtomicBool::new(false);

unsafe fn rb(h: HANDLE, a: usize, n: usize) -> Option<Vec<u8>> {
    let mut b = vec![0u8; n];
    let mut r = 0usize;
    if ReadProcessMemory(h, a as *const c_void, b.as_mut_ptr() as *mut c_void, n, &mut r) != 0 && r == n {
        Some(b)
    } else {
        None
    }
}

unsafe fn wb(h: HANDLE, a: usize, bytes: &[u8]) -> bool {
    let mut o = 0u32;
    if VirtualProtectEx(h, a as *mut c_void, bytes.len(), PAGE_READWRITE, &mut o) == 0 {
        return false;
    }
    let mut w = 0usize;
    let ok = WriteProcessMemory(h, a as *mut c_void, bytes.as_ptr() as *const c_void, bytes.len(), &mut w) != 0;
    let mut t = 0u32;
    VirtualProtectEx(h, a as *mut c_void, bytes.len(), o, &mut t);
    ok
}

unsafe fn suspend_all(pid: u32) -> Vec<HANDLE> {
    let mut v = Vec::new();
    let snap = CreateToolhelp32Snapshot(0x4, 0);
    if snap as isize == -1 {
        return v;
    }
    let mut te: [u8; 40] = [0; 40];
    *(te.as_mut_ptr() as *mut u32) = 28;
    if Thread32First(snap, te.as_mut_ptr() as *mut _) != 0 {
        loop {
            let tid = *(te.as_ptr().add(8) as *const u32);
            let owner = *(te.as_ptr().add(12) as *const u32);
            if owner == pid {
                let t = OpenThread(0x0002, 0, tid);
                if !t.is_null() {
                    SuspendThread(t);
                    v.push(t);
                }
            }
            if Thread32Next(snap, te.as_mut_ptr() as *mut _) == 0 {
                break;
            }
        }
    }
    CloseHandle(snap);
    v
}

unsafe fn resume_all(v: Vec<HANDLE>) {
    for t in v {
        ResumeThread(t);
        CloseHandle(t);
    }
}

unsafe fn fov_hook_on(h: HANDLE, base: usize) -> bool {
    if HOOKED.load(Ordering::Relaxed) {
        return true;
    }
    let target = base + FOV_RVA;
    let cur = match rb(h, target, FOV_COVER) {
        Some(c) => c,
        None => return false,
    };
    if cur[0] == 0xFF && cur[1] == 0x25 {
        let tr = u64::from_le_bytes(cur[6..14].try_into().unwrap()) as usize;
        // 只有跳板在模块内（代码洞）才复用；私有页跳板一律拆掉重装
        let mut in_module = false;
        if let Some((ga, _)) = module_base(h, "GameAssembly.dll") {
            if tr >= ga && tr < ga + 0x2000_0000 {
                in_module = true;
            }
        }
        if tr != 0 && in_module {
            TRAMP.store(tr, Ordering::Relaxed);
            HOOKED.store(true, Ordering::Relaxed);
            fov_hook_set(h, FOV.load(Ordering::Relaxed) as f32);
            return true;
        }
        // 私有页跳板：先恢复原始 20 字节，再重新装到代码洞
        wb(h, target, &FOV_ORIG);
    }
    if cur != FOV_ORIG {
        return false;
    }
    let pid = GAME_PID.load(Ordering::Relaxed);
    let th = suspend_all(pid);
    // 优先把跳板放进 GameAssembly 的 .text 代码洞（模块内的页不会被反作弊回收）
    let mut tramp = 0usize;
    let ga_opt = module_base(h, "GameAssembly.dll").or_else(|| module_base(h, "gameassembly.dll"));
    if let Some((ga, _)) = ga_opt {
        let cave = ga + 0x6C719;
        if let Some(b) = rb(h, cave, 0x40) {
            if b.iter().all(|v| *v == 0xCC) {
                tramp = cave;
            }
        }
    }
    if tramp == 0 {
        tramp = VirtualAllocEx(h, null_mut(), 0x1000, 0x3000, 0x40) as usize;
    }
    if tramp == 0 {
        resume_all(th);
        return false;
    }
    let mut code: Vec<u8> = Vec::with_capacity(64);
    code.push(0x50);
    code.push(0xB8);
    code.extend_from_slice(&(FOV.load(Ordering::Relaxed) as f32).to_bits().to_le_bytes());
    code.extend_from_slice(&[0x66, 0x0F, 0x6E, 0xC8]);
    code.push(0x58);
    code.extend_from_slice(&FOV_ORIG);
    code.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
    code.extend_from_slice(&((target + FOV_COVER) as u64).to_le_bytes());
    let ok1 = wb(h, tramp, &code);
    let mut patch: Vec<u8> = vec![0xFF, 0x25, 0x00, 0x00, 0x00, 0x00];
    patch.extend_from_slice(&(tramp as u64).to_le_bytes());
    while patch.len() < FOV_COVER {
        patch.push(0x90);
    }
    let ok2 = wb(h, target, &patch);
    resume_all(th);
    if ok1 && ok2 {
        TRAMP.store(tramp, Ordering::Relaxed);
        HOOKED.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}

unsafe fn fov_hook_set(h: HANDLE, fov: f32) {
    let t = TRAMP.load(Ordering::Relaxed);
    if t == 0 {
        return;
    }
    wb(h, t + 2, &fov.to_bits().to_le_bytes());
}

unsafe fn fov_hook_off(h: HANDLE, base: usize) {
    if !HOOKED.load(Ordering::Relaxed) {
        return;
    }
    let pid = GAME_PID.load(Ordering::Relaxed);
    let th = suspend_all(pid);
    wb(h, base + FOV_RVA, &FOV_ORIG);
    resume_all(th);
    HOOKED.store(false, Ordering::Relaxed);
    TRAMP.store(0, Ordering::Relaxed);
}







fn worker() {
    let mut last_pid = 0u32;
    let mut addr: Option<usize> = None;
    let mut fov_ready = false;
    while RUNNING.load(Ordering::Relaxed) {
        unsafe { Sleep(300) };
        let pid = match find_game_pid() {
            Some(p) => p,
            None => {
                last_pid = 0;
                addr = None;
                continue;
            }
        };
        GAME_PID.store(pid, Ordering::Relaxed);
        if pid != last_pid {
            last_pid = pid;
            addr = None;
        }
        unsafe {
            let h = OpenProcess(PROCESS_ALL_ACCESS, 0, pid);
            if h.is_null() {
                continue;
            }
            if let Some((base, path)) = module_base(h, "UnityPlayer.dll") {
                if addr.is_none() {
                    if let Some(pe) = Pe::load(&path) {
                        let target = FPS.load(Ordering::Relaxed);
                        for (_m, g) in pe.candidates() {
                            if let Some(v) = read_i32(h, base + g) {
                                if v == 60 || v == 120 || v == 144 || v == 165 || v == 240 || v == target {
                                    addr = Some(base + g);
                                    break;
                                }
                            }
                        }
                    }
                }
                if let Some(a) = addr {
                    let target = FPS.load(Ordering::Relaxed);
                    if let Some(cur) = read_i32(h, a) {
                        if cur != target {
                            write_i32(h, a, target);
                        }
                    }
                }
                if FOV_ON.load(Ordering::Relaxed) {
                    if !HOOKED.load(Ordering::Relaxed) {
                        fov_hook_on(h, base);
                    } else {
                        fov_hook_set(h, FOV.load(Ordering::Relaxed) as f32);
                    }
                } else if HOOKED.load(Ordering::Relaxed) {
                    fov_hook_off(h, base);
                }
            }
            CloseHandle(h);
        }
    }
}

#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }

extern "system" fn wndproc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_CREATE => {
                let inst = GetModuleHandleW(null_mut());
                let dc = GetDC(null_mut());
                let dpi = GetDeviceCaps(dc, 88);
                ReleaseDC(null_mut(), dc);
                let sc = if dpi > 0 { dpi as f64 / 96.0 } else { 1.0 };
                let u = |v: i32| (v as f64 * sc) as i32;
                let font = CreateFontW(-((16.0 * sc) as i32), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Microsoft YaHei UI").as_ptr());
                let font_big = CreateFontW(-((22.0 * sc) as i32), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, wide("Microsoft YaHei UI").as_ptr());
                H_BG = CreateSolidBrush(0x00F7F5F2);
                let title = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("星布谷地 启动器").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT, u(18), u(14), u(300), u(34), h, null_mut(), inst, null_mut());
                SendMessageW(title, WM_SETFONT as usize, font_big as usize, 1);

                let l1 = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("游戏目录").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT, u(18), u(60), u(70), u(24), h, null_mut(), inst, null_mut());
                H_PATH = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT | WS_BORDER, u(94), u(58), u(360), u(26), h, null_mut(), inst, null_mut());
                let b1 = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("浏览").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, u(462), u(56), u(90), u(30), h, ID_BROWSE as HMENU, inst, null_mut());

                let l2 = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("目标帧率").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT, u(18), u(106), u(70), u(24), h, null_mut(), inst, null_mut());
                H_EDIT = CreateWindowExW(0, wide("EDIT").as_ptr(), null_mut(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_NUMBER,
                    u(94), u(104), u(76), u(28), h, ID_EDIT as HMENU, inst, null_mut());
                SetWindowTextW(H_EDIT, wide(&FPS.load(Ordering::Relaxed).to_string()).as_ptr());
                let b2 = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("启动游戏").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, u(190), u(102), u(140), u(32), h, ID_LAUNCH as HMENU, inst, null_mut());

                H_FOVCHK = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("FOV").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, u(18), u(152), u(70), u(26), h, ID_FOVCHK as HMENU, inst, null_mut());
                if FOV_ON.load(Ordering::Relaxed) {
                    SendMessageW(H_FOVCHK, BM_SETCHECK, 1, 0);
                }
                H_SLIDER = CreateWindowExW(0, wide("EDIT").as_ptr(), null_mut(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_NUMBER,
                    u(94), u(150), u(76), u(28), h, ID_FOV as HMENU, inst, null_mut());
                INIT_GUARD.store(true, Ordering::Relaxed);
                SetWindowTextW(H_SLIDER, wide(&FOV.load(Ordering::Relaxed).to_string()).as_ptr());
                INIT_GUARD.store(false, Ordering::Relaxed);
                H_FOVVAL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("不建议使用，实验功能容易崩").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT, u(94), u(182), u(380), u(22), h, null_mut(), inst, null_mut());
                set_fov_label();

                for c in [l1, H_PATH, b1, l2, H_EDIT, b2, H_FOVCHK, H_SLIDER, H_FOVVAL] {
                    SendMessageW(c, WM_SETFONT as usize, font as usize, 1);
                }
                set_path_text();
                0
            }
            WM_COMMAND => {
                let id = w & 0xFFFF;
                let code = (w >> 16) & 0xFFFF;
                match id {
                    ID_EDIT if code == EN_CHANGE => {
                        let len = SendMessageW(H_EDIT, WM_GETTEXTLENGTH as usize, 0, 0) as usize;
                        let mut buf = vec![0u16; len + 2];
                        SendMessageW(H_EDIT, WM_GETTEXT as usize, len + 1, buf.as_mut_ptr() as isize);
                        let s = String::from_utf16_lossy(&buf[..len]);
                        if let Ok(v) = s.trim().parse::<i32>() {
                            if v > 0 && v <= 9999 {
                                FPS.store(v, Ordering::Relaxed);
                                save_cfg();
                            }
                        }
                        0
                    }
                    ID_BROWSE => {
                        browse();
                        0
                    }
                    ID_LAUNCH => {
                        launch();
                        0
                    }
                    ID_FOV if code == EN_CHANGE && !INIT_GUARD.load(Ordering::Relaxed) => {
                        let len = SendMessageW(H_SLIDER, WM_GETTEXTLENGTH as usize, 0, 0) as usize;
                        let mut buf = vec![0u16; len + 2];
                        SendMessageW(H_SLIDER, WM_GETTEXT as usize, len + 1, buf.as_mut_ptr() as isize);
                        let s = String::from_utf16_lossy(&buf[..len]);
                        if let Ok(v) = s.trim().parse::<i32>() {
                            let cl = if v > 179 { 179 } else if v < 1 { 1 } else { v };
                            FOV.store(cl, Ordering::Relaxed);
                            FOV_ON.store(true, Ordering::Relaxed);
                            save_cfg();
                            if cl != v {
                                SetWindowTextW(H_SLIDER, wide(&cl.to_string()).as_ptr());
                            }
                        }
                        0
                    }
                    ID_FOVCHK => {
                        let on = SendMessageW(H_FOVCHK, BM_GETCHECK, 0, 0) == 1;
                        FOV_ON.store(on, Ordering::Relaxed);
                        set_fov_label();
                        save_cfg();
                        0
                    }
                    _ => DefWindowProcW(h, msg, w, l),
                }
            }
            WM_CLOSE => {
                RUNNING.store(false, Ordering::Relaxed);
                DestroyWindow(h);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, msg, w, l),
        }
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        if IsUserAnAdmin() == 0 {
            let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            let r = ShellExecuteW(null_mut(), wide("runas").as_ptr(), wide(&exe).as_ptr(), null_mut(), null_mut(), SW_SHOW);
            if r as isize <= 32 {
                return;
            }
            std::process::exit(0);
        }
        let (dir, fps, fov, fov_on) = load_cfg();
        FPS.store(fps, Ordering::Relaxed);
        FOV.store(fov, Ordering::Relaxed);
        FOV_ON.store(false, Ordering::Relaxed); // 启动时始终关闭 FOV，需用户手动勾选
        GAME_DIR = match dir {
            Some(d) if game_exe_in(&d) => Some(d),
            _ => detect_game_dir(),
        };


        let mut tid = 0u32;
        let t = CreateThread(null_mut(), 0, worker as *const () as usize, null_mut(), 0, &mut tid);
        if !t.is_null() {
            CloseHandle(t);
        }


        let inst = GetModuleHandleW(null_mut());
        let cls = wide("StarryFpsWnd");
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = wndproc as *const () as usize;
        wc.hInstance = inst;
        wc.hbrBackground = (COLOR_WINDOW + 1) as HANDLE;
        wc.lpszClassName = cls.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), 32512 as *const u16);
        RegisterClassExW(&wc);

        let dc = GetDC(null_mut());
        let dpi = GetDeviceCaps(dc, 88);
        ReleaseDC(null_mut(), dc);
        let sc = if dpi > 0 { dpi as f64 / 96.0 } else { 1.0 };
        let ww = (580.0 * sc) as i32;
        let wh = (250.0 * sc) as i32;
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let hwnd = CreateWindowExW(
            0, cls.as_ptr(), wide("星布谷地 启动器").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            (sw - ww) / 2, (sh - wh) / 2, ww, wh,
            null_mut(), null_mut(), inst, null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let _ = IsWindowEnabled;
        let _ = EnableWindow;
        let _ = WS_OVERLAPPED;
        let _ = GAME_PID;
        let _ = WS_OVERLAPPED;

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}




















