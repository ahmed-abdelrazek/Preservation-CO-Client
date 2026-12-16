use super::*;
use crate::map::Sprite;
use sandbox_data::map::MapScene;

#[derive(Default)]
pub struct Shape {
    pub sprites: Vec<Sprite>,
    cells: Vec<[i32; 2]>,
}
type Batch = Vec<(u16, Shape)>;
#[derive(Default)]
pub struct Furniture {
    pub preview: Option<(u16, [u16; 2])>,
    pub parts: HashMap<u16, Shape>,
    pub requested: Option<u16>,
    job: Option<JoinHandle<Batch>>,
}
impl Furniture {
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
                .is_none_or(|other| !shape.overlaps(other, relative))
        })
    }

    pub(super) fn poll(&mut self, root: &Path, records: &BTreeMap<u32, NpcInfo>) {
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
            return;
        }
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
impl Shape {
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
    Ok(Shape { sprites, cells })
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
        10, 21, 37, 41, 51, 61, 71, 81, 91, 101, 111, 121, 540, 550, 560, 570, 580,
    ] {
        let parts = load(&mut a, &ini, look).unwrap_or_else(|e| panic!("Furniture {look}: {e}"));
        assert!(!parts.sprites.is_empty());
        assert!(parts.cells.contains(&[0, 0]));
        for part in parts.sprites {
            a.image(&part.frames[0]).unwrap();
        }
    }
}
