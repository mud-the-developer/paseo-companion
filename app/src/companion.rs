//! The desktop companion's windows: the character (a per-pixel-alpha layered window, only its pixels and its bubble
//! take clicks) that the user drags anywhere, its spot kept in `%APPDATA%\paseo-companion\companion-pos.txt`; and the
//! dashboard, a panel of Paseo's sessions by project that a click on the character opens beside it. Both live on the
//! UI thread; the Paseo link posts them the daemon's messages. A right click opens a small menu (settings folder,
//! start with Windows, quit).

use crate::{paseo, wide};
use companion_core::{
    companion::{Companion, Mode},
    config::{Art, Config},
    i18n::Lang,
};
use companion_draw::{
    Bubble, CompanionView, DashHits, DashView, Fonts, Hits, Look, Pixmap, Sprites, body_origin, companion_size, dashboard_size, draw_companion, draw_dashboard,
    pose,
};
use std::{cell::RefCell, path::PathBuf, sync::mpsc::Sender, time::Instant};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteObject, GetDC, GetMonitorInfoW,
        HBITMAP, HDC, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, ReleaseDC, SelectObject,
    },
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook},
        HiDpi::GetDpiForWindow,
        Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
        WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, EVENT_SYSTEM_FOREGROUND, GW_HWNDPREV, GetCursorPos, GetWindow, HWND_TOPMOST, IDC_ARROW, IDC_HAND, KillTimer,
            LoadCursorW, PostMessageW, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetTimer, SetWindowPos, ShowWindow,
            ULW_ALPHA, UpdateLayeredWindow, WINEVENT_OUTOFCONTEXT, WM_APP, WM_DPICHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
            WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
        },
    },
};

const PASEO: u32 = WM_APP + 20;
const ANIM: usize = 11;
const DASH_TICK: usize = 12;

/// A layered window and the bitmap its frames go through.
struct Layer {
    hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    size: (u32, u32),
}

