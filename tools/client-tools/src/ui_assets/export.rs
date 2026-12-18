use super::*;
pub fn run(args: &[OsString]) -> Result<()> {
    if !(1..=2).contains(&args.len()) {
        return Err(
            "prepare-ui-assets <repo> [--frame-folders|--finish-effects|--finish-intro|--seal-frames]".into(),
        );
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let installation = root.join("assets/5065");
    let output = root.join("assets/ui/5065");
    if let Some(flag) = args.get(1) {
        if flag == "--finish-intro" {
            return finish_intro(&output, &installation);
        }
        if flag == "--finish-effects" {
            return finish_effects(&output, &installation);
        }
        let catalog = sandbox_data::servers::ServerCatalog::parse(&fs::read(
            installation.join("Server.dat"),
        )?)?;
        if flag == "--frame-folders" {
            let mut folders = std::collections::BTreeSet::new();
            for group in catalog.groups {
                for server in group.servers {
                    if let Some((folder, _)) = server.picture.rsplit_once('/') {
                        folders.insert(folder.to_owned());
                    }
                }
            }
            for folder in folders {
                println!("{folder}");
            }
            return Ok(());
        }
        if flag == "--seal-frames" {
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&fs::read(output.join("manifest.json"))?)?;
            let mut input = crate::assets::Assets::open(&installation)?;
            let frame_root = output.join("movie-frames");
            let mut queue = vec![frame_root];
            let mut count = 0;
            while let Some(directory) = queue.pop() {
                if !directory
                    .canonicalize()?
                    .starts_with(output.canonicalize()?)
                {
                    return Err("UI frame path escapes cache".into());
                }
                for entry in fs::read_dir(directory)? {
                    let entry = entry?;
                    if entry.file_type()?.is_symlink() {
                        return Err("Unexpected UI frame symlink".into());
                    }
                    if entry.file_type()?.is_dir() {
                        queue.push(entry.path());
                        continue;
                    }
                    if entry.path().extension().is_none_or(|e| e != "png") {
                        continue;
                    }
                    if entry.metadata()?.len() > 16 * 1024 * 1024 {
                        return Err("UI frame exceeds size bound".into());
                    }
                    count += 1;
                    if count > 1024 {
                        return Err("Too many UI frames".into());
                    }
                    let relative = entry
                        .path()
                        .strip_prefix(&output)?
                        .to_str()
                        .ok_or("Invalid UI frame name")?
                        .replace('\\', "/");
                    let source = relative
                        .strip_prefix("movie-frames/")
                        .and_then(|s| s.strip_suffix("/1.png"))
                        .ok_or("Unexpected UI frame layout")?;
                    let source = format!("data/main/flash/{source}");
                    manifest["sources"][&source] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(input.read(&source)?)
                    ));
                    manifest["files"][&relative] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(fs::read(entry.path())?)
                    ));
                }
            }
            manifest["sources"]["Server.dat"] = json!(sandbox_net::crypto::digest_hex(
                Sha256::digest(fs::read(installation.join("Server.dat"))?)
            ));
            manifest["staticFrameRenderer"] = json!(
                "JPEXS 26.6.0; selected original button and timeline frames; ActionScript not executed"
            );
            for id in [287, 302, 335, 348] {
                for frame in 1..=3 {
                    let relative = format!("components/DefineSprite_{id}/{frame}.png");
                    let bytes = fs::read(output.join(&relative))?;
                    if bytes.len() > 16 * 1024 * 1024 {
                        return Err("Body component exceeds bound".into());
                    }
                    manifest["files"][&relative] =
                        json!(sandbox_net::crypto::digest_hex(Sha256::digest(bytes)));
                }
            }
            manifest["sources"]["data/main/role.dat"] = json!(sandbox_net::crypto::digest_hex(
                Sha256::digest(input.read("data/main/role.dat")?)
            ));
            for (id, count) in [(68, 13), (111, 22)] {
                for frame in 1..=count {
                    let name = format!("effects/DefineSprite_{id}/{frame}.png");
                    manifest["files"][&name] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(fs::read(output.join(&name))?)
                    ));
                }
            }
            for (folder, id, count, source) in [
                ("server-effects", 84, 34, "data/main/start.dat"),
                ("server-effects", 179, 47, "data/main/start.dat"),
                ("region-effects", 51, 28, "data/main/flash/rsDragon.swf"),
                ("group-fire", 60, 25, "data/main/flash/Group1.swf"),
            ] {
                manifest["sources"][source] = json!(sandbox_net::crypto::digest_hex(
                    Sha256::digest(input.read(source)?)
                ));
                for frame in 1..=count {
                    let name = format!("{folder}/DefineSprite_{id}/{frame}.png");
                    manifest["files"][&name] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(fs::read(output.join(&name))?)
                    ));
                }
            }
            for id in [274, 284, 300, 306, 311, 336, 343, 350] {
                for state in ["1_up", "2_over", "3_down"] {
                    let name = format!("login-buttons/DefineButton2_{id}/{state}.png");
                    manifest["files"][&name] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(fs::read(output.join(&name))?)
                    ));
                }
            }
            for frame in 0..98 {
                let name = format!("loading/{frame}.png");
                manifest["files"][&name] = json!(sandbox_net::crypto::digest_hex(Sha256::digest(
                    fs::read(output.join(&name))?
                )));
            }
            for (folder, count) in [
                ("portrait-border", 13),
                ("login-birds/DefineSprite_21", 18),
                ("login-intro", 27),
            ] {
                for frame in 1..=count {
                    let name = format!("{folder}/{frame}.png");
                    manifest["files"][&name] = json!(sandbox_net::crypto::digest_hex(
                        Sha256::digest(fs::read(output.join(&name))?)
                    ));
                }
            }
            manifest["files"]["dialog-panel.png"] = json!(sandbox_net::crypto::digest_hex(
                Sha256::digest(fs::read(output.join("dialog-panel.png"))?)
            ));
            manifest["files"]["logo-native.png"] = json!(sandbox_net::crypto::digest_hex(
                Sha256::digest(fs::read(output.join("logo-native.png"))?)
            ));
            fs::write(
                output.join("manifest.json"),
                serde_json::to_vec_pretty(&manifest)?,
            )?;
            println!("Verified provenance for {count} static UI movie frames");
            return Ok(());
        }
        return Err("Unknown UI artwork operation".into());
    }
    fs::create_dir_all(&output)?;
    if !output
        .canonicalize()?
        .starts_with(root.join("assets").canonicalize()?)
    {
        return Err("UI asset cache escapes assets directory".into());
    }
    let mut sources = BTreeMap::new();
    let mut labels = BTreeMap::new();
    let mut files = BTreeMap::new();
    let mut input = crate::assets::Assets::open(&installation)?;
    let mut export =
        |source: &str, id: Option<u16>, name: &str, required: bool| -> Result<Option<String>> {
            let bytes = input.read(source)?;
            if bytes.len() > 32 * 1024 * 1024 {
                return Err("UI source exceeds size bound".into());
            }
            sources.insert(
                source.to_owned(),
                sandbox_net::crypto::digest_hex(Sha256::digest(&bytes)),
            );
            let (image, label) = extract(&bytes, id).map_err(|error| {
                format!("UI bitmap extraction failed for {source} id {id:?}: {error}")
            })?;
            if let Some(image) = image {
                let mut encoded = Cursor::new(Vec::new());
                image.write_to(&mut encoded, image::ImageFormat::Png)?;
                let data = encoded.into_inner();
                if let Some(parent) = output.join(name).parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(output.join(name), &data)?;
                files.insert(
                    name.to_owned(),
                    sandbox_net::crypto::digest_hex(Sha256::digest(&data)),
                );
            } else if required {
                return Err(format!("Required UI bitmap missing in {source}").into());
            }
            Ok(label)
        };
    for (source, id, name) in [
        ("data/main/start.dat", Some(10), "background.png"),
        ("data/main/flash/loginFlash.swf", Some(5), "header.png"),
        ("data/main/flash/loginFlash.swf", Some(9), "footer.png"),
        ("data/main/flash/loginFlash.swf", Some(8), "dragon.png"),
        ("data/main/flash/loginFlash.swf", Some(4), "account.png"),
        ("data/main/flash/logo.swf", None, "logo.png"),
    ] {
        export(source, id, name, name != "logo.png")?;
    }
    let catalog =
        sandbox_data::servers::ServerCatalog::parse(&fs::read(installation.join("Server.dat"))?)?;
    for id in [23, 32, 39, 182, 209, 212, 312, 314, 319, 321, 328] {
        export(
            "data/main/start.dat",
            Some(id),
            &format!("login/{id}.png"),
            true,
        )?;
    }
    for (g, group) in catalog.groups.iter().enumerate() {
        let name = format!("group-{g}.png");
        if let Some(label) = export(
            &format!("data/main/flash/{}", group.movie),
            None,
            &name,
            false,
        )? {
            labels.insert(group.movie.clone(), label);
        }
        for (s, server) in group.servers.iter().enumerate() {
            if !server.picture.is_empty() {
                export(
                    &format!("data/main/flash/{}", server.picture),
                    None,
                    &format!("server-{g}-{s}.png"),
                    false,
                )?;
            }
        }
    }
    for i in 1..=8 {
        export(
            &format!("data/main/flash/character{i}.swf"),
            None,
            &format!("character-{i}.png"),
            false,
        )?;
        for id in [1, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23] {
            export(
                &format!("data/main/flash/character{i}.swf"),
                Some(id),
                &format!("cards/{i}-{id}.png"),
                true,
            )?;
        }
    }
    // Bitmap IDs refer to the frozen role.dat inspected alongside the owner's recording.
    for id in [
        3, 6, 8, 13, 15, 24, 26, 28, 30, 32, 34, 36, 38, 44, 51, 119, 120, 122, 123, 130, 132, 134,
        137, 138, 140, 144, 153, 156, 158, 160, 162, 164, 166, 168, 170, 172, 174, 176, 178, 180,
        182, 184, 186, 188, 190, 192, 194, 196, 198, 200, 202, 212, 214, 220, 222, 261, 263, 303,
        305, 310, 312, 352, 354,
    ] {
        export(
            "data/main/role.dat",
            Some(id),
            &format!("role/{id}.png"),
            true,
        )?;
    }
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(
            &json!({"schema":1,"sources":sources,"files":files,"groupLabels":labels,"actionScriptExecuted":false}),
        )?,
    )?;
    println!(
        "Extracted {} static UI images into {}; no Flash runtime or scripts executed",
        files.len(),
        output.display()
    );
    Ok(())
}

