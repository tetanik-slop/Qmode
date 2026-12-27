use super::*;
use std::cell::Cell;
use windows_sys::Win32::Graphics::Gdi::*;
thread_local! {static HUD:Cell<HWND>=const{Cell::new(nil())};}
use std::{cell::RefCell, time::Instant};
use windows_sys::Win32::System::Performance::*;
const NOCAP100: u32 = 0x8000;
struct Query {
    handle: isize,
    cores: Vec<(isize, u32)>,
}
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.handle);
        }
    }
}
impl Query {
    unsafe fn open() -> Option<Self> {
        let mut info: [PROCESSOR_POWER_INFORMATION; 256] = zeroed();
        if CallNtPowerInformation(
            ProcessorInformation,
            nil(),
            0,
            info.as_mut_ptr().cast(),
            std::mem::size_of_val(&info) as u32,
        ) != 0
        {
            return None;
        }
        let mut handle = 0;
        if PdhOpenQueryW(nil(), 0, &mut handle) != 0 {
            return None;
        }
        let mut q = Self {
            handle,
            cores: Vec::new(),
        };
        for cpu in info.iter().filter(|x| x.MaxMhz > 0) {
            let mut c = 0;
            let path = w(&format!(
                r"\Processor Information(0,{})\% Processor Performance",
                cpu.Number
            ));
            if PdhAddEnglishCounterW(handle, path.as_ptr(), 0, &mut c) == 0 {
                q.cores.push((c, cpu.MaxMhz))
            }
        }
        if q.cores.is_empty() {
            None
        } else {
            Some(q)
        }
    }
    unsafe fn read(&self) -> Option<u32> {
        if PdhCollectQueryData(self.handle) != 0 {
            return None;
        }
        frequency::fastest(self.cores.iter().filter_map(|&(counter, base)| {
            let mut v: PDH_FMT_COUNTERVALUE = zeroed();
            if PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE | NOCAP100, nil(), &mut v) == 0
                && v.CStatus <= 1
            {
                Some((base, v.Anonymous.doubleValue))
            } else {
                None
            }
        }))
    }
}
#[derive(Default)]
struct Sample {
    query: Option<Query>,
    last: Option<Instant>,
    mhz: Option<u32>,
}
thread_local! {static SAMPLE:RefCell<Sample>=RefCell::new(Sample::default());}
unsafe fn refresh(reset: bool) -> bool {
    SAMPLE.with(|cell| {
        let mut s = cell.borrow_mut();
        if !reset && s.last.is_some_and(|t| t.elapsed().as_millis() < 160) {
            return false;
        }
        if s.query.is_none() {
            s.query = Query::open()
        }
        let value = s.query.as_ref().and_then(|q| q.read());
        let old = s.mhz;
        s.mhz = if reset { None } else { value };
        s.last = Some(Instant::now());
        old != s.mhz
    })
}
pub fn stats() -> String {
    SAMPLE.with(|cell| {
        let s = cell.borrow();
        s.mhz
            .map(|v| format!("{:.2} GHZ", v as f64 / 1000.))
            .unwrap_or_else(|| "-- GHZ".into())
    })
}
pub fn menu_text() -> String {
    SAMPLE.with(|cell| {
        let s = cell.borrow();
        match (s.last, s.mhz) {
            (Some(t), Some(v)) => local_format!(
                "CPU   {:.2} ГГц · {} с назад",
                "CPU   {:.2} GHz · {} s ago",
                v as f64 / 1000.,
                t.elapsed().as_secs()
            ),
            _ => crate::lang::pick("CPU · нет свежего замера", "CPU · No recent reading").into(),
        }
    })
}
pub fn enabled() -> bool {
    !HUD.get().is_null()
}
pub unsafe fn reposition() {
    if enabled() {
        SetWindowPos(
            HUD.get(),
            HWND_TOPMOST,
            16,
            16,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOSIZE,
        );
    }
}
unsafe extern "system" fn proc(h: HWND, u: u32, a: usize, b: isize) -> isize {
    match u {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mut pixels = [0x131313; 182 * 36];
            pixel_text(&mut pixels, 182, 14, 11, &format!("CPU  {}", stats()));
            overlay::blit(dc, 182, 36, &pixels);
            EndPaint(h, &ps);
        }
        WM_TIMER => {
            if refresh(false) {
                InvalidateRect(h, nil(), 0);
            }
        }
        WM_DESTROY => {
            KillTimer(h, 1);
            HUD.set(nil());
            // Drop closes the PDH handle and releases its per-core counters.
            // Retain the last reading and timestamp for the tray menu.
            SAMPLE.with(|cell| cell.borrow_mut().query = None);
        }
        _ => return DefWindowProcW(h, u, a, b),
    }
    0
}
pub unsafe fn toggle() {
    if enabled() {
        DestroyWindow(HUD.get());
        return;
    }
    let name = w("QMode.CpuHud");
    let mut wc: WNDCLASSW = zeroed();
    wc.lpszClassName = name.as_ptr();
    wc.hInstance = GetModuleHandleW(nil());
    wc.lpfnWndProc = Some(proc);
    RegisterClassW(&wc);
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
        name.as_ptr(),
        nil(),
        WS_POPUP,
        16,
        16,
        182,
        36,
        nil(),
        nil(),
        wc.hInstance,
        nil(),
    );
    if h.is_null() || SetTimer(h, 1, 500, None) == 0 {
        if !h.is_null() {
            DestroyWindow(h);
        }
        alert(crate::lang::pick(
            "Не удалось включить мониторинг.",
            "Could not start CPU monitoring.",
        ));
        return;
    }
    refresh(true);
    square_corners(h);
    HUD.set(h);
    SetLayeredWindowAttributes(h, 0, 235, LWA_ALPHA);
    ShowWindow(h, SW_SHOWNOACTIVATE);
}
