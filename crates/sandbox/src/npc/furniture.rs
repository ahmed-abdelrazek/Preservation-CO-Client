use super::*;
use crate::map::Sprite;
use sandbox_data::map::MapScene;

#[derive(Default)]
pub struct Shape {
    pub sprites: Vec<Sprite>,
    masks: HashMap<String, Mask>,
    cells: Vec<[i32; 2]>,
}
type Batch = Vec<(u16, Shape)>;
#[derive(Default)]
pub struct Furniture {
    pub preview: Option<(u16, [u16; 2])>,
    pub parts: HashMap<u16, Shape>,
    pub requested: Option<u16>,
    scanned: Option<Option<u16>>,
    job: Option<JoinHandle<Batch>>,
}
impl Furniture {
    pub(super) fn invalidate(&mut self) {
        self.scanned = None;
    }
    pub fn clear_at(
        &self,
        face: u16,
        tile: [u16; 2],
        records: &BTreeMap<u32, NpcInfo>,
        walkable: impl Fn([i32; 2]) -> bool,
    ) -> bool {
        let Some(shape) = self.parts.get(&face).filter(|s| !s.sprites.is_empty()) else {
            return false;
        };
        let at = tile.map(i32::from);
        if !shape
            .cells
            .iter()
            .all(|[x, y]| walkable([at[0] + x, at[1] + y]))
        {
            return false;
        }
        records.values().all(|p| {
            let relative = [i32::from(p.x) - at[0], i32::from(p.y) - at[1]];
            if shape.cells.binary_search(&relative).is_ok() {
                return false;
            }
            if !matches!(p.kind, 25 | 26) {
                return true;
            }
            self.parts
                .get(&p.lookface)
                // Wait for the neighbor's footprint before approving placement.
                .is_some_and(|other| !shape.overlaps(other, relative))
        })
    }

    pub(super) fn poll(&mut self, root: &Path, records: &BTreeMap<u32, NpcInfo>) {
        if self.scanned == Some(self.requested) {
            return;
        }
        if let Some(job) = self.job.take() {
            if !job.is_finished() {
                self.job = Some(job);
                return;
            }
            if let Ok(batch) = job.join() {
                self.parts.extend(batch);
            }
        }
        let needed: HashSet<_> = records
            .values()
            .filter(|p| matches!(p.kind, 25 | 26))
            .map(|p| p.lookface)
            .chain(self.requested)
            .collect();
        if self.parts.len() >= 128 {
            self.parts.retain(|k, _| needed.contains(k));
        }
        let missing: Vec<_> = needed
            .into_iter()
            .filter(|id| !self.parts.contains_key(id))
            .take(128usize.saturating_sub(self.parts.len()).min(16))
            .collect();
        if missing.is_empty() {
            self.scanned = Some(self.requested);
            return;
        }
        self.invalidate();
        let root = root.to_owned();
        self.job = Some(std::thread::spawn(move || {
            let mut assets = Assets::open(&root).ok();
            let ini = assets
                .as_mut()
                .and_then(|a| a.read("ini/terrainnpc.ini").ok())
                .map(|b| SectionCatalog::parse(&b));
            missing
                .into_iter()
                .map(|id| {
                    let parts = assets
                        .as_mut()
                        .zip(ini.as_ref())
                        .and_then(|(a, i)| load(a, i, id).ok())
                        .unwrap_or_default();
                    (id, parts)
                })
                .collect()
        }));
    }
}
struct Mask {
    width: usize,
    bits: Vec<u64>,
    height: usize,
}
impl Mask {
    // wall12/13/16/17.MSK store one bit per pixel, low bit first.
    fn gate(bytes: &[u8], (w, h): (u32, u32)) -> Option<Self> {
        if (w, h) != (256, 512) || bytes.len() != 16384 {
            return None;
        }
        Some(Self {
            width: w as usize,
            height: h as usize,
            bits: bytes
                .as_chunks::<8>()
                .0
                .iter()
                .copied()
                .map(u64::from_le_bytes)
                .collect(),
        })
    }
    fn new(image: &image::RgbaImage) -> Self {
        let mut bits = vec![0; image.as_raw().len().div_ceil(256)];
        for (i, pixel) in image.pixels().enumerate() {
            if pixel[3] != 0 {
                bits[i / 64] |= 1 << (i % 64);
            }
        }
        Self {
            width: image.width() as usize,
            height: image.height() as usize,
            bits,
        }
    }
    fn hit(&self, [x, y]: [f32; 2]) -> bool {
        if !(0.0..self.width as f32).contains(&x) || !(0.0..self.height as f32).contains(&y) {
            return false;
        }
        let i = y as usize * self.width + x as usize;
        self.bits[i / 64] & (1 << (i % 64)) != 0
    }
}
#[test]
fn transparent_pixels_and_outside_points_pass_through() {
    let mut image = image::RgbaImage::new(33, 2);
    image.put_pixel(31, 1, image::Rgba([0, 0, 0, 1]));
    let mask = Mask::new(&image);
    assert!(mask.hit([31.9, 1.1]));
    for p in [[30., 1.], [31., 0.], [31., 2.], [-2., 2.], [64., 0.]] {
        assert!(!mask.hit(p));
    }
}
impl Shape {
    #[cfg(test)]
    pub(crate) fn set_test_mask(&mut self, path: &str, image: &image::RgbaImage) {
        self.masks.insert(path.to_owned(), Mask::new(image));
    }
    pub fn hit(&self, path: &str, point: [f32; 2], size: [f32; 2]) -> bool {
        // Keep oversized frames selectable when their mask exceeds the cache budget.
        (0..2).all(|axis| (0.0..size[axis]).contains(&point[axis]))
            && self.masks.get(path).is_none_or(|mask| mask.hit(point))
    }
    fn overlaps(&self, other: &Self, relative: [i32; 2]) -> bool {
        other.cells.iter().any(|[x, y]| {
            self.cells
                .binary_search(&[relative[0] + x, relative[1] + y])
                .is_ok()
        })
    }
}

