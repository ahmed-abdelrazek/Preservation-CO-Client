// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::{
    assets::{Assets, Result},
    map::Map,
};
use sandbox_data::ini::SectionCatalog;

pub struct Quad {
    pub texture: &'static str,
    pub rect: [f32; 4],
    pub uv: [f32; 4],
}

const FLASH: [&str; 6] = [
    "@team-f0", "@team-f1", "@team-f2", "@team-f3", "@team-f4", "@team-f5",
];
#[derive(Default)]
pub(crate) struct Markers {
    pub captain: Option<[u16; 2]>,
    pub nearby: [Option<[u16; 2]>; 4],
    pub searched: Option<([u16; 2], usize)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Cropped,
    Fitted,
    Expanded,
}

pub struct Minimap {
    pub(crate) team: Markers,
    pub images: Vec<(&'static str, image::RgbaImage)>,
    size: [f32; 2],
    single: bool,
    view: View,
    // Only the zoom handler changes Button00/Button01, even after collapsing.
    zoom_plus: bool,
    pressed: Option<usize>,
}

impl Minimap {
    pub fn load(assets: &mut Assets, map_id: u32) -> Result<Option<Self>> {
        let catalog = SectionCatalog::parse(&assets.read("ani/MiniMap.Ani")?);
        let Some(section) = catalog.section(&map_id.to_string()) else {
            return Ok(None);
        };
        let count: usize = section.first("FrameAmount").unwrap_or("1").parse()?;
        if count == 0 {
            return Ok(None);
        }
        if count != 1 && count != 4 {
            return Err("Unsupported minimap frame count".into());
        }
        let frames = (0..count)
            .map(|index| {
                assets.image(
                    section
                        .first(&format!("Frame{index}"))
                        .ok_or("Missing minimap frame")?,
                )
            })
            .collect::<Result<Vec<_>>>()?;
        let composite = stitch(&frames);
        let size = [composite.width() as f32, composite.height() as f32];
        let mut crop = composite.clone();
        let mut fit = composite;
        for pixel in crop.pixels_mut() {
            pixel[3] = (u16::from(pixel[3]) * 170 / 255) as u8;
        }
        for pixel in fit.pixels_mut() {
            pixel[3] = (u16::from(pixel[3]) * 153 / 255) as u8;
        }
        let hero = catalog
            .section("hero")
            .and_then(|s| s.first("Frame0"))
            .ok_or("Missing minimap hero")?;
        let mut images = vec![
            ("@minimap-crop", crop),
            ("@minimap-fit", fit),
            ("@minimap-hero", assets.image(hero)?),
        ];
        let controls = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        for (section, keys) in [
            ("Button00", ["@minimap-plus", "@minimap-plus-down"]),
            ("Button01", ["@minimap-minus", "@minimap-minus-down"]),
            ("Button02", ["@minimap-expand", "@minimap-expand-down"]),
        ] {
            let section = controls.section(section).ok_or("Missing minimap control")?;
            for (index, key) in keys.into_iter().enumerate() {
                images.push((
                    key,
                    assets.image(
                        section
                            .first(&format!("Frame{index}"))
                            .ok_or("Missing minimap control frame")?,
                    )?,
                ));
            }
        }
        let common = SectionCatalog::parse(&assets.read("ani/common.ani")?);
        for (section, index, key) in [
            ("TeamLeader", 0, "@team-captain"),
            ("PlayerFlag", 3, "@team-mate"),
        ]
        .into_iter()
        .chain(FLASH.into_iter().enumerate().map(|(i, k)| ("Friend", i, k)))
        {
            if let Some(path) = common
                .section(section)
                .and_then(|s| s.first(&format!("Frame{index}")))
                && let Ok(image) = assets.image(path)
            {
                images.push((key, image));
            }
        }
        Ok(Some(Self::new(images, size, count == 1)))
    }