impl Layer {
    fn new(class: &str, cursor: *const u16, proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) -> Option<Self> {
        let class = wide(class);
        let hinst = unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: hinst,
            lpszClassName: class.as_ptr(),
            hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), cursor) },
            ..unsafe { std::mem::zeroed() }
        };
        unsafe { RegisterClassW(&wc) };
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            )
        };
        (!hwnd.is_null()).then(|| Self {
            hwnd,
            dc: unsafe { CreateCompatibleDC(std::ptr::null_mut()) },
            bmp: std::ptr::null_mut(),
            bits: std::ptr::null_mut(),
            size: (0, 0),
        })
    }

    /// Hands `pm` (premultiplied RGBA) to the window, its top-left corner at `pos` on screen.
    fn show(&mut self, pm: &Pixmap, pos: POINT) {
        let (w, h) = (pm.width(), pm.height());
        if self.size != (w, h) {
            if !self.bmp.is_null() {
                unsafe { DeleteObject(self.bmp) };
            }
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..unsafe { std::mem::zeroed() }
                },
                ..unsafe { std::mem::zeroed() }
            };
            let mut bits = std::ptr::null_mut();
            self.bmp = unsafe { CreateDIBSection(std::ptr::null_mut(), &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0) };
            self.bits = bits.cast();
            self.size = (w, h);
            unsafe { SelectObject(self.dc, self.bmp) };
        }
        if self.bits.is_null() {
            return;
        }
        let src = pm.data();
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits, src.len()) };
        for (d, s) in dst.as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
            *d = [s[2], s[1], s[0], s[3]];
        }
        let size = SIZE { cx: w as i32, cy: h as i32 };
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
        let screen = unsafe { GetDC(std::ptr::null_mut()) };
        unsafe {
            UpdateLayeredWindow(self.hwnd, screen, &pos, &size, self.dc, &origin, 0, &blend, ULW_ALPHA);
            ReleaseDC(std::ptr::null_mut(), screen);
        }
    }

    /// Back above other topmost windows (taskbars and docks raise themselves).
    fn raise(&self) {
        if !unsafe { GetWindow(self.hwnd, GW_HWNDPREV) }.is_null() {
            unsafe { SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }
}

struct Drag {
    cursor: POINT,
    body: POINT,
    moved: bool,
}

/// The dashboard panel.
struct Dash {
    layer: Layer,
    pm: Option<Pixmap>,
    hits: DashHits,
    scroll: f32,
    open: bool,
    /// The sessions older than a day are unfolded.
    show_old: bool,
}

struct Pet {
    layer: Layer,
    dash: Dash,
    state: Companion,
    sprites: Sprites,
    fonts: Fonts,
    pm: Pixmap,
    hits: Hits,
    lang: Lang,
    scale: f32,
    /// `scale` from the config, if set.
    ui_fixed: Option<f32>,
    size: f32,
    art: Art,
    art_dir: Option<PathBuf>,
    /// `size` from the config, if set; else the character's own.
    size_fixed: Option<f32>,
    tx: Sender<paseo::Cmd>,
    start: Instant,
    look: Look,
    look_since: u64,
    poke_until: u64,
    drag: Option<Drag>,
    /// What is on screen now, when it is the user's art (the drawn stand-in moves every frame).
    shown: Option<Shown>,
    /// The character's top-left corner on screen.
    body: POINT,
    below: bool,
    frame_ms: u32,
    ticks: u32,
}

thread_local! {
    static PET: RefCell<Option<Pet>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Pet) -> R) -> Option<R> {
    PET.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

fn read_art(dir: Option<&std::path::Path>) -> Art {
    dir.and_then(|d| std::fs::read_to_string(d.join("companion.toml")).ok()).map(|t| Art::parse(&t)).unwrap_or_default()
}

/// Loads the chosen character again (after a pick in the menu) and redraws it standing where it was.
pub fn reload_art() {
    with(|p| {
        p.art_dir = crate::characters::art_dir();
        p.art = read_art(p.art_dir.as_deref());
        p.size = p.size_fixed.unwrap_or(p.art.size).clamp(32.0, 400.0);
        let old = p.sprites.px() as i32;
        p.sprites = Sprites::load(p.art_dir.as_deref(), p.art.clone(), (p.size * p.scale).round() as u32);
        // about the feet, as on a scale change
        let d = old - p.sprites.px() as i32;
        p.body = POINT { x: p.body.x + d / 2, y: p.body.y + d };
        let (w, h) = companion_size(p.sprites.px(), p.scale);
        p.pm = Pixmap::new(w, h).expect("a small surface");
        p.shown = None;
        p.redraw();
    });
}

fn pos_file() -> Option<PathBuf> {
    super::config_dir().map(|d| d.join("companion-pos.txt"))
}

#[derive(PartialEq)]
struct Shown {
    look: Look,
    pose: (usize, i32),
    bubble: Option<Bubble>,
    below: bool,
    body: (i32, i32),
    size: (u32, u32),
}

/// Starts the companion. Call on the UI thread, before its message loop; false when its windows could not be made.
pub fn start(config: &Config, lang: Lang) -> bool {
    let c = config;
    let url = if c.url.trim().is_empty() { companion_core::config::DEFAULT_URL } else { c.url.trim() };
    let Some(layer) = Layer::new("paseo_companion", IDC_HAND, proc) else { return false };
    let Some(dash) = Layer::new("paseo_companion_dashboard", IDC_ARROW, dash_proc) else { return false };
    let hwnd = layer.hwnd;
    let art_dir = crate::characters::art_dir();
    let art = read_art(art_dir.as_deref());
    let size = c.size.unwrap_or(art.size).clamp(32.0, 400.0);
    let ui_fixed = config.scale;
    let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0 * super::ui_factor(ui_fixed);
    let sprites = Sprites::load(art_dir.as_deref(), art.clone(), (size * scale).round() as u32);
    let state = Companion::new(sprites.hold_ms(Look::Done).max(1500), sprites.hold_ms(Look::Error).max(1500));
    let (w, h) = companion_size(sprites.px(), scale);
    let body = load_pos().unwrap_or_else(|| default_pos(sprites.px()));
    let target = hwnd as usize; // a window handle may cross threads; the raw pointer type may not
    let tx = paseo::spawn(url.to_string(), move |e| {
        let ptr = Box::into_raw(Box::new(e));
        if unsafe { PostMessageW(target as HWND, PASEO, 0, ptr as LPARAM) } == 0 {
            drop(unsafe { Box::from_raw(ptr) });
        }
    });
    PET.with_borrow_mut(|p| {
        *p = Some(Pet {
            layer,
            dash: Dash { layer: dash, pm: None, hits: DashHits::default(), scroll: 0.0, open: false, show_old: false },
            state,
            sprites,
            fonts: {
                let (regular, bold) = companion_draw::default_fonts();
                Fonts::new(&regular, &bold) // memory-mapped: the system's font files, not copies
            },
            pm: Pixmap::new(w, h).expect("a small surface"),
            hits: Hits::default(),
            lang,
            scale,
            ui_fixed,
            size,
            art,
            art_dir,
            size_fixed: c.size,
            tx,
            start: Instant::now(),
            look: Look::Offline,
            look_since: 0,
            poke_until: 0,
            drag: None,
            shown: None,
            body,
            below: false,
            frame_ms: 0,
            ticks: 0,
        });
    });
    with(Pet::redraw);
    unsafe {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        // another window coming to the front (a click elsewhere) puts the dashboard away
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, std::ptr::null_mut(), Some(foreground), 0, 0, WINEVENT_OUTOFCONTEXT);
    }
    true
}

