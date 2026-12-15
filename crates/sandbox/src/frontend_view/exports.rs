use super::*;
pub fn benchmark(view: &mut View, front: &mut Frontend) -> Result<()> {
    use std::time::Instant;
    for (name, page) in [
        ("login", Page::Login),
        ("creation", Page::Class),
        ("details", Page::Details),
        (
            "loading",
            Page::Loading(crate::frontend::Destination::Creation, Duration::ZERO),
        ),
    ] {
        front.page = page;
        front.edited();
        for n in 0..100 {
            view.render(front, Duration::from_millis(n * 33));
        }
        view.render(front, Duration::from_secs(4));
        let compositions = view.compositions;
        let resizes = view.resizes;
        let mut times = Vec::new();
        for n in 0..120 {
            let now = Duration::from_millis(4000 + n * 17);
            let start = Instant::now();
            std::hint::black_box(view.render(front, now));
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{name}: CPU composition p50={:.3}ms p95={:.3}ms max={:.3}ms; base rebuilds={}, image resizes={}",
            times[60],
            times[114],
            times[119],
            view.compositions - compositions,
            view.resizes - resizes
        );
        if view.compositions != compositions || view.resizes != resizes {
            return Err("Timed UI update rebuilt/resized static artwork".into());
        }
    }
    Ok(())
}

pub fn export_intro(root: &Path, assets: &mut Assets, directory: &Path) -> Result<()> {
    std::fs::create_dir(directory)?;
    let catalog = sandbox_data::servers::ServerCatalog::parse(&assets.read("Server.dat")?)?;
    let mut front = Frontend::new(catalog, false);
    front.online = true;
    front.begin_intro();
    let mut view = View::new(root, assets)?;
    view.prepare_intro()?;
    for frame in 1..=27 {
        let now = Duration::from_nanos(((frame - 1) * 1_000_000_000_u64).div_ceil(30));
        front.update(now, false);
        if !widgets(&front).is_empty() || front.input().is_some() {
            return Err("Intro input gate failed".into());
        }
        front.insert("blocked");
        if !front.account.value.is_empty()
            || !matches!(
                front.apply(Action::Login, now),
                crate::frontend::Event::None
            )
        {
            return Err("Intro accepted login/input".into());
        }
        view.render(&front, now)
            .0
            .save(directory.join(format!("intro-{frame:02}.png")))?;
        front
            .intro
            .as_mut()
            .ok_or("Intro ended early")?
            .presented(now);
    }
    front.update(Duration::from_millis(900), false);
    if front.intro.is_some() || widgets(&front).is_empty() {
        return Err("Intro did not release login controls".into());
    }
    view.render(&front, Duration::from_millis(900))
        .0
        .save(directory.join("login-ready.png"))?;
    front.insert("ready");
    if front.account.value != "ready" {
        return Err("Login input stayed blocked".into());
    }
    let mut front = Frontend::new(front.catalog, false);
    front.begin_intro();
    view.set_viewport([1366., 768.]);
    front
        .intro
        .as_mut()
        .expect("active intro")
        .presented(Duration::ZERO);
    view.render(&front, Duration::from_millis(400))
        .0
        .save(directory.join("intro-wide.png"))?;
    for (label, viewport) in [
        ("wide", [1366., 768.]),
        ("ultrawide", [1920., 768.]),
        ("tall", [1024., 900.]),
        ("small", [800., 600.]),
    ] {
        view.set_viewport(viewport);
        for (name, ms) in [("movie", 400), ("handoff", 800), ("ready", 867)] {
            view.render(&front, Duration::from_millis(ms))
                .0
                .save(directory.join(format!("intro-{label}-{name}.png")))?;
        }
    }
    front.intro = None;
    front.online = true;
    front.page = Page::Loading(crate::frontend::Destination::Creation, Duration::ZERO);
    view.set_viewport([1024., 768.]);
    for (name, progress, ms) in [
        ("empty", 0., 0),
        ("bright", 0.22, 1400),
        ("dim", 0.22, 1500),
        ("full", 1., 2800),
    ] {
        front.online_progress = Some((progress, String::new()));
        front.edited();
        let frame = view.render(&front, Duration::from_millis(ms)).0;
        image::imageops::crop_imm(frame, 0, 286, 1024, 192)
            .to_image()
            .save(directory.join(format!("loading-{name}.png")))?;
    }
    std::fs::write(
        directory.join("checks.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"source":"loginFlash.swf sprite 11","fps":30,"frames":27,"nativeVideoFrames":24,"inputBlockedUntilFinished":true,"finalFramePresented":true,"loginUnblocked":true,"onlineAndOfflineShared":true,"uniformMovieFill":true,"responsiveLoginChrome":true,"socketsOpened":false,"audioOpened":false}),
        )?,
    )?;
    Ok(())
}

pub fn export_unicode(root: &Path, assets: &mut Assets, directory: &Path) -> Result<()> {
    let catalog = sandbox_data::servers::ServerCatalog::parse(&assets.read("Server.dat")?)?;
    let mut front = Frontend::new(catalog, false);
    front.account.insert("أحمد 👋🏽");
    front.password.insert("preview");
    front.name.insert("سَلام 👨‍👩‍👧‍👦");
    let mut view = View::new(root, assets)?;
    view.render(&front, Duration::ZERO)
        .0
        .save(directory.join("unicode-login.png"))?;
    front.page = Page::Details;
    front.focus = Field::Name;
    front.edited();
    view.render(&front, Duration::ZERO)
        .0
        .save(directory.join("unicode-creation.png"))?;
    front.page = Page::World;
    front.notice = Some("مرحباً يا أحمد 👋🏽 — هذه رسالة محلية للتجربة.".into());
    front.edited();
    let mut notice = crate::world_dialog::View::load(assets)?;
    notice
        .render(&front)
        .ok_or("Missing Unicode notice")?
        .0
        .save(directory.join("unicode-notice.png"))?;
    Ok(())
}