    /// Each new map starts with the whole image fitted into the small box.
    fn new(images: Vec<(&'static str, image::RgbaImage)>, size: [f32; 2], single: bool) -> Self {
        Self {
            images,
            size,
            single,
            view: View::Fitted,
            zoom_plus: false,
            pressed: None,
            team: Markers::default(),
        }
    }

    fn bounds(&self, viewport: [f32; 2]) -> [f32; 4] {
        let size = if self.view == View::Expanded || self.single {
            self.size
        } else {
            [170.0, 128.0]
        };
        let available = crate::world_ui::footer_top(viewport).max(0.);
        let fit = (viewport[0] / size[0])
            .min(available / size[1])
            .clamp(0., 1.);
        let [w, h] = size.map(|v| v * fit);
        [viewport[0] - w, 0., w, h]
    }

    pub fn contains(&self, position: [f32; 2], viewport: [f32; 2]) -> bool {
        let [left, top, _, height] = self.bounds(viewport);
        (left..viewport[0]).contains(&position[0]) && (top..top + height).contains(&position[1])
    }
    pub fn captured(&self) -> bool {
        self.pressed.is_some()
    }
    pub fn cancel_pointer(&mut self) {
        self.pressed = None;
    }

    // Only the two buttons own clicks. The image and markers overlay the ground.
    pub fn button_at(position: [f32; 2], viewport: [f32; 2]) -> Option<usize> {
        [viewport[0] - 40.0, viewport[0] - 20.0]
            .into_iter()
            .position(|x| {
                position[0] >= x
                    && position[0] < x + 16.0
                    && position[1] >= 4.0
                    && position[1] < 20.0
            })
    }

    pub fn pointer(&mut self, position: [f32; 2], down: bool, viewport: [f32; 2]) -> bool {
        let hit = Self::button_at(position, viewport);
        if down {
            self.pressed = hit;
            return hit.is_some();
        }
        let pressed = self.pressed.take();
        if pressed.is_some() && pressed == hit {
            if hit == Some(0) {
                self.zoom_plus = self.view == View::Fitted;
                self.view = if self.zoom_plus {
                    View::Cropped
                } else {
                    View::Fitted
                };
            } else {
                self.view = if self.view == View::Expanded {
                    View::Cropped
                } else {
                    View::Expanded
                };
            }
        }
        pressed.is_some()
    }

    pub fn quads(
        &self,
        map: &Map,
        player: [f32; 2],
        camera: [f32; 2],
        viewport: [f32; 2],
    ) -> Vec<Quad> {
        let rect = self.bounds(viewport);
        let size = [rect[2], rect[3]];
        let fitted = self.view != View::Cropped;
        let source = if fitted || self.single {
            [0.0, 0.0, self.size[0], self.size[1]]
        } else {
            let center =
                map.unproject([camera[0] + viewport[0] * 0.5, camera[1] + viewport[1] * 0.5]);
            crop(project(map, center, self.size), self.size, size)
        };
        let mut quads = vec![Quad {
            texture: if fitted && !self.single {
                "@minimap-fit"
            } else {
                "@minimap-crop"
            },
            rect,
            uv: [
                source[0] / self.size[0],
                source[1] / self.size[1],
                source[2] / self.size[0],
                source[3] / self.size[1],
            ],
        }];
        let mut mark = |cell, key| {
            let Some((_, sprite)) = self.images.iter().find(|(k, _)| *k == key) else {
                return;
            };
            let point = project(map, cell, self.size);
            let w = sprite.width() as f32;
            let h = sprite.height() as f32;
            let marker = [
                rect[0] + (point[0] - source[0]) * rect[2] / source[2] - w * 0.5,
                rect[1] + (point[1] - source[1]) * rect[3] / source[3] - h * 0.5,
                w,
                h,
            ];
            if let Some(q) = clipped(key, marker, rect) {
                quads.push(q);
            }
        };
        mark(player, "@minimap-hero");
        if let Some(p) = self.team.captain {
            mark(p.map(f32::from), "@team-captain");
        }
        if let Some((p, frame)) = self.team.searched {
            mark(p.map(f32::from), FLASH[frame % FLASH.len()]);
        }
        for p in self.team.nearby.iter().flatten() {
            mark(p.map(f32::from), "@team-mate");
        }
        for (index, key) in [
            if self.zoom_plus {
                ["@minimap-plus", "@minimap-plus-down"]
            } else {
                ["@minimap-minus", "@minimap-minus-down"]
            },
            ["@minimap-expand", "@minimap-expand-down"],
        ]
        .into_iter()
        .enumerate()
        {
            let key = key[usize::from(self.pressed == Some(index))];
            let Some((_, image)) = self.images.iter().find(|(name, _)| *name == key) else {
                continue;
            };
            quads.push(Quad {
                texture: key,
                rect: [
                    viewport[0] - 40.0 + index as f32 * 20.0,
                    4.0,
                    image.width() as f32,
                    image.height() as f32,
                ],
                uv: [0.0, 0.0, 1.0, 1.0],
            });
        }
        quads
    }
}

/// Keep short names beside the controls. On narrow maps use the row below.
pub(crate) fn region_rect(
    [x, y, w, h]: [f32; 4],
    size: [f32; 2],
    banner: [f32; 2],
) -> Option<[f32; 4]> {
    let width = (w - 12.).min(size[0]);
    if width <= 0. || size[0] <= 0. {
        return None;
    }
    let mut top: f32 = if 6. + width + 44. <= w { 4. } else { 24. };
    if x + 6. < 4. + banner[0] + 4. {
        top = top.max(3. + banner[1] + 5.);
    }
    let height = size[1] * width / size[0];
    (top + height <= h).then_some([x + 6., y + top, width, height])
}

fn stitch(frames: &[image::RgbaImage]) -> image::RgbaImage {
    if frames.len() == 1 {
        return frames[0].clone();
    }
    let left = frames[0].width().max(frames[2].width());
    let top = frames[0].height().max(frames[1].height());
    let mut image = image::RgbaImage::new(
        left + frames[1].width().max(frames[3].width()),
        top + frames[2].height().max(frames[3].height()),
    );
    for (frame, [x, y]) in frames
        .iter()
        .zip([[0, 0], [left, 0], [0, top], [left, top]])
    {
        image::imageops::replace(&mut image, frame, x.into(), y.into());
    }
    image
}

fn project(map: &Map, cell: [f32; 2], raster: [f32; 2]) -> [f32; 2] {
    project_cell(cell, [map.data.width, map.data.height], map.extent, raster)
}

fn project_cell(cell: [f32; 2], grid: [u32; 2], drawable: [f32; 2], raster: [f32; 2]) -> [f32; 2] {
    let world = [
        (cell[0] - cell[1]) * 32.0 + grid[0] as f32 * 32.0,
        (cell[0] + cell[1]) * 16.0 + 16.0,
    ];
    let origin = [
        grid[0] as f32 * 32.0 - drawable[0] * 0.5,
        grid[1] as f32 * 16.0 - drawable[1] * 0.5 + 16.0
            - if grid[1].is_multiple_of(2) { 16.0 } else { 0.0 },
    ];
    [
        (world[0] - origin[0]) / drawable[0] * raster[0],
        (world[1] - origin[1]) / drawable[1] * raster[1],
    ]
}

fn crop(center: [f32; 2], raster: [f32; 2], destination: [f32; 2]) -> [f32; 4] {
    let width = destination[0].min(raster[0]);
    let height = destination[1].min(raster[1]);
    [
        (center[0] - width * 0.5).clamp(0.0, raster[0] - width),
        (center[1] - height * 0.5).clamp(0.0, raster[1] - height),
        width,
        height,
    ]
}

fn clipped(texture: &'static str, rect: [f32; 4], bounds: [f32; 4]) -> Option<Quad> {
    let left = rect[0].max(bounds[0]);
    let top = rect[1].max(bounds[1]);
    let right = (rect[0] + rect[2]).min(bounds[0] + bounds[2]);
    let bottom = (rect[1] + rect[3]).min(bounds[1] + bounds[3]);
    if right <= left || bottom <= top {
        return None;
    }
    Some(Quad {
        texture,
        rect: [left, top, right - left, bottom - top],
        uv: [
            (left - rect[0]) / rect[2],
            (top - rect[1]) / rect[3],
            (right - left) / rect[2],
            (bottom - top) / rect[3],
        ],
    })
}

#[cfg(test)]
#[path = "tests/minimap.rs"]
mod tests;
