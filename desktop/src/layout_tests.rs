use super::*;
pub(super) fn sample() -> Dashboard {
    let mut d = Dashboard::new(
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap(),
    );
    for host in ["play.example.org:25565", "second.example.org:25565"] {
        let mut s = session::Session::saved(host.into(), "Player0123456789".into(), 779);
        s.sample_online();
        d.engine.sessions.push(s);
    }
    d.engine.scheduler.jobs.push((session::now() + 2500, false));
    d.engine
        .history
        .push_back("play.example.org:25565  ·  Player0123456789  ·  เข้าเกมแล้ว".into());
    d
}

#[test]
fn bot_shortcuts_follow_the_correct_server() {
    let mut d = sample();
    for (i, page) in [(1, Page::Manual), (0, Page::Inventory)] {
        let s = &d.engine.sessions[i];
        d.open_bot((s.address.clone(), s.player.clone()), page);
        assert_eq!(d.view.page, page);
        assert_eq!(d.selected_indices(), [i]);
    }
}

#[test]
fn all_pages_fit_the_window_width() {
    let mut d = sample();
    let mut overflow = vec![];
    for (scale, fallback) in [
        (1.0, false),
        (1.25, false),
        (1.5, false),
        (2.0, false),
        (1.0, true),
    ] {
        for width in [360., 480., 760., 810., 960., 1120., 1440.] {
            let ctx = egui::Context::default();
            if !fallback {
                configure_fonts(&ctx);
            }
            for &(page, _, _) in SIDEBAR_SECTIONS.iter().flat_map(|(_, pages)| *pages) {
                for selected in [false, true] {
                    if selected
                        && !matches!(page, Page::Inventory | Page::Manual | Page::Automation)
                    {
                        continue;
                    }
                    d.view.page = page;
                    d.view.selected_bot = selected.then(|| {
                        (
                            d.engine.sessions[0].address.clone(),
                            d.engine.sessions[0].player.clone(),
                        )
                    });
                    for _ in 0..2 {
                        let mut input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 650.),
                            )),
                            ..Default::default()
                        };
                        input
                            .viewports
                            .get_mut(&egui::ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(scale);
                        let _ = ctx.run(input, |ctx| d.render(ctx, [2, 2, 0, 0]));
                    }
                    let (content, available) = ctx
                        .data(|d| d.get_temp::<(f32, f32)>(egui::Id::new("content-width")))
                        .unwrap();
                    if content > available + 1. {
                        overflow.push((
                            scale,
                            fallback,
                            width,
                            page,
                            selected,
                            content - available,
                        ));
                    }
                }
            }
        }
    }
    assert!(
        overflow.is_empty(),
        "layout overflow in points {overflow:?}"
    );
}

fn frame(
    app: &mut Dashboard,
    ctx: &egui::Context,
    width: f32,
    events: Vec<egui::Event>,
) -> Vec<(String, egui::Pos2)> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 790.),
        )),
        events,
        ..Default::default()
    };
    ctx.run(input, |ctx| app.render(ctx, [2, 2, 0, 0]))
        .shapes
        .into_iter()
        .filter_map(|shape| {
            let egui::Shape::Text(text) = shape.shape else {
                return None;
            };
            Some((
                text.galley.text().into(),
                text.pos + text.galley.size() * 0.5,
            ))
        })
        .collect()
}

