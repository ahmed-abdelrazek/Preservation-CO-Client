use super::*;
impl View {
    pub fn load(assets: &mut Assets, prefs_path: PathBuf) -> Result<Self> {
        let status_tips = Arc::new(
            assets
                .read("ini/StatusTips.ini")
                .map(|bytes| sandbox_data::status_tips::StatusTips::parse(&bytes))
                .unwrap_or_default(),
        );
        let status_effects = Arc::new(sandbox_data::status_effect::Catalog::parse(
            &assets.read("ini/statuseffect.ini")?,
        )?);
        let mut art = Self::load_control_art(assets)?;
        let map_destinations = assets
            .read("ini/MapDestination.dat")
            .ok()
            .and_then(|bytes| sandbox_data::map_destination::Catalog::parse(&bytes).ok())
            .unwrap_or_default();
        let mut preferences = if prefs_path.exists() {
            if std::fs::metadata(&prefs_path)?.len() > 4096 {
                return Err("Settings file exceeds limit".into());
            }
            let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&prefs_path)?)?;
            Preferences {
                frames: FrameSettings::load(&value),
                bindings: serde_json::from_value(value["bindings"].clone()).unwrap_or(*b"ICEOR"),
                music: value["music"].as_f64().unwrap_or(1.0) as f32,
                music_enabled: value["music_enabled"].as_bool().unwrap_or(true),
                sound: value["sound"].as_f64().unwrap_or(1.0) as f32,
                full_shadow: value["full_shadow"].as_bool().unwrap_or(false),
                show_names: value["show_names"].as_bool().unwrap_or(true),
                counter: value["counter"].as_bool().unwrap_or(true),
            }
        } else {
            Preferences::default()
        };
        preferences.validate();
        let names = assets.read("ini/ProfessionalName.ini")?;
        let professions = std::str::from_utf8(&names)?
            .lines()
            .filter_map(|line| {
                let (id, name) = line.split_once(',')?;
                Some((id.trim().parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let magic = Arc::new(sandbox_data::magic::Catalog::parse(
            &assets.read("ini/MagicType.dat")?,
        )?);
        // A missing or damaged table only means every kill uses the native 200 ms fallback.
        let action_delay = Arc::new(
            assets
                .read("ini/ActionDelay.ini")
                .ok()
                .and_then(|bytes| sandbox_data::action_delay::Table::parse(&bytes).ok())
                .unwrap_or_default(),
        );
        let weapon_effects = Arc::new(sandbox_data::weapon_effect::Catalog::parse(
            &assets.read("ini/WeaponEffect.ini").unwrap_or_default(),
        ));
        let icons = SectionCatalog::parse(&assets.read("ani/Magic.Ani")?);
        if let Some(path) = icons
            .section("XpSkillType2")
            .and_then(|s| s.first("Frame0"))
        {
            let img = assets.image(path)?;
            art.insert(
                "XpSkillType2".into(),
                vec![
                    image::imageops::crop_imm(
                        &img,
                        0,
                        0,
                        50.min(img.width()),
                        50.min(img.height()),
                    )
                    .to_image(),
                ],
            );
        }
        if let Some(path) = icons.section("Magic0").and_then(|s| s.first("Frame0")) {
            let image = assets.image(path)?;
            art.insert(
                "@skill/default".into(),
                vec![
                    image::imageops::crop_imm(
                        &image,
                        0,
                        0,
                        50.min(image.width()),
                        50.min(image.height()),
                    )
                    .to_image(),
                ],
            );
        }
        for definition in magic.records.values() {
            let key = format!("@skill/{}", definition.identity);
            if art.contains_key(&key) {
                continue;
            }
            let name = format!(
                "{}SkillType{}",
                if definition.category() == 1 {
                    "Xp"
                } else {
                    "Magic"
                },
                definition.identity
            );
            if let Some(section) = icons.section(&name)
                && section.first("FrameAmount").unwrap_or("0") != "0"
                && let Some(path) = section.first("Frame0")
            {
                match assets.image(path) {
                    Ok(image) => {
                        let icon = image::imageops::crop_imm(
                            &image,
                            0,
                            0,
                            50.min(image.width()),
                            50.min(image.height()),
                        )
                        .to_image();
                        let mut disabled = icon.clone();
                        for p in disabled.pixels_mut() {
                            for channel in 0..3 {
                                p[channel] /= 2;
                            }
                        }
                        art.insert(key, vec![icon, disabled]);
                    }
                    Err(error) => {
                        eprintln!("Skill icon {} unavailable: {error}", definition.identity)
                    }
                }
            }
        }
        for (key, section_name) in [
            ("@skill/restore", "XpSkillType3"),
            ("@skill/revive", "XpSkillType0"),
            ("@skill/revive_here", "XpSkillType5"),
        ] {
            if let Some(path) = icons.section(section_name).and_then(|s| s.first("Frame0"))
                && let Ok(image) = assets.image(path)
            {
                let icon = image::imageops::crop_imm(
                    &image,
                    0,
                    0,
                    50.min(image.width()),
                    50.min(image.height()),
                )
                .to_image();
                let mut disabled = icon.clone();
                for p in disabled.pixels_mut() {
                    for channel in 0..3 {
                        p[channel] /= 2;
                    }
                }
                art.insert(key.into(), vec![icon, disabled]);
            }
        }
        // CountB and CountK share a static mesh. Cache the final HUD size.
        let mut digits = |family: &str| {
            std::array::from_fn(|d| {
                let path = format!("c3/effect/{family}/{family}{d}.dds");
                let raw = assets.image(&path).ok()?;
                let opaque = raw.pixels().all(|p| p[3] == 255);
                let keyed = if opaque {
                    RgbaImage::from_fn(raw.width(), raw.height(), |x, y| {
                        let [r, g, b, _] = raw.get_pixel(x, y).0;
                        let lum = f32::from(r.max(g).max(b)) / 255.0;
                        let out_a = (255.0 * lum.powf(0.65)).round().clamp(0.0, 255.0) as u8;
                        image::Rgba([r, g, b, out_a])
                    })
                } else {
                    raw
                };
                Some(image::imageops::resize(
                    &crate::renderer::crop_opaque(&keyed),
                    17,
                    24,
                    image::imageops::FilterType::Lanczos3,
                ))
            })
        };
        let status_digits = digits("CountB");
        // Conquer 0x43f8fe uses CountK, mapped to CountR by 3dtexture.ini.
        let inspection_digits = digits("CountR");
        let fuse_table = assets
            .read("ini/fuse.ini")
            .map(|b| super::crafting::parse_fuse_ini(&b))
            .unwrap_or_default();
        Ok(Self {
            proficiency_names: String::from_utf8_lossy(&assets.read("ini/WeaponSkillName.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().to_owned()))
                })
                .collect(),
            proficiency_exp: String::from_utf8_lossy(&assets.read("ini/WeaponSkillLevelExp.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                })
                .collect(),
            xp_dismissed: false,
            xp_row_logged: None,
            exp_visible: false,
            exp_gain: None,
            skills_open: false,
            skills: Browse {
                category: 2,
                page: 0,
            },
            skills_defaulted: false,
            weapons: Browse::default(),
            tray_pages: [0; 3],
            selected_skill: None,
            selected_proficiency: None,
            viewed_skill: None,
            magic,
            flying_objects: Arc::new(crate::actors::FlyingObjects::parse(
                &assets.read("ini/3DFlyingObj.ini")?,
            )),
            no_jump_forms: no_jump_forms(&assets.read("ini/TransForm.ini")?),
            action_delay,
            weapon_effects,
            hotbar: crate::hotbar::Bar::default(),
            activation: None,
            actions_open: false,
            pk_menu_open: false,
            last_item_click: None,
            experience: sandbox_data::experience::Table::parse(&assets.read("ini/LevExp.dat")?)?,
            portrait_key: String::new(),
            portrait: None,
            drag: None,
            cursor: [-1.0; 2],
            slot_key: String::new(),
            slot_revision: 0,
            slot_frames: Vec::new(),
            gpu_pointer: false,
            refused: Default::default(),
            battle_power: false,
            power_page: None,
            binding_edit: None,
            allocation: None,
            bag: crate::inventory_slots::Slots::default(),
            catalog: crate::item_catalog::Catalog::load(assets)?,
            inventory: false,
            selected_item: None,
            selected_offer: None,
            selected_stored: None,
            bank_amount: String::new(),
            bank_focus: false,
            chat_after: 0,
            chat_lines: 5,
            broadcasts_open: false,
            path_open: false,
            path_category: None,
            current_map: 1002,
            map_destinations,
            running: true,
            minimap_visible: true,
            inspect_mode: false,
            screen_move: false,
            notices: NoticeState::default(),
            shop_page: 0,
            repair: false,
            drop_confirmation: None,
            purchase: None,

            vitals: crate::vitals::Catalog::load(assets)?,
            width: 1024,
            height: 768,
            cp_shop_width: art["Dialog58"][0]
                .enumerate_pixels()
                .filter(|(_, _, p)| p[3] != 0)
                .map(|(x, _, _)| x + 1)
                .max()
                .unwrap_or(272)
                .clamp(272, 754),
            help_pages: help::load(assets, &mut art),
            art,
            gui: SectionCatalog::parse(&assets.read("ini/GUI.ini")?),
            font: crate::labels::font()?,
            number_font: crate::labels::italic_font()?,
            status_digits,
            inspection_digits,
            professions,
            panel: None,
            preferences,
            refresh_hz: None,
            prefs_path,
            status_effects,
            status_tips,
            status_tick: 0,
            status_epoch: std::time::Instant::now(),
            social_ui: Default::default(),
            text_encoding: Default::default(),
            craft_ui: super::crafting::CraftUiState {
                fuse_table,
                ..Default::default()
            },
            clock: Default::default(),
            status: None,
            pressed: None,
            hover: None,
            details: false,
            revision: 1,
            render_cache: RenderCache::default(),
        })
    }
}
fn no_jump_forms(bytes: &[u8]) -> std::collections::HashSet<u32> {
    let catalog = SectionCatalog::parse(bytes);
    catalog
        .sections()
        .iter()
        .filter_map(|s| {
            let id = s.name.parse::<u32>().ok()?;
            (id != 0 && s.first("Jump")?.trim() == "0").then_some(id)
        })
        .collect()
}
impl View {
    pub(crate) fn form_allows_jump(&self) -> bool {
        self.status.as_ref().is_none_or(|s| {
            !self
                .no_jump_forms
                .contains(&sandbox_net::actors::transform_id(s.character.lookface))
        })
    }
}

#[test]
fn jump_permission_comes_from_the_transform_and_not_the_body() {
    let forms = no_jump_forms(b"[207]\nJump=1\nLook=207\n[213]\nJump=0\nLook=207\n[98]\nJump=0\n");
    assert!(forms.contains(&sandbox_net::actors::transform_id(2_130_001_003)));
    assert!(forms.contains(&98));
    assert!(!forms.contains(&207));
    assert!(!forms.contains(&0));
}