pub(super) fn finish_intro(output: &Path, installation: &Path) -> Result<()> {
    let mut input = crate::assets::Assets::open(installation)?;
    let source = input.read("data/main/flash/loginFlash.swf")?;
    let bitmap = |id| -> Result<RgbaImage> {
        extract(&source, Some(id))?
            .0
            .ok_or("Missing original intro bitmap".into())
    };
    let bottom = bitmap(5)?;
    let account = bitmap(4)?;
    let top = bitmap(9)?;
    let dragon = bitmap(8)?;
    fs::create_dir_all(output.join("login-intro"))?;
    for frame in 1..=27 {
        let mut image = RgbaImage::from_pixel(1024, 768, Rgba([0, 0, 0, 255]));
        if frame <= 24 {
            let path = output.join(format!("intro-movie/{frame}.png"));
            if fs::metadata(&path)?.len() > 16 * 1024 * 1024 {
                return Err("Intro movie image exceeds limit".into());
            }
            let movie = encoded_image(&fs::read(path)?)?;
            if movie.dimensions() != (1024, 768) {
                return Err("Unexpected original intro video size".into());
            }
            // Original sprite 11 depth 1 matrix: twips (9,-691).
            image::imageops::overlay(&mut image, &movie, 0, -35);
        } else {
            // Native shape 6/10 matrices at frames 25,26,27, in pixels.
            let (bottom_y, top_y) = match frame {
                25 => (504.45_f32, 282.4_f32),
                26 => (611.75, 161.9),
                _ => (690., 84.),
            };
            image::imageops::overlay(&mut image, &bottom, 0, (bottom_y - 62.).round() as i64);
            image::imageops::overlay(&mut image, &account, 251, (bottom_y - 84.).round() as i64);
            let black_mask = |image: &mut RgbaImage, center: f32, scale: f32| {
                for y in 0..image.height() {
                    if (y as f32) >= center - 155. * scale && (y as f32) < center + 155. * scale {
                        for x in 0..image.width() {
                            image.put_pixel(x, y, Rgba([0, 0, 0, 255]));
                        }
                    }
                }
            };
            if frame == 25 {
                black_mask(&mut image, 717.55, 1.1882935);
            } else if frame == 26 {
                black_mask(&mut image, 784.1, 0.7100525);
            }
            image::imageops::overlay(&mut image, &top, 0, (top_y - 84.).round() as i64);
            image::imageops::overlay(&mut image, &dragon, 258, (top_y - 56.).round() as i64);
            if frame == 25 {
                black_mask(&mut image, 23., 1.2930908);
            } else if frame == 26 {
                black_mask(&mut image, -123., 1.3798981);
            }
        }
        image.save(output.join(format!("login-intro/{frame}.png")))?;
    }
    fs::write(
        output.join("login-intro/provenance.json"),
        serde_json::to_vec_pretty(
            &json!({"source":"data/main/flash/loginFlash.swf","sha256":sandbox_net::crypto::digest_hex(Sha256::digest(&source)),"sprite":11,"fps":30,"frames":27,"videoFrames":24,"actionScriptExecuted":false,"handoffMatrices":"native frames 25-27; opaque masks at depths 3/6"}),
        )?,
    )?;
    println!("Prepared 27 original login intro frames at 30 Hz");
    Ok(())
}