fn load_pos() -> Option<POINT> {
    let t = std::fs::read_to_string(pos_file()?).ok()?;
    let mut it = t.split_whitespace().map(|v| v.parse::<i32>().ok());
    let (x, y) = (it.next()??, it.next()??);
    // still on a screen? (a monitor may have gone)
    let mon = unsafe { MonitorFromPoint(POINT { x: x + 8, y: y + 8 }, 0) }; // MONITOR_DEFAULTTONULL
    (!mon.is_null()).then_some(POINT { x, y })
}

fn work_area(p: POINT, nearest: bool) -> RECT {
    let mon = unsafe { MonitorFromPoint(p, if nearest { MONITOR_DEFAULTTONEAREST } else { MONITOR_DEFAULTTOPRIMARY }) };
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..unsafe { std::mem::zeroed() } };
    unsafe { GetMonitorInfoW(mon, &mut mi) };
    mi.rcWork
}

/// The bottom right of the primary screen's work area.
fn default_pos(px: u32) -> POINT {
    let r = work_area(POINT { x: 0, y: 0 }, false);
    POINT { x: r.right - px as i32 - 48, y: r.bottom - px as i32 - 24 }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl Pet {
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn mode(&self) -> Mode {
        self.state.mode(self.now())
    }

    fn current_look(&self) -> Look {
        let now = self.now();
        if self.drag.as_ref().is_some_and(|d| d.moved) {
            Look::Drag
        } else if now < self.poke_until && matches!(self.mode(), Mode::Idle | Mode::Working) {
            Look::Poke
        } else {
            Look::of(self.mode())
        }
    }

    fn bubble(&self) -> Option<Bubble> {
        let ko = self.lang == Lang::Ko;
        match self.mode() {
            Mode::Ask => self.state.current_ask().map(|(a, p, index, count)| Bubble::Ask {
                agent: a.title.clone(),
                tool: p.tool.clone(),
                text: p.title.clone(),
                detail: p.detail.clone(),
                index,
                count,
            }),
            Mode::Done | Mode::Error => self.state.flash_at(self.now()).map(|f| Bubble::Note { mode: f.mode, agent: f.agent.clone(), text: f.text.clone() }),
            Mode::Offline => match self.state.problem.as_str() {
                "password_required" => {
                    Some(if ko { "Paseo 비밀번호가 필요해요 · 클릭해서 입력" } else { "Paseo needs its password · click to enter it" })
                }
                "incorrect_password" => {
                    Some(if ko { "비밀번호가 맞지 않아요 · 클릭해서 다시 입력" } else { "Wrong password · click to try again" })
                }
                _ => None,
            }
            .map(|t| Bubble::Info { text: t.into() }),
            _ => None,
        }
    }

    /// Draws the current frame, places the window and keeps the animation timer at the look's pace.
    fn redraw(&mut self) {
        let look = self.current_look();
        let now = self.now();
        if look != self.look {
            self.look = look;
            self.look_since = now;
        }
        let bubble = self.bubble();
        // the bubble goes under the character when there is no room above it on its screen
        let (w, h) = (self.pm.width(), self.pm.height());
        let room = h as i32 - self.sprites.px() as i32;
        self.below = self.body.y - room < work_area(self.body, true).top;
        let t_ms = now - self.look_since;
        // most ticks of a still character change nothing: skip the redraw and the window update then
        let key = pose(&self.sprites, look, t_ms).map(|p| Shown {
            look,
            pose: p,
            bubble: bubble.clone(),
            below: self.below,
            body: (self.body.x, self.body.y),
            size: (w, h),
        });
        if key.is_none() || key != self.shown {
            let view = CompanionView { look, t_ms, bubble: bubble.as_ref(), below: self.below, scale: self.scale, lang: self.lang };
            self.hits = draw_companion(&mut self.pm, &mut self.fonts, &self.sprites, &view);
            let (ox, oy) = body_origin(w, h, self.sprites.px(), self.below);
            self.layer.show(&self.pm, POINT { x: self.body.x - ox as i32, y: self.body.y - oy as i32 });
            self.shown = key;
        }
        let ms = self.sprites.frame_ms(look);
        if ms != self.frame_ms {
            self.frame_ms = ms;
            unsafe { SetTimer(self.layer.hwnd, ANIM, ms, None) };
        }
    }

    /// Draws the dashboard beside the character: on its left when there is room, else on its right; bottoms lined up.
    fn redraw_dash(&mut self) {
        if !self.dash.open {
            return;
        }
        let px = self.sprites.px() as i32;
        let work = work_area(self.body, true);
        let now = unix_now();
        let sections = self.state.board(now);
        let (w, h) = dashboard_size(&sections, self.dash.show_old, self.scale, (work.bottom - work.top - 24).max(200) as u32);
        let pm = match self.dash.pm.take() {
            Some(p) if (p.width(), p.height()) == (w, h) => p,
            _ => Pixmap::new(w, h).expect("a panel"),
        };
        let mut pm = pm;
        let view = DashView {
            sections: &sections,
            show_old: self.dash.show_old,
            now,
            scale: self.scale,
            lang: self.lang,
            scroll: self.dash.scroll,
            connected: self.state.connected,
        };
        self.dash.hits = draw_dashboard(&mut pm, &mut self.fonts, &view);
        self.dash.scroll = self.dash.scroll.clamp(0.0, self.dash.hits.max_scroll);
        let gap = (12.0 * self.scale) as i32;
        let (w, h) = (w as i32, h as i32);
        let x = if self.body.x - gap - w >= work.left { self.body.x - gap - w } else { (self.body.x + px + gap).min(work.right - w) };
        let y = (self.body.y + px - h).clamp(work.top + 12, (work.bottom - h - 12).max(work.top));
        self.dash.layer.show(&pm, POINT { x, y });
        self.dash.pm = Some(pm);
    }

    fn set_dash(&mut self, open: bool) {
        if open == self.dash.open {
            return;
        }
        self.dash.open = open;
        let hwnd = self.dash.layer.hwnd;
        if open {
            self.dash.scroll = 0.0;
            self.dash.show_old = false;
            self.redraw_dash();
            unsafe {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                SetTimer(hwnd, DASH_TICK, 30_000, None); // "3 min ago" moves on
            }
            self.dash.layer.raise();
        } else {
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
                KillTimer(hwnd, DASH_TICK);
            }
            self.dash.pm = None; // a hidden panel keeps no pixels
        }
    }

    fn rescale(&mut self) {
        let scale = unsafe { GetDpiForWindow(self.layer.hwnd) } as f32 / 96.0 * super::ui_factor(self.ui_fixed);
        if (scale - self.scale).abs() < f32::EPSILON {
            return;
        }
        self.scale = scale;
        let old = self.sprites.px() as i32;
        self.sprites = Sprites::load(self.art_dir.as_deref(), self.art.clone(), (self.size * scale).round() as u32);
        // Grow or shrink about the feet, so the character stays standing where the user put it.
        let d = old - self.sprites.px() as i32;
        self.body = POINT { x: self.body.x + d / 2, y: self.body.y + d };
        let (w, h) = companion_size(self.sprites.px(), scale);
        self.pm = Pixmap::new(w, h).expect("a small surface");
    }

    fn click(&mut self, x: f32, y: f32) {
        let inside = |r: Option<(f32, f32, f32, f32)>| r.is_some_and(|(rx, ry, rw, rh)| x >= rx && x < rx + rw && y >= ry && y < ry + rh);
        if inside(self.hits.allow) || inside(self.hits.deny) {
            let allow = inside(self.hits.allow);
            if let Some((a, p, _, _)) = self.state.current_ask() {
                let (agent, request) = (a.id.clone(), p.id.clone());
                let _ = self.tx.send(paseo::Cmd::Answer { agent: agent.clone(), request: request.clone(), allow });
                self.state.resolved(&agent, &request); // the daemon confirms with permission_resolved
            }
            self.redraw_dash();
        } else if inside(self.hits.next) {
            self.state.next_ask();
        } else if inside(self.hits.bubble) {
            match self.mode() {
                Mode::Offline if self.state.problem.contains("password") => {
                    let _ = self.tx.send(paseo::Cmd::Login);
                }
                Mode::Done | Mode::Error => self.state.dismiss(),
                _ => {}
            }
        } else if inside(Some(self.hits.body)) {
            match self.mode() {
                Mode::Offline if self.state.problem.contains("password") => {
                    let _ = self.tx.send(paseo::Cmd::Login);
                }
                mode => {
                    if matches!(mode, Mode::Done | Mode::Error) {
                        self.state.dismiss();
                    }
                    if matches!(mode, Mode::Idle | Mode::Working) {
                        self.poke_until = self.now() + self.sprites.hold_ms(Look::Poke).max(600);
                    }
                    let open = !self.dash.open;
                    self.set_dash(open);
                }
            }
        }
        self.redraw();
    }

    fn dash_click(&mut self, x: f32, y: f32) {
        let inside = |(rx, ry, rw, rh): (f32, f32, f32, f32)| x >= rx && x < rx + rw && y >= ry && y < ry + rh;
        if inside(self.dash.hits.close) {
            self.set_dash(false);
            return;
        }
        if self.dash.hits.more.is_some_and(inside) {
            self.dash.show_old = !self.dash.show_old;
            self.redraw_dash();
            return;
        }
        if let Some(id) = self.dash.hits.rows.iter().find(|(r, _)| inside(*r)).map(|(_, id)| id.clone()) {
            // a row that waits for you: its request goes into the bubble
            self.state.show_ask_of(&id);
            self.redraw();
        }
    }
}

