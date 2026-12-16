use super::*;
impl View {
    pub(in super::super) fn communication_controls(&self) -> Vec<Button> {
        let mut controls = self.strip_controls();
        let ui = &self.social_ui;
        let c = &ui.comm;
        let mut add = |action, x, y, w, h, art, selected| {
            controls.push(Button {
                action,
                rect: [x, y, w, h],
                art,
                selected,
            })
        };
        if self.broadcasts_open {
            let (x, y) = (100., 35.);
            add(Background, x, y, 340., 426., "ad_MainBG", false);
            add(
                BroadcastClose,
                x + 304.,
                y + 12.,
                16.,
                16.,
                "Button5",
                false,
            );
            add(Help(52), x + 284., y + 12., 16., 16., "", false);
            for (i, (dx, a)) in [
                (30., "ad_queue"),
                (93., "ad_myqueue"),
                (168., "ad_publish"),
                (231., "ad_my"),
            ]
            .into_iter()
            .enumerate()
            {
                add(
                    Tab(i),
                    x + dx,
                    y + 395.,
                    if i % 2 == 0 { 63. } else { 75. },
                    20.,
                    a,
                    c.tab == i,
                );
            }
            for i in 0..self.broadcast_rows().len().min(10) {
                if let Some(row) = self.pending_broadcasts().nth(i)
                    && self
                        .status
                        .as_ref()
                        .is_some_and(|s| s.character.identity == row.sender_id)
                {
                    if row.position > 0 {
                        for (first, dx, art) in
                            [(false, 153., "ad_urgent5"), (true, 216., "ad_frist")]
                        {
                            add(
                                Promote(i, first),
                                x + dx,
                                y + 32. + 36. * i as f32,
                                60.,
                                18.,
                                art,
                                false,
                            );
                        }
                    }
                    continue;
                }
                add(
                    Contact(i),
                    x + 170.,
                    y + 32. + 36. * i as f32,
                    56.,
                    21.,
                    "ad_ContactBtn",
                    false,
                );
            }
            for next in [false, true] {
                add(
                    Page(next),
                    x + 302.,
                    y + 350. + 20. * u8::from(next) as f32,
                    18.,
                    18.,
                    if next { "Button174" } else { "Button173" },
                    false,
                );
            }
        }
        if self.panel == Some(Panel::Messages) {
            let [x, y] = self.center(660., 306.);
            add(Background, x, y, 636., 306., "Dialog37", false);
            add(BoardClose, x + 604., y + 14., 16., 16., "Button5", false);
            add(BoardClose, x + 543., y + 268., 59., 20., "Button3", false);
            add(Help(32), x + 471., y + 268., 59., 20., "Button4", false);
            if c.reading.is_some() {
                add(Cancel, x + 544., y + 214., 50., 20., "Button7", false);
            } else if c.editing {
                add(Compose, x + 47., y + 52., 544., 160., "", false);
                add(Publish, x + 495., y + 214., 42., 20., "Button0", false);
                add(Cancel, x + 544., y + 214., 50., 20., "Button7", false);
            }
            for (i, a) in [
                "Button375",
                "Button376",
                "Button377",
                "Button378",
                "Button379",
            ]
            .into_iter()
            .enumerate()
            {
                add(
                    Category(i),
                    x + 28. + 66. * i as f32,
                    y + 274.,
                    62.,
                    24.,
                    a,
                    c.category == i,
                );
            }
            for (action, dx, a) in [
                (Compose, 31., "Button370"),
                (Watch, 103., "Button371"),
                (Remove, 327., "Button373"),
                (BoardPage(false), 399., "Button334"),
                (BoardPage(true), 471., "Button335"),
                (Refresh, 543., "Button374"),
            ] {
                if c.editing || c.reading.is_some() {
                    add(Background, x + dx, y + 240., 59., 20., a, false);
                    continue;
                }
                add(action, x + dx, y + 240., 59., 20., a, false);
            }
            if !c.editing && c.reading.is_none() {
                for (i, row) in self.board_rows().iter().take(8).enumerate() {
                    add(
                        Row(i),
                        x + 27.,
                        y + 49. + i as f32 * 21.,
                        578.,
                        18.,
                        "",
                        c.selected.as_ref() == Some(&row.0),
                    );
                }
            }
        }
        if c.settings {
            let [x, y] = self.center(248., 208.);
            let y = y + 16.;
            add(Background, x, y, 241., 191., "Dialog36", false);
            add(Settings, x + 213., y + 7., 15., 15., "Button5", false);
            add(Settings, x + 145., y + 161., 60., 20., "Button3", false);
            add(Help(30), x + 35., y + 161., 60., 20., "Button4", false);
            add(History, x + 39., y + 129., 60., 20., "Button360", false);
            add(Filter, x + 148., y + 129., 60., 20., "Button361", false);
            for (i, a) in [
                "Check360", "Check361", "Check362", "Check363", "Check364", "Check366",
            ]
            .into_iter()
            .enumerate()
            {
                let left = x + 34. + 101. * (i % 2) as f32;
                let top = y + 28. + [0., 25., 52.][i / 2];
                add(Toggle(i), left, top, 55., 20., a, !c.toggled[i]);
                add(Palette(i), left + 58., top + 2., 16., 16., "", false);
            }
            add(
                FriendsOnly,
                x + 34.,
                y + 106.,
                55.,
                20.,
                "Check365",
                c.friends_only,
            );
            if let Some(i) = c.palette {
                for j in 0..8 {
                    add(
                        Color(j),
                        x + 110. + 101. * (i % 2) as f32,
                        y + 24. + 16. * j as f32,
                        16.,
                        16.,
                        "",
                        false,
                    );
                }
            }
        }
        if c.peer.is_some() && !ui.whisper_minimized {
            let [x, y] = self.whisper_origin();
            add(Window, x, y, 449., 319., "CSBottomBG", false);
            for (action, dx, dy, w, art) in [
                (Input, 21., 216., 317., ""),
                (Emotes, 51., 189., 23., "CSEmotion"),
                (History, 89., 189., 23., "CSDialog"),
                (Block, 128., 189., 23., "CSBlacklist"),
                (
                    Heart,
                    257.,
                    189.,
                    28.,
                    if self.peer_spouse().is_some() {
                        "CSChathearts2"
                    } else {
                        "CSChathearts1"
                    },
                ),
                (Details, 303., 194., 49., "CSChatparticular"),
                (Minimize, 412., 17., 17., "CSCloseico"),
                (Send, 300., 290., 64., "CSSend"),
                (End, 373., 290., 64., "CSClose"),
                (Help(50), 50., 290., 64., "CSHelp"),
            ] {
                add(
                    action,
                    x + dx,
                    y + dy,
                    w,
                    if action == Input { 60. } else { 23. },
                    art,
                    false,
                );
            }
            if let Some(p) = c.faces {
                add(
                    Background,
                    x + 21.,
                    y + 78.,
                    317.,
                    105.,
                    "CSEmotionBG",
                    false,
                );
                for i in 0..21u8 {
                    let id = p * 21 + i;
                    if id < 62 {
                        add(
                            Emote(id),
                            x + 52. + 32. * (i % 7) as f32,
                            y + 76. + 30. * (i / 7) as f32,
                            21.,
                            21.,
                            "",
                            false,
                        );
                    }
                }
                add(Turn(false), x + 218., y + 158., 16., 22., "CSPgle", false);
                add(Turn(true), x + 243., y + 158., 16., 22., "CSPgri", false);
            }
        }
        if ui.blacklist_open {
            let [x, y] = self.center(241., 191.);
            add(Background, x, y, 241., 191., "Image37", false);
            add(Block, x + 213., y + 7., 16., 16., "Button5", false);
            add(Block, x + 145., y + 161., 60., 20., "Button3", false);
            add(BlockName, x + 108., y + 105., 113., 20., "", false);
            add(Help(31), x + 35., y + 161., 60., 20., "Button4", false);
            add(Unblock, x + 38., y + 129., 60., 20., "Button363", false);
            add(Add, x + 147., y + 129., 60., 20., "Button362", false);
            if let Some(s) = &self.status {
                for i in 0..s.blacklist.len().min(5) {
                    add(
                        BlackRow(i),
                        x + 24.,
                        y + 27. + 15. * i as f32,
                        190.,
                        15.,
                        "",
                        false,
                    );
                }
            }
        }
        if ui.chat_log_open {
            let [x, y] = self.center(585., 321.);
            add(Background, x, y, 585., 321., "LogBk", false);
            add(History, x + 558., y + 10., 16., 16., "", false);
            add(Record, x + 336., y + 31., 75., 21., "", c.recording);
            add(Delete(false), x + 417., y + 30., 78., 25., "LogDel", false);
            add(
                Delete(true),
                x + 495.,
                y + 30.,
                78.,
                25.,
                "LogDelAll",
                false,
            );
            for (i, a) in ["LogG", "LogS", "LogFac", "LogFrd", "LogTeam", "LogAll"]
                .into_iter()
                .enumerate()
            {
                add(
                    LogFilter(i),
                    x + 32. + 90. * i as f32,
                    y + 58.,
                    78.,
                    25.,
                    a,
                    c.filter == LOG[i],
                );
            }
            add(Scroll(false), x + 545., y + 88., 17., 105., "", false);
            add(Scroll(true), x + 545., y + 193., 17., 105., "", false);
            add(Dates, x + 30., y + 32., 114., 26., "", false);
            if c.dates_open {
                for i in 0..self.log_dates().len().min(10) {
                    add(
                        Date(i),
                        x + 30.,
                        y + 58. + 22. * i as f32,
                        114.,
                        22.,
                        "",
                        false,
                    );
                }
            }
        }
        if let Some(page) = &c.help {
            let [x, y] = self.help_origin();
            add(HelpWindow, x, y, 716., 460., "GuideHelpBk", false);
            add(
                HelpMore,
                x + 636.,
                y + 60.,
                64.,
                22.,
                "GuideHelpMore",
                false,
            );
            for (id, top, height) in page.links() {
                add(Help(id), x + 12., y + 83. + top, 671., height, "", false);
            }
            add(HelpClose, x + 696., y + 9., 15., 15., "GuideClose", false);
            add(HelpTrack, x + 683., y + 83., 18., 365., "", false);
        }
        controls
    }
}