fn click(app: &mut Dashboard, ctx: &egui::Context, width: f32, label: &str) {
    frame(app, ctx, width, vec![]);
    let labels = frame(app, ctx, width, vec![]);
    let pos = labels
        .iter()
        .find(|(s, _)| s == label)
        .unwrap_or_else(|| panic!("missing {label} from {labels:?}"))
        .1;
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            width,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn metrics_filter_the_fleet_and_sidebar_switches_pages() {
    let mut d = sample();
    let ctx = egui::Context::default();
    configure_fonts(&ctx);
    let w = 1250.;
    click(&mut d, &ctx, w, "ออฟไลน์");
    let filtered = frame(&mut d, &ctx, w, vec![]);
    assert!(filtered.iter().any(|(s, _)| s == "แสดงบอททั้งหมด"));
    click(&mut d, &ctx, w, "แสดงบอททั้งหมด");
    assert!(frame(&mut d, &ctx, w, vec![])
        .iter()
        .any(|(s, _)| s == "Player0123456789"));
    click(&mut d, &ctx, w, "ควบคุม");
    assert_eq!(d.view.page, Page::Manual);
    assert_eq!(d.selected_indices(), [0]);
    click(&mut d, &ctx, w, "ตกแต่งธีม");
    assert_eq!(d.view.page, Page::Appearance);
    click(&mut d, &ctx, w, "Cloud");
    assert_eq!(d.background, theme::PRESETS[1].bg);
}

#[test]
fn group_selection_follows_filter_and_does_not_leak_to_another_view() {
    let mut app = sample();
    let ctx = egui::Context::default();
    configure_fonts(&ctx);
    click(&mut app, &ctx, 1440., "เลือกทั้งหมด (2)");
    assert_eq!(app.view.selection.marked.len(), 2);
    click(&mut app, &ctx, 1440., "ข้อมูล");
    let labels = frame(&mut app, &ctx, 1440., vec![]);
    assert!(labels.iter().any(|(t, _)| t.starts_with("เวลาออนไลน์")));
    let mut other = View::default();
    std::mem::swap(&mut app.view, &mut other);
    assert!(app.view.selection.marked.is_empty() && app.view.selection.details.is_none());
    std::mem::swap(&mut app.view, &mut other);
    click(&mut app, &ctx, 1440., "ออฟไลน์");
    frame(&mut app, &ctx, 1440., vec![]);
    assert!(app.view.selection.marked.is_empty() && app.view.selection.details.is_none());
}

#[test]
fn compact_navigation_opens_and_selects_a_page() {
    let mut d = sample();
    let ctx = egui::Context::default();
    configure_fonts(&ctx);
    click(&mut d, &ctx, 360., "เมนู");
    click(&mut d, &ctx, 360., "ตารางเวลา");
    assert_eq!(d.view.page, Page::Schedule);
}

#[cfg(windows)]
#[test]
#[ignore = "opens a Windows GUI using only sample sessions"]
fn windows_screenshots() {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    struct Preview {
        app: Dashboard,
        index: usize,
        frames: usize,
        path: std::path::PathBuf,
    }
    const WIDTHS: [f32; 4] = [360., 480., 810., 1440.];
    const PAGES: [Page; 7] = [
        Page::Fleet,
        Page::Manual,
        Page::Inventory,
        Page::Automation,
        Page::Connect,
        Page::Mobile,
        Page::Maintenance,
    ];
    impl eframe::App for Preview {
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            if self.index >= WIDTHS.len() * PAGES.len() * 2 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            let width = WIDTHS[self.index / (PAGES.len() * 2)];
            let style = self.index / PAGES.len() % 2;
            let page = PAGES[self.index % PAGES.len()];
            let preset = &theme::PRESETS[style];
            self.app.background = preset.bg;
            self.app.accent = preset.accent;
            self.app.view.page = page;
            self.app.motion = false;
            self.app.view.selected_bot = Some((
                self.app.engine.sessions[0].address.clone(),
                self.app.engine.sessions[0].player.clone(),
            ));
            if self.frames == 0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(width, 740.)));
            }
            self.app.render(ctx, [2, 2, 0, 0]);
            self.frames += 1;
            if self.frames == 5 {
                assert!(
                    (ctx.screen_rect().width() - width).abs() <= 1.,
                    "unexpected width {:?}, target {width}",
                    ctx.screen_rect()
                );
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            let image = ctx.input(|input| {
                input.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = image {
                let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    self.path
                        .join(format!("native-{width}-{}-{page:?}.png", preset.name)),
                    &bytes,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                self.index += 1;
                self.frames = 0;
            }
            assert!(self.frames < 120);
            ctx.request_repaint();
        }
    }
    let path = std::path::PathBuf::from(
        std::env::var("DISISCRAFT_SCREENSHOTS").unwrap_or("target/screens".into()),
    );
    std::fs::create_dir_all(&path).unwrap();
    eframe::run_native(
        "DisIsCraft layout fixture",
        eframe::NativeOptions {
            event_loop_builder: Some(Box::new(|builder| {
                builder.with_any_thread(true);
            })),
            persist_window: false,
            viewport: egui::ViewportBuilder::default().with_inner_size([360., 740.]),
            ..Default::default()
        },
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            Ok(Box::new(Preview {
                app: sample(),
                index: 0,
                frames: 0,
                path,
            }))
        }),
    )
    .unwrap();
}

#[cfg(windows)]
#[test]
#[ignore = "interactive Windows benchmark with the loopback server in tests/bench_windows.py"]
fn windows_benchmark() {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    let Some(test) = std::env::var_os("DISISCRAFT_BENCH_PORT") else {
        return;
    };
    let port = test.to_str().unwrap().parse::<u16>().unwrap();
    let count = std::env::var("DISISCRAFT_BENCH_BOTS")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    assert!(matches!(count, 0 | 1 | 5 | 10));
    struct Bench(Desktop);
    impl eframe::App for Bench {
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            // Render the real fleet, excluding updater HTTP requests and user storage.
            self.0.with_manager(|app| {
                app.resources.tick(ctx);
                app.render(ctx, app.engine.counts());
            });
        }
        fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
            self.0.on_exit(gl);
        }
    }
    let title = format!("DisIsCraft benchmark {}", std::process::id());
    eframe::run_native(
        &title,
        eframe::NativeOptions {
            event_loop_builder: Some(Box::new(|builder| {
                builder.with_any_thread(true);
            })),
            persist_window: false,
            viewport: egui::ViewportBuilder::default()
                .with_title(title.clone())
                .with_inner_size([1080., 680.]),
            ..Default::default()
        },
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            let mut app = Dashboard::new(
                tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()?,
            );
            app.motion = false;
            for n in 0..count {
                let mut bot =
                    session::Session::saved(format!("127.0.0.1:{port}"), format!("Bench{n}"), 774);
                bot.reconnect = false;
                bot.keep_chat = true;
                bot.start(app.runtime.handle(), &app.wake);
                app.engine.sessions.push(bot);
            }
            Ok(Box::new(Bench(Desktop::new(app, cc.egui_ctx.clone()))))
        }),
    )
    .unwrap();
}
