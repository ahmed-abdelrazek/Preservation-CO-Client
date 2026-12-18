use super::*;
impl Renderer {
    pub(crate) fn update_team_markers(&mut self, markers: crate::minimap::Markers) {
        if let Some(minimap) = &mut self.minimap {
            minimap.team = markers;
        }
    }
    pub(super) fn draw_interface(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        overlay: Option<(&image::RgbaImage, u64, [f32; 4])>,
        ground: [f32; 2],
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let Scene {
            map,
            character,
            player,
            ..
        } = scene;
        let camera = self.camera(map, player.position);
        let viewport = self.logical();
        if !self.textures.contains_key("@build") {
            self.upload("@build", crate::labels::build_banner(&self.server_name)?);
        }
        let banner_size = self.textures["@build"].size.map(|v| v / self.scale);
        draws.push(Draw {
            texture: "@build".into(),
            vertices: {
                // Texture pixels are physical: draw 1:1 on whole device pixels.
                let origin = [4.0, 3.0].map(|v: f32| (v * self.scale).round() / self.scale);
                quad(origin, banner_size, viewport)
            },
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        });
        if self.minimap_map != Some(map.id) {
            self.minimap_map = Some(map.id);
            self.minimap = None;
            match crate::minimap::Minimap::load(assets, map.id) {
                Ok(Some(minimap)) => {
                    for (key, image) in &minimap.images {
                        self.upload(key, image);
                    }
                    self.minimap = Some(minimap);
                }
                Ok(None) => {}
                Err(error) => eprintln!("Minimap unavailable: {error}"),
            }
        }
        if self.minimap_visible
            && let Some(minimap) = &self.minimap
        {
            let quads = minimap.quads(map, player.position, camera, viewport);
            let map_rect = quads.first().map(|q| q.rect);
            for item in quads {
                let mut vertices = quad(
                    [item.rect[0], item.rect[1]],
                    [item.rect[2], item.rect[3]],
                    viewport,
                );
                for vertex in &mut vertices {
                    vertex.uv = [
                        item.uv[0] + vertex.uv[0] * item.uv[2],
                        item.uv[1] + vertex.uv[1] * item.uv[3],
                    ];
                }
                draws.push(Draw {
                    texture: item.texture.into(),
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if let Some(rect) = map_rect
                && let Some(region_name) = self
                    .minimap_region
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            {
                let needs_upload = self
                    .minimap_region_cached
                    .as_ref()
                    .is_none_or(|(cached, _)| cached != &region_name)
                    || !self.textures.contains_key("@minimap-region");
                if needs_upload && let Ok(font) = crate::labels::font() {
                    let s = self.scale;
                    let w = (crate::labels::width_at(font.as_ref(), &region_name, 12. * s) + 4. * s)
                        .ceil() as u32;
                    let h = (20.0 * s).ceil() as u32;
                    let mut img = image::RgbaImage::new(w.max(16), h.max(16));
                    crate::labels::write_sized(
                        &mut img,
                        font.as_ref(),
                        &region_name,
                        [1.0 * s, 1.0 * s],
                        12.0 * s,
                        [255, 255, 80],
                    );
                    let logical_size = [img.width() as f32 / s, img.height() as f32 / s];
                    self.upload("@minimap-region", img);
                    self.minimap_region_cached = Some((region_name.clone(), logical_size));
                }
                if let Some((cached, size)) = &self.minimap_region_cached
                    && cached == &region_name
                    && let Some([x, y, w, h]) =
                        crate::minimap::region_rect(rect, *size, banner_size)
                {
                    draws.push(Draw {
                        texture: "@minimap-region".into(),
                        vertices: quad([x, y], [w, h], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
        }
        let mut ui = Vec::new();
        let mut npc_layer = 0;
        if let Some((_, rect)) = self.hud {
            // Beneath the HUD image: open windows (Status, Inventory, Options...)
            // cover status icons, the hero-overhead KO counter, and autorun effects.
            self.draw_status_icons(assets, scene, time, &mut ui);
            if let Some((name, started, looping)) = self.autorun_effect.clone() {
                let anchor = [ground[0], ground[1] - 72.0 - player.height * 0.5];
                self.draw_overlay_effect(assets, &name, started, looping, anchor, &mut ui);
            }
            self.draw_kill_counter(assets, ground, player.height, &mut ui);
            ui.push(Draw {
                texture: "@hud".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
            if let Some((started, anchor)) = self.hud_pigeon {
                self.draw_overlay_effect(assets, "Pigeon", started, false, anchor, &mut ui);
            }
            let mut modal_slots = Vec::new();
            if !self.equipment_slots.is_empty() {
                let started = *self.equipment_started.get_or_insert(time);
                for (i, (slot, count, modal)) in self.equipment_slots.iter().enumerate() {
                    let frame = quality_frame(time - started, *count);
                    let layer = if *modal { &mut modal_slots } else { &mut ui };
                    layer.push(Draw {
                        texture: format!("@equipment-slot/{i}/{frame}"),
                        vertices: quad([slot[0], slot[1]], [slot[2], slot[3]], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
            if let Some(portrait) = self.portrait_rect {
                self.draw_portrait(
                    assets,
                    scene.portrait_character.unwrap_or(character),
                    time,
                    portrait,
                    None,
                    &mut ui,
                )?;
            }
            if let Some((id, rect)) = self.inspected_portrait
                && let Some(actor) = scene.npcs.actors.records.get(&id)
                && actor.spawn.human()
                && let Some(model) = scene.npcs.actors.model(actor)
            {
                self.draw_portrait(assets, model, time, rect, Some(&actor.spawn), &mut ui)?;
            } else {
                self.inspected_fit = None;
            }
            if let Some((frame, r)) = self.hud_item_use {
                ui.push(Draw {
                    texture: format!("@item-use/{frame}"),
                    vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if let Some((frame, blocks)) = &self.hud_xp_blocks {
                for r in blocks {
                    ui.push(Draw {
                        texture: format!("@xp-block/{frame}"),
                        vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
            if let Some((r, index)) = self.hud_xp_bar {
                let mut vertices = quad([r[0], r[1]], [r[2], r[3]], viewport);
                for vertex in &mut vertices {
                    vertex.uv = [(index as f32 + 0.5) / 511., 0.5];
                }
                ui.push(Draw {
                    texture: "@xp-bar".into(),
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            self.draw_xp_fire(assets, scene, &mut ui);
            if let Some((name, started)) = self.region_banner.clone() {
                let anchor = [viewport[0] * 0.5, viewport[1] * 0.48];
                self.draw_overlay_effect(assets, &name, started, false, anchor, &mut ui);
            }
            self.draw_revive_countdown(assets, &mut ui);
            if self.hud_communication {
                ui.push(Draw {
                    texture: "@hud-communication".into(),
                    vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            // NPC choices take input before ordinary windows. Confirmations
            // and carried items stay above them, as in pointer dispatch.
            npc_layer = ui.len();
            if self.hud_foreground {
                ui.push(Draw {
                    texture: "@hud-foreground".into(),
                    vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            ui.extend(modal_slots);
            let pointer_layers = self
                .hud_tooltip
                .map(|r| ("@hud-tooltip".to_owned(), r))
                .into_iter()
                .chain(self.hud_drag.clone());
            for (texture, r) in pointer_layers {
                ui.push(Draw {
                    texture,
                    vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        if let Some((image, revision, rect)) = overlay {
            if self.world_dialog_revision != Some(revision) {
                self.upload("@world-dialog", image);
                self.world_dialog_revision = Some(revision);
            }
            let dialog = Draw {
                texture: "@world-dialog".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            };
            if self.npc_overlay {
                ui.insert(npc_layer, dialog);
            } else {
                ui.push(dialog);
            }
        }
        self.draw_weather(time, draws);
        draws.extend(ui);
        Ok(())
    }
}