fn footprint(scene: &MapScene) -> Result<Vec<[i32; 2]>> {
    let mut cells = vec![[0, 0]];
    for part in &scene.parts {
        if part.scene_offset_x.unsigned_abs() > 512
            || part.scene_offset_y.unsigned_abs() > 512
            || part.width > 512
            || part.height > 512
        {
            return Err("Invalid furniture bounds".into());
        }
        for (i, cell) in part.cells.iter().enumerate() {
            if cell.mask == 0 || part.width == 0 {
                continue;
            }
            let col = i as u32 % part.width;
            let row = i as u32 / part.width;
            cells.push([
                part.scene_offset_x - col as i32,
                part.scene_offset_y - row as i32,
            ]);
            if cells.len() > 4096 {
                return Err("Excessive furniture footprint".into());
            }
        }
    }
    cells.sort_unstable();
    cells.dedup();
    Ok(cells)
}
fn load(assets: &mut Assets, ini: &SectionCatalog, id: u16) -> Result<Shape> {
    let path = ini
        .section(&format!("NpcType{}", id / 10))
        .and_then(|s| s.first(&format!("Dir{}", id % 10)))
        .ok_or("Furniture direction unavailable")?;
    let scene = MapScene::parse(&assets.read(path)?)?;
    if scene.parts.len() > 128 {
        return Err("Too many furniture parts".into());
    }
    let cells = footprint(&scene)?;
    let sprites = scene
        .parts
        .iter()
        .map(|part| {
            let ani = SectionCatalog::parse(&assets.read(part.ani_path.as_str())?);
            Ok(Sprite {
                frames: crate::map::frames(&ani, &part.section)?,
                origin: [part.offset_x as f32, part.offset_y as f32],
                depth: 0.,
                tile: [part.scene_offset_x as f32, part.scene_offset_y as f32],
                base: [part.width.max(1) as f32, part.height.max(1) as f32],
                interval: part.frame_interval_ms.max(1),
                scene_part: true,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut masks = HashMap::new();
    let mut budget = 256 * 1024usize;
    for path in sprites.iter().flat_map(|part| &part.frames) {
        if masks.contains_key(path) {
            continue;
        }
        if budget == 0 || masks.len() >= 256 {
            break;
        }
        let Ok(image) = assets.image(path) else {
            continue;
        };
        let bytes = image.as_raw().len().div_ceil(256) * 8;
        if bytes > budget {
            break;
        }
        budget -= bytes;
        let mask = if matches!(id, 241 | 251 | 277 | 287) {
            assets
                .read(path)
                .ok()
                .and_then(|raw| Mask::gate(&raw, image.dimensions()))
        } else {
            None
        };
        masks.insert(path.to_string(), mask.unwrap_or_else(|| Mask::new(&image)));
    }
    Ok(Shape {
        sprites,
        cells,
        masks,
    })
}
#[test]
fn multi_cell_placement_respects_open_gaps_and_negative_offsets() {
    let chair = Shape {
        cells: vec![[-1, 0], [0, 0]],
        ..Default::default()
    };
    let table = Shape {
        cells: vec![[-2, -1], [-1, 0], [0, 0]],
        ..Default::default()
    };
    assert!(chair.overlaps(&table, [2, 1]));
    assert!(!chair.overlaps(&table, [2, 0]));
    assert!(table.overlaps(&chair, [-1, 0]));
}
#[test]
fn supplied_furniture_scene() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/terrainnpc.ini").exists() {
        return;
    }
    let mut a = Assets::open(&root).unwrap();
    let ini = SectionCatalog::parse(&a.read("ini/terrainnpc.ini").unwrap());
    for look in [
        10, 21, 37, 41, 51, 61, 71, 81, 91, 101, 111, 121, 241, 251, 277, 287, 540, 550, 560, 570,
        580,
    ] {
        let parts = load(&mut a, &ini, look).unwrap_or_else(|e| panic!("Furniture {look}: {e}"));
        assert!(!parts.sprites.is_empty());
        assert!(parts.cells.contains(&[0, 0]));
        if look == 10 {
            let mut f = Furniture::default();
            f.parts.insert(10, load(&mut a, &ini, 10).unwrap());
            let mut bytes = [0u8; 20];
            bytes[..8].copy_from_slice(&[20, 0, 238, 7, 1, 0, 0, 0]);
            bytes[8] = 100;
            bytes[10] = 100;
            bytes[12] = 21;
            bytes[14] = 25;
            let neighbors = BTreeMap::from([(1, NpcInfo::decode(&bytes).unwrap())]);
            assert!(!f.clear_at(10, [10, 10], &neighbors, |_| true));
            f.parts.insert(21, load(&mut a, &ini, 21).unwrap());
            assert!(f.clear_at(10, [10, 10], &neighbors, |_| true));
            assert!(!f.clear_at(10, [100, 100], &neighbors, |_| true));
        }
        if matches!(look, 241 | 251 | 277 | 287) {
            let (x, y) = if look < 270 { (163, 210) } else { (223, 177) };
            let mut bytes = [0u8; 28];
            bytes[..8].copy_from_slice(&[28, 0, 85, 4, 1, 0, 0, 0]);
            bytes[8] = 100;
            bytes[12] = 100;
            bytes[16] = x;
            bytes[18] = y;
            bytes[22] = 26;
            bytes[24] = 21;
            bytes[20..22].copy_from_slice(&look.to_le_bytes());
            let npc = NpcInfo::decode(&bytes).unwrap();
            let part = &parts.sprites[0];
            let frame = &part.frames[0];
            let mask = Mask::gate(
                &a.read(frame).unwrap(),
                a.image(frame).unwrap().dimensions(),
            )
            .unwrap();
            assert_eq!(mask.bits, parts.masks[frame].bits);
            let [tx, ty] = npc.combat_aim();
            let dx = f32::from(tx) - f32::from(x) - part.tile[0];
            let dy = f32::from(ty) - f32::from(y) - part.tile[1];
            let px = (dx - dy) * 32. - part.origin[0];
            assert!(mask.hit([px, 120.]), "gate {look} aim at {px}");
            assert!(!mask.hit([px, 490.]));
            let gates = sandbox_net::pathing::Gates::visible(1038, std::iter::once(&npc));
            let path = ini
                .section(&format!("NpcType{}", look / 10))
                .unwrap()
                .first(&format!("Dir{}", look % 10))
                .unwrap();
            let scene = MapScene::parse(&a.read(path).unwrap()).unwrap();
            let mut occupied = Vec::new();
            for p in scene.parts {
                for (i, cell) in p.cells.iter().enumerate() {
                    if cell.mask != 0 {
                        assert_eq!(cell.altitude, 220);
                        occupied.push([
                            p.scene_offset_x - (i as u32 % p.width) as i32,
                            p.scene_offset_y - (i as u32 / p.width) as i32,
                        ]);
                    }
                }
            }
            for dx in -5..=5 {
                for dy in -5..=5 {
                    assert_eq!(
                        gates.blocks([i32::from(x) + dx, i32::from(y) + dy]),
                        occupied.contains(&[dx, dy]),
                        "gate {look} at {dx},{dy}"
                    );
                }
            }
        }
        for part in parts.sprites {
            assert!(parts.masks.contains_key(&part.frames[0]));
        }
    }
}
