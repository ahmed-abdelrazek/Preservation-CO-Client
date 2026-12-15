use super::*;
impl View {
    pub(super) fn load_control_art(assets: &mut Assets) -> Result<HashMap<String, Vec<RgbaImage>>> {
        let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let mut art = HashMap::new();
        for social in sandbox_net::social::Social::ALL {
            let key = format!("ButtonA{}", social.id());
            let section = catalog
                .section(&key)
                .ok_or("Missing native action button")?;
            let frames = (0..2)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing action button frame")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            art.insert(key, frames);
        }
        for name in [
            "Button200",
            "Button201",
            "Button202",
            "Button490",
            "EmoneyShopON",
            "btn-dssy",
            "EquipTie_TieLockBtn",
            "Button110",
            "Button444",
            "Button203",
            "Button204",
            "Button90",
            "Button91",
            "Button92",
            "Button0",
            "Button7",
            "Button150",
            "Button151",
            "Dialog32",
            "Dialog9",
            "Button321",
            "Button180",
            "Button181",
            "Dialog11",
            "Dialog58",
            "VipInfoBG",
            "VipInfo1",
            "VipInfo2",
            "VipNO02",
            "VipNO05",
            "VipNO10",
            "VipNOMax",
            "ExeConfirm",
            "ExeCancel",
            "Dialog12",
            "Dialog16",
            "Dialog18",
            "Dialog15",
            "Dialog60",
            "Dialog22",
            "Dialog4",
            "Dialog5",
            "Dialog6",
            "Dialog7",
            "Dialog10",
            "Dialog31",
            "Dialog26",
            "Dialog55",
            "Dialog54",
            "Dialog51",
            "Image510",
            "Image511",
            "Button260",
            "Button540",
            "Button541",
            "Button542",
            "Button555",
            "Button3",
            "Button4",
            "Button5",
            "Button9",
            "Button40",
            "Button41",
            "Button42",
            "Button43",
            "Button44",
            "Button45",
            "Button46",
            "Button47",
            "Button48",
            "Button49",
            "Button54",
            "Button50",
            "Button51",
            "Button52",
            "Button53",
            "Button55",
            "Button58",
            "Button59",
            "ad_channel",
            "Button57",
            "Button510",
            "Button511",
            "Button512",
            "Button513",
            "Button514",
            "Button410",
            "Button412",
            "Button411",
            "Button71",
            "Button70",
            "Button72",
            "Button100",
            "Button101",
            "Button102",
            "Button103",
            "Button104",
            "Button105",
            "Button107",
            "Button108",
            "Check40",
            "Check43",
            "Check46",
            "Check61",
            "Check62",
            "Check63",
            "Check64",
            "Check65",
            "Check100",
            "Check101",
            "Progress40",
            "Progress41",
            "Progress42",
            "Progress46",
            "Progress47",
            "Progress45",
            "Slider0",
            "Image160",
            "Button120",
            "Button121",
            "EmoneyNavigation",
        ] {
            let s = catalog
                .section(name)
                .ok_or_else(|| format!("Missing HUD section {name}"))?;
            let count = s.first("FrameAmount").unwrap_or("0").parse::<usize>()?;
            if count == 0 || count > 16 {
                return Err("Invalid HUD art frame count".into());
            }
            let images = (0..count)
                .map(|i| assets.image(s.first(&format!("Frame{i}")).ok_or("Missing HUD image")?))
                .collect::<Result<Vec<_>>>()?;
            art.insert(name.to_owned(), images);
        }
        communication::load_art(assets, &catalog, &mut art)?;
        for section in catalog
            .sections()
            .iter()
            .filter(|s| s.name.starts_with("Weapon"))
        {
            let count = section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(16);
            let frames = (0..count)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing proficiency image")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            if !frames.is_empty() {
                art.insert(section.name.clone(), frames);
            }
        }
        let effects = SectionCatalog::parse(&assets.read("ani/effect.ani")?);
        for name in [
            "FireLight",
            "RedLight",
            "BlueLight",
            "RoyalBlueLight",
            "ItemUse",
        ] {
            let section = effects
                .section(name)
                .ok_or("Missing native quality animation")?;
            let count = if name == "ItemUse" { 9 } else { 8 };
            if section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                != Some(count)
            {
                return Err("Unexpected quality animation length".into());
            }
            art.insert(
                name.into(),
                (0..count)
                    .map(|i| {
                        assets.image(
                            section
                                .first(&format!("Frame{i}"))
                                .ok_or("Missing quality frame")?,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        // Optional 2D art used by left-edge chat controls, path finding and nobility icons.
        for name in [
            "ad_query",
            "path_auto",
            "path_title",
            "path_menutitle",
            "path_bottom",
            "path_target",
        ] {
            if let Some(section) = catalog.section(name)
                && let Ok(count) = section.first("FrameAmount").unwrap_or("0").parse::<usize>()
                && count > 0
                && let Ok(frames) = (0..count.min(16))
                    .map(|i| {
                        assets.image(
                            section
                                .first(&format!("Frame{i}"))
                                .ok_or("Missing HUD image")?,
                        )
                    })
                    .collect::<Result<Vec<_>>>()
            {
                art.insert(name.to_owned(), frames);
            }
        }
        // Extra-time blocks of the active XP status (Common.Ani XpBlock: green, blue, red).
        let faces = SectionCatalog::parse(&assets.read("ani/EmotionIco.ani")?);
        for id in 0..62 {
            let key = format!("ICON{id}");
            if let Some(section) = faces.section(&key) {
                let count = section
                    .first("FrameAmount")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0);
                let frames = (0..count.min(32))
                    .filter_map(|i| {
                        let frame = assets.image(section.first(&format!("Frame{i}"))?).ok()?;
                        Some(
                            image::imageops::crop_imm(
                                &frame,
                                0,
                                0,
                                20.min(frame.width()),
                                20.min(frame.height()),
                            )
                            .to_image(),
                        )
                    })
                    .collect::<Vec<_>>();
                if !frames.is_empty() {
                    art.insert(key, frames);
                }
            }
        }
        let common = SectionCatalog::parse(&assets.read("ani/Common.Ani")?);
        if let Some(section) = common.section("XpBlock")
            && section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                == Some(3)
        {
            let frames = (0..3)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing XP block frame")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            art.insert("XpBlock".into(), frames);
        }
        for name in [
            "KnightIcon_pm",
            "KnightIcon_xj",
            "KnightIcon_zj",
            "KnightIcon_bj",
            "KnightIcon_hj",
            "KnightIcon_gj",
            "KnightIcon_w",
            "KnightIcon_vw",
        ] {
            if let Some(section) = effects.section(name)
                && let Some(path) = section.first("Frame0")
                && let Ok(image) = assets.image(path)
            {
                art.insert(name.to_owned(), vec![image]);
            }
        }
        Ok(art)
    }
}