pub(super) fn finish_effects(output: &Path, installation: &Path) -> Result<()> {
    let mut input = crate::assets::Assets::open(installation)?;
    let (panel, _) = extract(&input.read("data/main/start.dat")?, Some(265))?;
    panel
        .ok_or("Original dialog panel missing")?
        .save(output.join("dialog-panel.png"))?;
    let mut bounds = [u32::MAX, u32::MAX, 0, 0];
    let mut borders = Vec::new();
    for frame in 1..=13 {
        let image = read_png(&output.join(format!("effects/DefineSprite_68/{frame}.png")))?;
        for (x, y, p) in image.enumerate_pixels() {
            if p[3] != 0 {
                bounds[0] = bounds[0].min(x);
                bounds[1] = bounds[1].min(y);
                bounds[2] = bounds[2].max(x);
                bounds[3] = bounds[3].max(y);
            }
        }
        borders.push(image);
    }
    if bounds[0] > bounds[2] || bounds[1] > bounds[3] {
        return Err("Empty portrait border".into());
    }
    fs::create_dir_all(output.join("portrait-border"))?;
    for (index, image) in borders.iter().enumerate() {
        image::imageops::crop_imm(
            image,
            bounds[0],
            bounds[1],
            bounds[2] - bounds[0] + 1,
            bounds[3] - bounds[1] + 1,
        )
        .to_image()
        .save(output.join(format!("portrait-border/{}.png", index + 1)))?;
    }
    fn read_png(path: &Path) -> Result<RgbaImage> {
        let length = fs::metadata(path)?.len();
        if length > 16 * 1024 * 1024 {
            return Err("Effect image exceeds bound".into());
        }
        encoded_image(&fs::read(path)?)
    }
    let folder = output.join("effects/DefineSprite_150");
    let calibration = read_png(&folder.join("41.png"))?;
    let gold = |p: &Rgba<u8>| p[0] > 80 && p[1] > 50 && p[2] < 90 && p[3] > 64;
    let row = (0..calibration.height())
        .find(|y| {
            (0..calibration.width())
                .filter(|x| gold(calibration.get_pixel(*x, *y)))
                .count()
                > 500
        })
        .ok_or("Loading frame lacks authored gold bar")?;
    let x = (0..calibration.width())
        .find(|x| gold(calibration.get_pixel(*x, row)))
        .ok_or("Loading bar lacks left edge")?;
    let y = row
        .checked_sub(83)
        .ok_or("Loading bar registration invalid")?;
    if x + 1024 > calibration.width() || y + 192 > calibration.height() {
        return Err("Loading frame crop escapes bounds".into());
    }
    fs::create_dir_all(output.join("loading"))?;
    for (index, frame) in (1..=292).step_by(3).enumerate() {
        let image = read_png(&folder.join(format!("{frame}.png")))?;
        if image.dimensions() != calibration.dimensions() {
            return Err("Loading frame dimensions changed".into());
        }
        let image = image::imageops::crop_imm(&image, x, y, 1024, 192).to_image();
        image.save(output.join(format!("loading/{index}.png")))?;
    }
    fs::write(
        output.join("loading/registration.json"),
        serde_json::to_vec_pretty(
            &json!({"source":"data/main/role.dat","sprite":150,"x":x,"y":y,"goldRow":row,"anchorY":286,"count":98,"timelineFrames":292,"actionScriptExecuted":false}),
        )?,
    )?;
    println!("Prepared 98 original loading timeline frames; registration {x},{y}");
    Ok(())
}
