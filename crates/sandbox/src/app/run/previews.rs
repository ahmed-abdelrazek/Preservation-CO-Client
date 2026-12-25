use super::*;
pub(super) fn screens(
    mut assets: Assets,
    mut front_view: frontend_view::View,
    mut front: frontend::Frontend,
    output: PathBuf,
) -> Result<()> {
    let normal = cursors::ani(&assets.read("data/Cursor/Normal.ani")?)?;
    let button = cursors::cur(&assets.read("data/Cursor/Button.cur")?)?;
    println!(
        "Validated {} native cursor frames and button cursor {}x{}",
        normal.frames.len(),
        button.width,
        button.height
    );
    if output.exists() {
        return Err("Choose a new preview screenshot directory".into());
    }
    std::fs::create_dir_all(&output)?;
    let first = &normal.frames[0];
    image::save_buffer(
        output.join("cursor-normal.png"),
        &first.rgba,
        u32::from(first.width),
        u32::from(first.height),
        image::ColorType::Rgba8,
    )?;
    image::save_buffer(
        output.join("cursor-button.png"),
        &button.rgba,
        u32::from(button.width),
        u32::from(button.height),
        image::ColorType::Rgba8,
    )?;
    front_view
        .render(&front, Duration::ZERO)
        .0
        .save(output.join("login.png"))?;
    front_view
        .render(&front, Duration::from_millis(500))
        .0
        .save(output.join("login-group-transition.png"))?;
    front.hover = Some(frontend::Action::Group(1));
    front.edited();
    front_view
        .render(&front, Duration::from_millis(750))
        .0
        .save(output.join("group-hover.png"))?;
    for (index, name) in [
        (9, "group-hover-second-column.png"),
        (7, "group-hover-bottom.png"),
    ] {
        if front.catalog.groups.len() > index {
            front.hover = Some(frontend::Action::Group(index));
            front.edited();
            front_view
                .render(&front, Duration::from_millis(750))
                .0
                .save(output.join(name))?;
        }
    }
    front.hover = None;
    front.apply(frontend::Action::Server(1), Duration::from_millis(1000));
    front_view.render(&front, Duration::from_millis(1000));
    front_view
        .render(&front, Duration::from_millis(1500))
        .0
        .save(output.join("server-selection.png"))?;
    front.hover = Some(frontend::Action::Server(2));
    front.edited();
    front_view.render(&front, Duration::from_millis(1500));
    front_view
        .render(&front, Duration::from_millis(1650))
        .0
        .save(output.join("server-hover.png"))?;
    front.hover = None;
    front.account.insert("preview");
    front.password.insert("preview");
    front.enter(Duration::ZERO);
    front_view
        .render(&front, Duration::from_millis(1750))
        .0
        .save(output.join("loading-login.png"))?;
    // Exercise the rendered lettering with stationary online progress,
    // including the UI cache and original bitmap crops, without sockets.
    front.online = true;
    front.online_progress = Some((0.75, "Internal fixture only".into()));
    front.edited();
    let mut previous: Option<image::RgbaImage> = None;
    for (index, ms) in [0, 334, 667, 1000].into_iter().enumerate() {
        let image = front_view.render(&front, Duration::from_millis(ms)).0;
        if previous
            .as_ref()
            .is_some_and(|p| p.as_raw() == image.as_raw())
        {
            return Err("Loading lettering froze at stationary progress".into());
        }
        image.save(output.join(format!("loading-wait-{index}.png")))?;
        previous = Some(image.clone());
    }
    front_view.set_viewport([1366., 768.]);
    front_view
        .render(&front, Duration::from_millis(1000))
        .0
        .save(output.join("loading-wide.png"))?;
    front_view.set_viewport([1024., 768.]);
    front.online = false;
    front.online_progress = None;
    front.edited();
    front.update(frontend::LOADING_TIME, true);
    front_view
        .render(&front, frontend::LOADING_TIME)
        .0
        .save(output.join("class.png"))?;
    front.apply(frontend::Action::Next, frontend::LOADING_TIME);
    front.name.insert("PreviewHero");
    front_view
        .render(&front, frontend::LOADING_TIME)
        .0
        .save(output.join("details.png"))?;
    front.apply(frontend::Action::Create, frontend::LOADING_TIME);
    front_view
        .render(&front, frontend::LOADING_TIME)
        .0
        .save(output.join("confirm.png"))?;
    front.enter(frontend::LOADING_TIME);
    front_view
        .render(&front, Duration::from_millis(5250))
        .0
        .save(output.join("loading-world.png"))?;
    front.return_login();
    front.history = vec!["PreviewOne".into(), "PreviewTwo".into()];
    front.history_open = true;
    front.edited();
    front_view
        .render(&front, Duration::from_secs(8))
        .0
        .save(output.join("account-history.png"))?;
    front.apply(
        frontend::Action::Link(frontend::Link::Help),
        Duration::from_secs(9),
    );
    front_view
        .render(&front, Duration::from_secs(9))
        .0
        .save(output.join("help-notice.png"))?;
    front.notice = None;
    front.page = frontend::Page::Class;
    front.hover = Some(frontend::Action::Card(4));
    front.edited();
    front_view.render(&front, Duration::from_secs(10));
    front_view
        .render(&front, Duration::from_millis(10400))
        .0
        .save(output.join("class-hover.png"))?;
    front.apply(frontend::Action::Card(4), Duration::from_secs(11));
    front.hover = None;
    front_view.render(&front, Duration::from_secs(11));
    front_view
        .render(&front, Duration::from_millis(11300))
        .0
        .save(output.join("class-selection-effect.png"))?;
    front_view.set_viewport([1366.0, 768.0]);
    front.edited();
    front_view
        .render(&front, Duration::from_secs(12))
        .0
        .save(output.join("class-wide.png"))?;
    front.page = frontend::Page::Details;
    front.edited();
    front_view
        .render(&front, Duration::from_secs(13))
        .0
        .save(output.join("details-wide.png"))?;
    front.return_login();
    front.hover = Some(frontend::Action::Remember);
    front.pointer = [800.0, 660.0];
    front_view.render(&front, Duration::from_secs(14));
    front_view
        .render(&front, Duration::from_millis(14400))
        .0
        .save(output.join("login-wide-tooltip.png"))?;
    front_view.set_viewport([1024.0, 768.0]);
    front.hover = None;
    front.password = frontend::Input::default();
    front.apply(frontend::Action::Login, Duration::from_secs(15));
    front_view
        .render(&front, Duration::from_secs(15))
        .0
        .save(output.join("login-error-dialog.png"))?;
    front.apply(frontend::Action::Dismiss, Duration::from_secs(15));
    front.apply(frontend::Action::Remember, Duration::from_secs(16));
    front_view
        .render(&front, Duration::from_secs(16))
        .0
        .save(output.join("remember-confirmation.png"))?;
    front.apply(frontend::Action::DialogCancel, Duration::from_secs(16));
    front.apply(frontend::Action::ClearAccount, Duration::from_secs(17));
    front_view
        .render(&front, Duration::from_secs(17))
        .0
        .save(output.join("clear-confirmation.png"))?;
    front.apply(frontend::Action::DialogCancel, Duration::from_secs(17));
    front.apply(frontend::Action::Exit, Duration::from_secs(18));
    front_view
        .render(&front, Duration::from_secs(18))
        .0
        .save(output.join("exit-confirmation.png"))?;
    front.apply(frontend::Action::DialogCancel, Duration::from_secs(18));
    front.page = frontend::Page::World;
    front.escape(Duration::from_secs(18));
    let mut dialog = world_dialog::View::load(&mut assets)?;
    dialog
        .render(&front)
        .expect("world exit panel")
        .0
        .save(output.join("world-exit-dialog.png"))?;
    front.apply(frontend::Action::OfflineTraining, Duration::from_secs(18));
    dialog
        .render(&front)
        .expect("offline training notice")
        .0
        .save(output.join("world-offline-notice.png"))?;
    front.escape(Duration::from_secs(18));
    front.page = frontend::Page::Details;
    front.focus = frontend::Field::Name;
    front.name = frontend::Input::default();
    front.apply(frontend::Action::Create, Duration::from_secs(19));
    front_view
        .render(&front, Duration::from_secs(19))
        .0
        .save(output.join("creation-error-dialog.png"))?;
    front_view.set_viewport([600.0, 900.0]);
    front.revision += 1;
    front_view
        .render(&front, Duration::from_secs(20))
        .0
        .save(output.join("creation-error-tall.png"))?;
    println!("Saved preview and interaction screens; no network or database changes.");
    Ok(())
}
