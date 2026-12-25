use super::*;
impl View {
    #[cfg(any(test, feature = "dev-checks"))]
    pub(in super::super) fn draw_communication(&self, image: &mut RgbaImage) {
        self.draw_communication_controls(image, self.communication_controls());
    }
    pub(in super::super) fn draw_communication_controls(
        &self,
        image: &mut RgbaImage,
        buttons: Vec<Button>,
    ) {
        let ui = &self.social_ui;
        let c = &ui.comm;
        if buttons.is_empty() {
            return;
        }
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let label = |image: &mut RgbaImage, text: &str, x: f32, y: f32, color| {
            self.chat_line(image, &font, text, [x, y], color);
        };
        let panel = |image: &mut RgbaImage, r| {
            social_panels::draw_panel_box(image, r, [174, 148, 102, 255], [27, 51, 64, 255]);
        };
        for button in buttons {
            let r = button.rect;
            let [x, y, _, _] = r;
            let a = button.action;
            let down = self.pressed == Some(Action::Communication(a));
            let frame = if button.selected && matches!(a, Category(_)) {
                2
            } else if a == Conceal && c.strip.conceal_flashing() {
                usize::from(c.strip.unread_flash() % 2 == 1 || down)
            } else {
                usize::from(button.selected || down)
            };
            if matches!(button.art, "Image37" | "Dialog36") {
                self.art(image, "Dialog36", 0, x as i64 - 2, y as i64 - 16);
                self.art(
                    image,
                    if button.art == "Image37" {
                        "Image37"
                    } else {
                        "Image36"
                    },
                    0,
                    x as i64 + 90,
                    y as i64 + 6,
                );
            } else if !button.art.is_empty() {
                self.art(image, button.art, frame, x as i64, y as i64);
            }
            match a {
                Background | Window => match button.art {
                    "ad_MainBG" => {
                        self.art(
                            image,
                            ["Pic_notissue", "Pic_mynotissue", "Pic_issue", "Pic_myissue"][c.tab],
                            0,
                            x as i64 + 100,
                            y as i64 + 10,
                        );
                        let rows = self.broadcast_rows();
                        if rows.is_empty() {
                            label(
                                image,
                                "You can speak to all players in Conquer",
                                x + 40.,
                                y + 180.,
                                WHITE,
                            );
                            label(
                                image,
                                "via the Broadcast channel!",
                                x + 40.,
                                y + 194.,
                                WHITE,
                            );
                        }
                        for (i, (name, text)) in rows.iter().enumerate() {
                            let top = y + 32. + 36. * i as f32;
                            let queued = self.pending_broadcasts().nth(i);
                            let rank = queued.map_or(i + c.offset + 1, |r| r.position as usize + 1);
                            label(image, &rank.to_string(), x + 30., top, GOLD);
                            if let Some(r) = queued
                                && r.points > 0
                            {
                                label(image, &r.points.to_string(), x + 286., top, GOLD);
                            }
                            label(image, name, x + 54., top, [255, 255, 0]);
                            label(
                                image,
                                &text.chars().take(41).collect::<String>(),
                                x + 30.,
                                top + 19.,
                                WHITE,
                            );
                        }
                    }
                    "Dialog37" => {
                        self.art(
                            image,
                            if c.editing {
                                "Image372"
                            } else if c.reading.is_some() {
                                "Image373"
                            } else {
                                "Image371"
                            },
                            0,
                            x as i64 + 250,
                            y as i64 + 13,
                        );
                        if c.editing || c.reading.is_some() {
                            fill_rect(image, [x + 47., y + 50., 546., 163.], [10, 18, 25, 205]);
                        }
                        if let Some(after) = c.reading {
                            let body = self
                                .status
                                .as_ref()
                                .and_then(|s| s.social.board_body.as_ref())
                                .filter(|m| {
                                    m.id > after
                                        && m.channel == 2201 + c.category as u16
                                        && Some(&m.sender) == c.selected.as_ref()
                                })
                                .map_or("Waiting for the message...", |m| m.text.as_str());
                            for (i, line) in
                                self.chat_wrap(&font, body, 530.).iter().take(8).enumerate()
                            {
                                label(image, line, x + 49., y + 53. + i as f32 * 18., WHITE);
                            }
                        }
                    }
                    "CSBottomBG" => {
                        if let (Some(peer), Some(s)) = (&c.peer, &self.status) {
                            label(image, &format!("{peer}:"), x + 100., y + 16., WHITE);
                            let friend = s.social.friends.values().find(|f| f.name == *peer);
                            let info = friend.and_then(|f| s.social.info_cache.get(&f.identity));
                            self.draw_private_portrait(
                                image,
                                self.peer_look(peer),
                                x as i64 + 361,
                                y as i64 + 73,
                            );
                            self.draw_private_portrait(
                                image,
                                s.character.lookface,
                                x as i64 + 361,
                                y as i64 + 213,
                            );
                            self.art(image, "CSChatgrade", 0, x as i64 + 161, y as i64 + 194);
                            self.art(
                                image,
                                "CSChatBeffectiveness",
                                0,
                                x as i64 + 346,
                                y as i64 + 152,
                            );
                            if let Some(p) =
                                s.social.whisper_profiles.get(&peer.to_ascii_lowercase())
                            {
                                if !p.guild.is_empty() {
                                    label(
                                        image,
                                        &format!("Guild:{}", p.guild),
                                        x + 20.,
                                        y + 48.,
                                        WHITE,
                                    );
                                }
                                label(image, &p.level.to_string(), x + 198., y + 192., WHITE);
                                label(
                                    image,
                                    &p.battle_power.to_string(),
                                    x + 370.,
                                    y + 168.,
                                    WHITE,
                                );
                                if let Some(rank) = match p.rank {
                                    1 => Some("Guard"),
                                    3 => Some("Nobility"),
                                    5 => Some("Uncle"),
                                    7 => Some("Marquis"),
                                    9 => Some("Father"),
                                    12 => Some(if p.gender == 1 { "Infante" } else { "Infanta" }),
                                    _ => None,
                                } {
                                    self.art(
                                        image,
                                        &format!("nob_{rank}JPG"),
                                        0,
                                        x as i64 + 360,
                                        y as i64 + 27,
                                    );
                                    self.art(
                                        image,
                                        &format!("nob_{rank}FontJPG"),
                                        0,
                                        x as i64 + 392,
                                        y as i64 + 40,
                                    );
                                }
                            } else if let Some(f) = info {
                                label(image, &f.level.to_string(), x + 198., y + 192., WHITE);
                            }
                            if let Some(t) = s
                                .whispers
                                .iter()
                                .find(|t| t.peer.eq_ignore_ascii_case(peer))
                            {
                                let mut area = RgbaImage::new(317, 105);
                                let mut lines = Vec::new();
                                for m in t.messages.iter().rev().take(4) {
                                    let mut content = self.chat_wrap(&font, &m.text, 302.);
                                    content.reverse();
                                    for line in content {
                                        lines.push((line, 12., [255, 255, 100]));
                                    }
                                    lines.push((format!("{}:", m.sender), 0., [192, 255, 192]));
                                    if lines.len() >= 6 {
                                        break;
                                    }
                                }
                                for (i, (line, left, color)) in
                                    lines.into_iter().take(6).rev().enumerate()
                                {
                                    label(&mut area, &line, left, 17. * i as f32, color);
                                }
                                image::imageops::overlay(
                                    image,
                                    &area,
                                    x as i64 + 21,
                                    y as i64 + 78,
                                );
                            }
                        }
                    }
                    "CSEmotionBG" => label(
                        image,
                        &format!("{}/3", c.faces.unwrap_or(0) + 1),
                        x + 35.,
                        y + 88.,
                        WHITE,
                    ),
                    "LogBk" => {
                        let mut area = RgbaImage::new(522, 210);
                        let mut top = 0.;
                        for (_, time, ch, name, to, msg) in self.log_rows().skip(c.scroll).take(10)
                        {
                            let line = format!(
                                "[{}]{} speaks to {}: {} [{}]",
                                chat_channel_label(*ch),
                                name,
                                to,
                                msg,
                                time
                            );
                            for part in self.chat_wrap(&font, &line, 380.) {
                                crate::labels::write_sized(
                                    &mut area,
                                    &self.font,
                                    &part,
                                    [0., top],
                                    16.,
                                    WHITE,
                                );
                                top += 20.;
                            }
                            top += 20.;
                            if top >= 210. {
                                break;
                            }
                        }
                        image::imageops::overlay(image, &area, x as i64 + 20, y as i64 + 88);
                    }
                    _ => {}
                },
                Settings | BroadcastClose | BoardClose | Filter | Minimize | End | Send | Block
                | Add | Unblock | Details | Refresh | Watch | Remove | Cancel | Emotes
                | Turn(_) | Toggle(_) | FriendsOnly | Category(_) | Tab(_) => {}
                HelpWindow => self.draw_help(image, x as i64, y as i64),
                Help(_) if button.art.is_empty() && r[2] < 100. => label(image, "?", x, y, GOLD),
                Palette(i) | Color(i) => {
                    let color = if matches!(a, Palette(_)) {
                        COLORS[c.colors[i].unwrap_or(usize::from(i != 0))]
                    } else {
                        COLORS[i]
                    };
                    fill_rect(image, r, [color[0], color[1], color[2], 255]);
                    border_rgba(image, r, image::Rgba([12, 23, 32, 255]));
                }
                Record => {
                    fill_rect(image, [x, y, 16., 16.], [255; 4]);
                    if c.recording {
                        label(image, "x", x + 4., y, [0; 3]);
                    }
                }
                History if button.art.is_empty() => {
                    panel(image, r);
                    label(image, "X", x + 4., y, WHITE);
                }
                Dates | Date(_) => {
                    panel(image, r);
                    let date = match a {
                        Date(i) => self.log_dates().get(i).copied(),
                        _ => c
                            .date
                            .as_deref()
                            .or_else(|| c.log.last().map(|r| r.0.as_str())),
                    };
                    let today = self
                        .clock
                        .calendar(std::time::Instant::now())
                        .map(|d| format!("{}-{:02}-{:02}", d.year, d.month, d.day));
                    label(
                        image,
                        date.or(today.as_deref()).unwrap_or("Session"),
                        x + 3.,
                        y + 4.,
                        WHITE,
                    );
                    if a == Dates {
                        label(image, "v", x + 99., y + 4., WHITE);
                    }
                }
                Scroll(next) => {
                    fill_rect(image, r, [220, 227, 231, 255]);
                    label(
                        image,
                        if next { "v" } else { "^" },
                        x + 5.,
                        y + if next { 87. } else { 0. },
                        [30, 50, 60],
                    );
                }

                Row(i) => {
                    if let Some((name, msg, date)) = self.board_rows().get(i) {
                        if button.selected || inside(self.cursor, r) {
                            social_panels::fill_rect(
                                image,
                                r,
                                if button.selected {
                                    [0, 0, 107, 255]
                                } else {
                                    [44, 78, 103, 255]
                                },
                            );
                        }
                        label(image, name, x + 2., y, GOLD);
                        if let Some(first) = self.chat_wrap(&font, msg, 358.).first() {
                            label(image, first, x + 106., y, WHITE);
                        }
                        label(image, date, x + 471., y, GOLD);
                    }
                }
                Compose if c.editing => {
                    let lines = self.chat_wrap(&font, &c.draft, 530.);
                    let count = lines.len().max(1);
                    for (j, line) in lines.iter().take(count - 1).enumerate() {
                        label(image, line, x, y + 4. + 18. * j as f32, WHITE);
                    }
                    self.draw_field(
                        image,
                        Field::Board,
                        lines.last().map_or("", String::as_str),
                        [x, y + 18. * (count - 1) as f32, r[2], 20.],
                        &font,
                    );
                }
                Input => self.draw_field(image, Field::Whisper, &ui.whisper_input, r, &font),
                Emote(id) => self.draw_face(image, id, x, y),
                BlockName => {
                    self.art(image, "Image37", 1, x as i64 - 70, y as i64);

                    self.draw_field(
                        image,
                        Field::Blacklist,
                        &ui.blacklist_input,
                        [x + 2., y - 1., r[2] - 4., r[3]],
                        &font,
                    );
                }
                BlackRow(i) => {
                    if let Some(name) = self.status.as_ref().and_then(|s| s.blacklist.get(i)) {
                        label(image, name, x, y, WHITE)
                    }
                }
                Peer(id) | ListPeer(id) => self.draw_avatar(image, id, r, matches!(a, ListPeer(_))),
                _ => {}
            }
            if (button.selected && matches!(a, LogFilter(_) | Row(_)))
                || down
                    && !matches!(
                        a,
                        Background | Window | List | HelpWindow | HelpTrack | Conceal | More
                    )
            {
                border_rgba(image, r, image::Rgba([245, 208, 120, 255]));
            }
        }
    }
}
