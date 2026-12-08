//! Renders the companion in every look into one PNG sheet, and the dashboard beside it:
//! `cargo run -p paseo-companion --example preview -- out.png [art dir]`.

use companion_core::{companion::Mode, config::Art, i18n::Lang};
use companion_draw::{Bubble, CompanionView, Fonts, Look, Pixmap, Sprites, companion_size, draw_companion};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "companion.png".into());
    let art = args.next().map(std::path::PathBuf::from);
    let (regular, bold) = companion_draw::default_fonts();
    let mut fonts = Fonts::new(&regular, &bold);
    let scale = 1.25;
    // PREVIEW_LANG=ko: the Korean labels
    let lang = if std::env::var("PREVIEW_LANG").is_ok_and(|l| l == "ko") { Lang::Ko } else { Lang::En };
    let sprites = Sprites::load(art.as_deref(), Art::default(), (128.0 * scale) as u32);
    let (w, h) = companion_size(sprites.px(), scale);
    let ask = Bubble::Ask {
        agent: "my-app".into(),
        tool: "Bash".into(),
        text: "cargo test --workspace".into(),
        detail: "Run the test suite".into(),
        index: 0,
        count: 2,
    };
    let done = Bubble::Note { mode: Mode::Done, agent: "Fix login redirect".into(), text: String::new() };
    let err = Bubble::Note { mode: Mode::Error, agent: "api-server".into(), text: "Rate limited, retry in 30 s".into() };
    let off = Bubble::Info {
        text: if lang == Lang::Ko { "Paseo 비밀번호가 필요해요 · 클릭해서 입력" } else { "Paseo needs its password · click to enter it" }.into(),
    };
    let cells: [(Look, Option<&Bubble>, bool); 8] = [
        (Look::Idle, None, false),
        (Look::Working, None, false),
        (Look::Ask, Some(&ask), false),
        (Look::Done, Some(&done), false),
        (Look::Error, Some(&err), false),
        (Look::Offline, Some(&off), false),
        (Look::Ask, Some(&ask), true),
        (Look::Poke, None, false),
    ];
    let mut sheet = Pixmap::new(w * 4, h * 2).unwrap();
    sheet.fill(tiny_skia_bg());
    let mut pm = Pixmap::new(w, h).unwrap();
    for (i, (look, bubble, below)) in cells.into_iter().enumerate() {
        draw_companion(&mut pm, &mut fonts, &sprites, &CompanionView { look, t_ms: 700, bubble, below, scale, lang });
        sheet.draw_pixmap(((i % 4) as u32 * w) as i32, ((i / 4) as u32 * h) as i32, pm.as_ref(), &Default::default(), Default::default(), None);
    }
    sheet.save_png(&out).unwrap();
    println!("{out}: {}x{}", sheet.width(), sheet.height());
    dashboard(&out.replace(".png", "-dashboard.png"), &mut fonts, scale, lang);
}

/// The dashboard with made-up sessions.
fn dashboard(out: &str, fonts: &mut Fonts, scale: f32, lang: Lang) {
    use companion_core::paseo::{Agent, Permission, Status};
    let now = 1_796_634_000;
    let mk = |id: &str, title: &str, status, model: &str, branch: &str, ago: i64| Agent {
        id: id.into(),
        title: title.into(),
        status,
        provider: if model.starts_with("gpt") { "codex".into() } else { "claude".into() },
        model: model.into(),
        branch: branch.into(),
        updated: Some(now - ago),
        ..Agent::default()
    };
    let mut ask = mk("1", "Add dark mode", Status::Running, "opus-5.5", "main", 20);
    ask.pending.push(Permission { id: "p".into(), tool: "Bash".into(), title: "cargo test --workspace".into(), detail: String::new() });
    let a2 = mk("2", "Refactor auth middleware", Status::Running, "sonnet-5.5", "auth-refactor", 95);
    let a3 = mk("3", "Upgrade dependencies", Status::Idle, "opus-5.5", "deps", 1800);
    let a4 = mk("4", "Flaky test hunt", Status::Idle, "opus-5.5", "ci-fix", 7200);
    let mut a5 = mk("5", "Deploy preview", Status::Error, "gpt-5.5-codex", "main", 300);
    a5.last_error = Some("Rate limited · retry in 30 s".into());
    let a6 = mk("6", "Docs: setup guide", Status::Idle, "haiku-5.5", "main", 90_000);
    let sample = vec![&ask, &a2, &a3, &a4, &a5, &a6];
    // DASH_AGENTS=<a fetch_agents_response frame saved as JSON>: the real list instead of the made-up one
    let mut state = companion_core::companion::Companion::new(3000, 3000);
    state.set_connected(true, "");
    let real = std::env::var("DASH_AGENTS").ok().and_then(|f| std::fs::read_to_string(f).ok());
    let now = match &real {
        Some(t) => {
            state.apply(companion_core::paseo::parse(t), 0);
            std::env::var("DASH_NOW").ok().and_then(|n| n.parse().ok()).unwrap_or(now)
        }
        None => {
            state.apply(companion_core::paseo::Incoming::Agents(sample.into_iter().cloned().collect()), 0);
            now
        }
    };
    let sections = state.board(now);
    let show_old = std::env::var("DASH_OLD").is_ok();
    let max_h = std::env::var("DASH_MAX_H").ok().and_then(|n| n.parse().ok()).unwrap_or(2000);
    let (w, h) = companion_draw::dashboard_size(&sections, show_old, scale, max_h);
    let mut pm = Pixmap::new(w, h).unwrap();
    companion_draw::draw_dashboard(&mut pm, fonts, &companion_draw::DashView { sections: &sections, show_old, now, scale, lang, scroll: 0.0, connected: true });
    let mut bg = Pixmap::new(w + 40, h + 40).unwrap();
    bg.fill(tiny_skia_bg());
    bg.draw_pixmap(20, 20, pm.as_ref(), &Default::default(), Default::default(), None);
    bg.save_png(out).unwrap();
    println!("{out}: {w}x{h}");
}

fn tiny_skia_bg() -> companion_draw::Color {
    companion_draw::Color::from_rgba8(120, 110, 140, 255)
}