fn lo(l: LPARAM) -> f32 {
    f32::from(l as u16 as i16)
}

fn hi(l: LPARAM) -> f32 {
    f32::from((l >> 16) as u16 as i16)
}

unsafe extern "system" fn foreground(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    with(|p| p.set_dash(false));
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = match msg {
        PASEO => {
            let e = *unsafe { Box::from_raw(lp as *mut paseo::Event) };
            with(|p| {
                let now = p.now();
                match e {
                    paseo::Event::Msg(m) => p.state.apply(m, now),
                    paseo::Event::Down(why) => p.state.set_connected(false, &why),
                }
                p.redraw();
                p.redraw_dash();
            })
        }
        WM_TIMER if wp == ANIM => with(|p| {
            p.ticks = p.ticks.wrapping_add(1);
            if p.ticks % 8 == 0 {
                p.layer.raise();
            }
            p.redraw();
        }),
        WM_LBUTTONDOWN => with(|p| {
            let (x, y) = (lo(lp), hi(lp));
            let (bx, by, bw, bh) = p.hits.body;
            if x >= bx && x < bx + bw && y >= by && y < by + bh {
                let mut c = POINT { x: 0, y: 0 };
                unsafe { GetCursorPos(&mut c) };
                p.drag = Some(Drag { cursor: c, body: p.body, moved: false });
                unsafe { SetCapture(hwnd) };
            }
        }),
        WM_MOUSEMOVE => with(|p| {
            let Some(d) = p.drag.as_mut() else { return };
            // The button-up can be lost (or never come, as with a click sent by another program): a move without the
            // left button held ends the drag instead of gluing the character to the cursor.
            const MK_LBUTTON: WPARAM = 1;
            if wp & MK_LBUTTON == 0 {
                p.drag = None;
                unsafe { ReleaseCapture() };
                return;
            }
            let mut c = POINT { x: 0, y: 0 };
            unsafe { GetCursorPos(&mut c) };
            let (dx, dy) = (c.x - d.cursor.x, c.y - d.cursor.y);
            if !d.moved && dx.abs() + dy.abs() < 5 {
                return;
            }
            d.moved = true;
            p.body = POINT { x: d.body.x + dx, y: d.body.y + dy };
            p.redraw();
            p.redraw_dash();
        }),
        WM_LBUTTONUP => with(|p| {
            let dragged = p.drag.take();
            unsafe { ReleaseCapture() };
            match dragged {
                Some(d) if d.moved => {
                    if let Some(f) = pos_file() {
                        let _ = std::fs::create_dir_all(f.parent().unwrap_or(&f));
                        let _ = std::fs::write(f, format!("{} {}\n", p.body.x, p.body.y));
                    }
                    p.redraw();
                }
                _ => p.click(lo(lp), hi(lp)),
            }
        }),
        WM_RBUTTONUP => {
            crate::menu::show(hwnd, with(|p| p.lang).unwrap_or(Lang::En));
            Some(())
        }
        WM_DPICHANGED => with(|p| {
            p.rescale();
            p.redraw();
            p.redraw_dash();
        }),
        _ => None,
    };
    if handled.is_some() {
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

unsafe extern "system" fn dash_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = match msg {
        WM_LBUTTONUP => with(|p| p.dash_click(lo(lp), hi(lp))),
        WM_MOUSEWHEEL => with(|p| {
            let notches = f32::from((wp >> 16) as u16 as i16) / 120.0;
            p.dash.scroll = (p.dash.scroll - notches * 80.0 * p.scale).clamp(0.0, p.dash.hits.max_scroll);
            p.redraw_dash();
        }),
        WM_TIMER if wp == DASH_TICK => with(Pet::redraw_dash),
        _ => None,
    };
    if handled.is_some() {
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}
