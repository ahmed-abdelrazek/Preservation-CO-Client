use super::*;
pub(super) fn widget(
    rect: Rect,
    action: Action,
    label: impl Into<String>,
    selected: bool,
) -> Widget {
    Widget {
        rect,
        action,
        label: label.into(),
        selected,
        enabled: true,
    }
}
pub fn stage_position(cursor: [f32; 2], size: [f32; 2]) -> Option<[f32; 2]> {
    if size[0] <= 0.0
        || size[1] <= 0.0
        || cursor[0] < 0.0
        || cursor[1] < 0.0
        || cursor[0] >= size[0]
        || cursor[1] >= size[1]
    {
        return None;
    }
    Some(crate::frontend_layout::Layout::new(size).point(cursor))
}
pub fn widgets(f: &Frontend) -> Vec<Widget> {
    if f.intro.is_some() {
        return Vec::new();
    }
    if f.has_modal() {
        return if f.modal_action() == Action::DialogAccept {
            vec![
                widget(
                    Rect(382.5, 415.0, 96.0, 26.0),
                    Action::DialogAccept,
                    "OK",
                    false,
                ),
                widget(
                    Rect(542.5, 415.0, 96.0, 26.0),
                    Action::DialogCancel,
                    "Cancel",
                    false,
                ),
            ]
        } else {
            vec![widget(
                Rect(462.5, 415.0, 96.0, 26.0),
                Action::Dismiss,
                "OK",
                false,
            )]
        };
    }
    widgets_for(f, f.page)
}
pub(super) fn widgets_for(f: &Frontend, page: Page) -> Vec<Widget> {
    let mut out = Vec::new();
    match page {
        Page::Login => {
            for (i, g) in f
                .catalog
                .groups
                .iter()
                .enumerate()
                .skip(f.group_page * 16)
                .take(16)
            {
                let slot = i % 16;
                out.push(widget(
                    Rect(
                        57.0 + (slot / 8) as f32 * 157.85,
                        168.0 + (slot % 8) as f32 * 51.9,
                        158.0,
                        58.0,
                    ),
                    Action::Group(i),
                    &g.name,
                    i == f.group,
                ));
            }
            if f.catalog.groups.len() > 16 {
                out.push(widget(
                    Rect(60.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(214.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(true),
                    "Next",
                    false,
                ));
            }
            for (i, s) in f.catalog.groups[f.group]
                .servers
                .iter()
                .enumerate()
                .skip(f.server_page * 12)
                .take(12)
            {
                let slot = i % 12;
                out.push(widget(
                    Rect(
                        425.7 + (slot % 3) as f32 * 168.3,
                        193.75 + (slot / 3) as f32 * 91.25,
                        170.0,
                        90.0,
                    ),
                    Action::Server(i),
                    &s.name,
                    i == f.server,
                ));
            }
            if f.catalog.groups[f.group].servers.len() > 12 {
                out.push(widget(
                    Rect(430.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(790.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(true),
                    "Next",
                    false,
                ));
            }
            out.push(widget(
                Rect(469.0, 642.0, 124.0, 25.0),
                Action::Focus(Field::Account),
                "",
                f.focus == Field::Account,
            ));
            out.push(widget(
                Rect(469.0, 673.0, 145.0, 25.0),
                Action::Focus(Field::Password),
                "",
                f.focus == Field::Password,
            ));
            out.push(widget(
                Rect(596.5, 646.4, 17.0, 15.0),
                Action::ToggleHistory,
                "",
                f.history_open,
            ));
            out.push(widget(
                Rect(624.5, 647.4, 22.0, 19.0),
                Action::Remember,
                "",
                false,
            ));
            out.push(widget(
                Rect(655.5, 647.4, 20.0, 20.0),
                Action::ClearAccount,
                "",
                false,
            ));
            for (link, x, w) in [
                (crate::frontend::Link::SignUp, 26.05, 82.0),
                (crate::frontend::Link::Purchase, 138.0, 109.0),
                (crate::frontend::Link::Help, 255.85, 57.0),
            ] {
                out.push(widget(
                    Rect(x, 713.35, w, 24.0),
                    Action::Link(link),
                    "",
                    false,
                ));
            }
            let mut enter = widget(
                Rect(650.0, 706.0, 132.0, 40.0),
                Action::Login,
                "Enter",
                false,
            );
            enter.enabled = f.selected_server().is_some();
            out.push(enter);
            out.push(widget(
                Rect(859.0, 707.0, 132.0, 40.0),
                Action::Exit,
                "Exit",
                false,
            ));
        }
        Page::Class => {
            for i in 0..8 {
                out.push(widget(
                    card_rect(i),
                    Action::Card(i),
                    format!(
                        "{} {}",
                        if i % 2 == 0 { "Male" } else { "Female" },
                        PROFESSIONS[i / 2]
                    ),
                    i == selected_card(f),
                ));
            }
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(859.05, 698.0, 132.0, 40.0),
                Action::Next,
                "Next",
                true,
            ));
        }
        Page::Details => {
            // The silhouettes and the buttons both select body size.
            out.push(widget(
                body_hit_rect(f.female, true),
                Action::Large(true),
                "",
                f.large,
            ));
            out.push(widget(
                body_hit_rect(f.female, false),
                Action::Large(false),
                "",
                !f.large,
            ));
            out.push(widget(
                Rect(805.0, 389.0, 146.0, 23.0),
                Action::Focus(Field::Name),
                "",
                true,
            ));
            out.push(widget(
                Rect(799.3, 438.0, 78.0, 48.0),
                Action::Large(true),
                "Big",
                f.large,
            ));
            out.push(widget(
                Rect(889.3, 438.0, 78.0, 48.0),
                Action::Large(false),
                "Small",
                !f.large,
            ));
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(843.0, 696.0, 164.0, 40.0),
                Action::Create,
                "Create the character",
                !f.name.value.trim().is_empty(),
            ));
        }
        Page::Confirm => {
            out.push(widget(
                Rect(370.0, 463.0, 96.0, 26.0),
                Action::Accept,
                "OK",
                false,
            ));
            out.push(widget(
                Rect(535.0, 463.0, 96.0, 26.0),
                Action::Cancel,
                "Cancel",
                false,
            ));
        }
        _ => {}
    };
    if page == Page::Login && f.history_open {
        let top = 637.0 - f.history.len().max(1) as f32 * 24.0;
        for (i, name) in f.history.iter().enumerate() {
            out.push(widget(
                Rect(468.0, top + i as f32 * 24.0, 146.0, 24.0),
                Action::ChooseAccount(i),
                name,
                i == f.history_index,
            ));
        }
    }
    out
}
pub(super) fn selected_card(f: &Frontend) -> usize {
    f.profession * 2 + usize::from(f.female)
}
pub(super) fn card_rect(i: usize) -> Rect {
    Rect(32.5 + i as f32 * 120.0, 181.5, 120.0, 410.0)
}
pub(super) fn body_rect(female: bool, big: bool) -> Rect {
    match (female, big) {
        (false, true) => Rect(31.45, 141.35, 500.0, 705.0),
        (false, false) => Rect(399.7, 318.362, 312.0, 453.0),
        (true, true) => Rect(161.7, 168.65, 250.0, 650.0),
        (true, false) => Rect(482.06, 343.52, 156.0, 405.0),
    }
}
pub(super) fn animated_card_rect(i: usize, bitmap: u16) -> Rect {
    let (w, h) = match bitmap {
        1 | 23 => (120.0, 410.0),
        21 => (140.0, 430.0),
        _ => (150.0, 450.0),
    };
    Rect(92.5 + i as f32 * 120.0 - w * 0.5, 386.5 - h * 0.5, w, h)
}
pub(super) fn body_hit_rect(female: bool, big: bool) -> Rect {
    let mut rect = body_rect(female, big);
    rect.3 = rect.3.min(660.0 - rect.1);
    rect
}
pub fn hit(f: &Frontend, cursor: [f32; 2], size: [f32; 2]) -> Option<Action> {
    let p = stage_position(cursor, size)?;
    widgets(f)
        .into_iter()
        .rev()
        .find(|w| {
            w.enabled
                && crate::frontend_layout::Layout::new(size)
                    .rect(f.page, w.action, w.rect)
                    .contains(p)
        })
        .map(|w| w.action)
}
