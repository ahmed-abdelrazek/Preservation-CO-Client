// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use sandbox_data::{
    VirtualPath,
    wdf::{WdfDirectory, WdfHeader, path_id},
};
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Assets {
    root: PathBuf,
    archives: Vec<(File, WdfDirectory)>,
    resolved: HashMap<String, PathBuf>,
    action_effects: Option<std::sync::Arc<sandbox_data::action_effect::Table>>,
}
impl Assets {
    /// Source-only checkouts omit the private installation. If present, it must work.
    #[cfg(test)]
    pub(crate) fn test_installation() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
        if !root.try_exists().expect("inspect 5065 installation") {
            return None;
        }
        Some(Self::open(&root).expect("open supplied 5065 installation"))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn action_effects(&mut self) -> Result<std::sync::Arc<sandbox_data::action_effect::Table>> {
        if let Some(table) = &self.action_effects {
            return Ok(std::sync::Arc::clone(table));
        }
        let table = std::sync::Arc::new(sandbox_data::action_effect::Table::parse(
            &self.read("ini/Action3DEffect.ini")?,
        ));
        self.action_effects = Some(std::sync::Arc::clone(&table));
        Ok(table)
    }
    pub fn open(root: &Path) -> Result<Self> {
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err("--assets must name an installation directory".into());
        }
        let mut assets = Self {
            root,
            archives: Vec::new(),
            resolved: HashMap::new(),
            action_effects: None,
        };
        for name in ["data.wdf", "c3.wdf"] {
            if let Some(path) = assets.loose(name)? {
                let mut file = File::open(path)?;
                let length = file.metadata()?.len();
                let mut bytes = [0; 12];
                file.read_exact(&mut bytes)?;
                let header = WdfHeader::parse(&bytes)?;
                let size = header.directory_length()?;
                if size > 64 * 1024 * 1024 {
                    return Err("WDF directory exceeds safety limit".into());
                }
                file.seek(SeekFrom::Start(header.directory_offset as u64))?;
                let mut bytes = vec![0; size];
                file.read_exact(&mut bytes)?;
                assets
                    .archives
                    .push((file, WdfDirectory::parse(header, &bytes, length)?));
            }
        }
        Ok(assets)
    }
    fn loose(&mut self, name: &str) -> Result<Option<PathBuf>> {
        let virtual_path = VirtualPath::try_from(name)?;
        let name = virtual_path.as_str();
        if let Some(path) = self.resolved.get(name) {
            return Ok(Some(path.clone()));
        }
        let mut path = self.root.clone();
        for component in name.split('/') {
            let exact = path.join(component);
            path = if exact.exists() {
                exact
            } else {
                let Some(entry) = std::fs::read_dir(&path)?.filter_map(|e| e.ok()).find(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(component)
                }) else {
                    return Ok(None);
                };
                entry.path()
            };
            path = path.canonicalize()?;
            if !path.starts_with(&self.root) {
                return Err("asset symlink leaves installation".into());
            }
        }
        if !path.is_file() {
            return Ok(None);
        }
        self.resolved.insert(name.to_owned(), path.clone());
        Ok(Some(path))
    }
    pub(crate) fn installed(&mut self, path: &VirtualPath) -> Result<bool> {
        if self.loose(path.as_str())?.is_some() {
            return Ok(true);
        }
        let id = path_id(path)?;
        Ok(self
            .archives
            .iter()
            .any(|(_, directory)| directory.get(id).is_some()))
    }
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        // Only the explicitly imported Confiscator files use the sibling folder.
        // A separate virtual name keeps texture caching isolated from other NPCs.
        if let Some(file) = name.strip_prefix("compatibility/5721/npc873/") {
            let max = match file {
                "npc.ini" => 512,
                "9990110100.c3" => 191_579,
                "9990110.dds" => 65_664,
                _ => return Err("Unknown NPC 873 compatibility file".into()),
            };
            let parent = self
                .root
                .parent()
                .filter(|_| self.root.ends_with("5065"))
                .ok_or("Expected a 5065 installation")?;
            let path = parent.join(name).canonicalize()?;
            if !path.starts_with(parent.join("compatibility/5721/npc873")) {
                return Err("NPC 873 file outside the compatibility directory".into());
            }
            let mut bytes = Vec::new();
            File::open(path)?.take(max + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > max {
                return Err("Oversized NPC 873 file".into());
            }
            return Ok(bytes);
        }
        let virtual_path = VirtualPath::try_from(name)?;
        if let Some(path) = self.loose(name)? {
            let file = File::open(path)?;
            if file.metadata()?.len() > 128 * 1024 * 1024 {
                return Err("asset exceeds 128 MiB safety limit".into());
            }
            let mut bytes = Vec::new();
            file.take(128 * 1024 * 1024).read_to_end(&mut bytes)?;
            return Ok(bytes);
        }
        let id = path_id(&virtual_path)?;
        for (file, directory) in &mut self.archives {
            if let Some(entry) = directory.get(id) {
                if entry.size > 128 * 1024 * 1024 {
                    return Err("archive entry exceeds safety limit".into());
                }
                file.seek(SeekFrom::Start(entry.offset as u64))?;
                let mut bytes = vec![0; entry.size as usize];
                file.read_exact(&mut bytes)?;
                return Ok(bytes);
            }
        }
        Err(format!("Missing installed asset: {name}").into())
    }
    pub fn image(&mut self, name: &str) -> Result<image::RgbaImage> {
        // MapScene.ani references `.msk` hit-mask paths whose RGBA art is
        // stored in the sibling `.dds` / `.tga` / `.jpg` / `.bmp` texture.
        let (resolved_name, bytes) = if let Some(stem) = name
            .strip_suffix(".msk")
            .or_else(|| name.strip_suffix(".MSK"))
            .or_else(|| {
                (name.len() >= 4 && name[name.len() - 4..].eq_ignore_ascii_case(".msk"))
                    .then(|| &name[..name.len() - 4])
            }) {
            let mut found = None;
            for ext in [".dds", ".tga", ".jpg", ".bmp"] {
                let candidate = format!("{stem}{ext}");
                if let Ok(bytes) = self.read(&candidate) {
                    found = Some((candidate, bytes));
                    break;
                }
            }
            match found {
                Some(pair) => pair,
                None => (name.to_owned(), self.read(name)?),
            }
        } else {
            (name.to_owned(), self.read(name)?)
        };

        let mut reader =
            image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
        if reader.format().is_none() {
            reader.set_format(image::ImageFormat::from_path(&resolved_name)?);
        }
        Ok(reader.decode()?.into_rgba8())
    }
}
