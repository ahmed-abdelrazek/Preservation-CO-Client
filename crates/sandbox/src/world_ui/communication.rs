#[path = "whisper.rs"]
mod whisper;
use super::{
    social_panels::{SocialTextField as Field, chat_channel_label, fill_rect},
    *,
};
use Control::*;
use sandbox_net::state::{ChatMessage, Snapshot};
pub(super) use whisper::portrait;
const CHANNELS: [u16; 6] = [2000, 2004, 2003, 2009, 2001, 2002];
const COLORS: [[u8; 3]; 8] = [
    [255, 255, 255],
    [255, 255, 0],
    [255, 128, 128],
    [0, 255, 255],
    [128, 255, 128],
    [255, 128, 255],
    [255, 180, 80],
    [160, 175, 255],
];
const LOG: [u16; 6] = [2000, 2001, 2004, 2009, 2003, 0];
const WHITE: [u8; 3] = [255; 3];
const GOLD: [u8; 3] = [255, 222, 162];
type LogRow = (String, String, u16, String, String, String);
#[derive(Default, Clone, Debug)]
pub(super) struct Communication {
    pub settings: bool,
    pub(super) help: Option<help::Page>,
    // Check366 has the opposite frame order and Action starts disabled.
    toggled: [bool; 6],
    colors: [Option<usize>; 6],
    palette: Option<usize>,
    friends_only: bool,
    pub peer: Option<String>,
    pub faces: Option<u8>,
    drafts: HashMap<String, String>,
    pub(super) strip: whisper::WhisperStrip,
    pub(super) pigeon: Option<(u64, std::time::Instant)>,
    tab: usize,
    offset: usize,
    category: usize,
    page: usize,
    pub editing: bool,
    reading: Option<u64>,
    pub draft: String,
    selected: Option<String>,
    recording: bool,
    log: Vec<LogRow>,
    last: u64,
    date: Option<String>,
    filter: u16,
    scroll: usize,
    dates_open: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Background,
    Settings,
    History,
    Filter,
    Toggle(usize),
    Palette(usize),
    Color(usize),
    FriendsOnly,
    Record,
    Dates,
    Date(usize),
    LogFilter(usize),
    Delete(bool),
    Scroll(bool),
    Help(u8),
    HelpWindow,
    HelpClose,
    HelpMore,
    HelpTrack,
    Heart,
    BroadcastClose,
    Promote(usize, bool),
    Tab(usize),
    Contact(usize),
    Page(bool),
    BoardClose,
    Category(usize),
    Row(usize),
    Compose,
    Publish,
    Cancel,
    Watch,
    Refresh,
    Remove,
    BoardPage(bool),
    Peer(u64),
    ListPeer(u64),
    Conceal,
    More,
    List,
    ListPage(bool),
    Window,
    Minimize,
    End,
    Input,
    Send,
    Emotes,
    Emote(u8),
    Turn(bool),
    Block,
    BlockName,
    Add,
    Unblock,
    BlackRow(usize),
    Details,
}
pub(super) struct Button {
    pub action: Control,
    pub rect: [f32; 4],
    art: &'static str,
    selected: bool,
}
pub(super) fn load_art(
    assets: &mut Assets,
    catalog: &SectionCatalog,
    art: &mut HashMap<String, Vec<RgbaImage>>,
) -> Result<()> {
    let chat = SectionCatalog::parse(&assets.read("ani/chat.ANI")?);
    let ranks = SectionCatalog::parse(&assets.read("ani/chatContribute.Ani")?);
    for section in ranks.sections() {
        if let Some(path) = section.first("Frame0")
            && let Ok(frame) = assets.image(path)
        {
            art.insert(section.name.clone(), vec![frame]);
        }
    }
    for name in [
        "Dialog36",
        "CSChathearts2",
        "Image36",
        "Pic_issue",
        "Pic_myissue",
        "Pic_mynotissue",
        "Pic_notissue",
        "Button173",
        "Button174",
        "Button334",
        "Button335",
        "Dialog37",
        "Image37",
        "Image371",
        "Image372",
        "Image373",
        "Button0",
        "Button3",
        "Button4",
        "Button5",
        "Button7",
        "Button360",
        "Button361",
        "Button362",
        "Button363",
        "Button370",
        "Button371",
        "Button373",
        "Button374",
        "Button375",
        "Button376",
        "Button377",
        "Button378",
        "Button379",
        "Check360",
        "Check361",
        "Check362",
        "Check363",
        "Check364",
        "Check365",
        "Check366",
        "ad_MainBG",
        "ad_queue",
        "ad_myqueue",
        "ad_publish",
        "ad_my",
        "ad_ContactBtn",
        "ad_urgent5",
        "ad_frist",
        "CSBottomBG",
        "CSEmotion",
        "CSEmotionBG",
        "CSDialog",
        "CSBlacklist",
        "CSHelp",
        "CSCloseico",
        "CSConceal",
        "CSMore",
        "CSSashGloom",
        "CSChatListGB01",
        "CSListCloseico",
        "CSClose",
        "CSSend",
        "CSChatgrade",
        "CSChatparticular",
        "CSChatBeffectiveness",
        "CSChathearts1",
        "CSPgle",
        "CSPgri",
    ] {
        if art.contains_key(name) {
            continue;
        }
        let Some(s) = catalog.section(name).or_else(|| chat.section(name)) else {
            continue;
        };
        let mut frames = Vec::new();
        for i in 0..4 {
            let Some(path) = s.first(&format!("Frame{i}")) else {
                break;
            };
            let Ok(mut frame) = assets.image(path) else {
                break;
            };
            if name.starts_with("CS") {
                for pixel in frame.pixels_mut() {
                    if pixel.0 == [0, 0, 8, 255] {
                        pixel[3] = 0
                    }
                }
            }
            frames.push(frame);
        }
        if !frames.is_empty() {
            art.insert(name.into(), frames);
        }
    }
    for name in [
        "LogBk",
        "LogAll",
        "LogDel",
        "LogDelAll",
        "LogG",
        "LogS",
        "LogFac",
        "LogFrd",
        "LogTeam",
    ] {
        art.insert(
            name.into(),
            vec![assets.image(&format!("data/main/{name}.bmp"))?],
        );
    }
    // The source sash covers a whole row. Fit its highlight to the portrait slot.
    if let Some(glow) = art
        .get_mut("CSSashGloom")
        .and_then(|frames| frames.first_mut())
    {
        *glow = image::imageops::resize(glow, 32, 32, image::imageops::FilterType::Triangle);
    }
    let faces = SectionCatalog::parse(&assets.read("ani/chatFace.ANI")?);
    let icons = SectionCatalog::parse(&assets.read("ani/PlayerFace.Ani")?);
    for s in faces.sections().iter().take(512) {
        if let Some(path) = s.first("Frame0")
            && let Ok(frame) = assets.image(path)
        {
            let thumb = s
                .name
                .strip_suffix("_bmp")
                .and_then(|key| icons.section(key))
                .and_then(|section| section.first("Frame0"))
                .and_then(|path| assets.image(path).ok())
                .filter(|img| img.dimensions() == (32, 32))
                .unwrap_or_else(|| {
                    image::imageops::resize(&frame, 32, 32, image::imageops::FilterType::Triangle)
                });
            art.insert(s.name.clone(), vec![frame, thumb]);
        }
    }
    Ok(())
}
impl View {
    pub(super) fn visible_message(&self, m: &ChatMessage) -> bool {
        let c = &self.social_ui.comm;
        if m.id <= self.chat_after || m.channel == 2500 || (2201..=2205).contains(&m.channel) {
            return false;
        }
        let Some(i) = CHANNELS.iter().position(|&k| k == m.channel) else {
            return true;
        };
        (c.toggled[i] == (m.channel == 2002))
            && (!c.friends_only
                || m.sender.is_empty()
                || m.sender == "SYSTEM"
                || self.status.as_ref().is_some_and(|s| {
                    s.character.name == m.sender
                        || s.social.friends.values().any(|f| f.name == m.sender)
                }))
    }
    pub(super) fn message_color(&self, ch: u16) -> Option<[u8; 3]> {
        let i = CHANNELS.iter().position(|&k| k == ch)?;
        self.social_ui.comm.colors[i].map(|v| COLORS[v])
    }
    fn archive(&self, id: u32) -> PathBuf {
        self.prefs_path
            .with_file_name(format!("chat-log-{id}.json"))
    }
    pub(super) fn load_communication(&mut self, id: u32) {
        let path = self.archive(id);
        if std::fs::metadata(&path).is_ok_and(|m| m.len() < 4_194_304)
            && let Ok(bytes) = std::fs::read(path)
            && let Ok((recording, rows)) = serde_json::from_slice::<(bool, Vec<LogRow>)>(&bytes)
            && rows.len() <= 1000
        {
            self.social_ui.comm.recording = recording;
            self.social_ui.comm.log = rows;
        }
    }
    fn save_log(&self, id: u32) -> Result<()> {
        let c = &self.social_ui.comm;
        std::fs::write(
            self.archive(id),
            serde_json::to_vec(&(c.recording, &c.log))?,
        )?;
        Ok(())
    }
    pub(super) fn record_communication(&mut self, s: &Snapshot) {
        let c = &mut self.social_ui.comm;
        let Some(last) = s.messages.last() else {
            return;
        };
        if last.id <= c.last {
            return;
        }
        let prev = c.last;
        c.last = last.id;
        if !c.recording {
            return;
        }
        let (date, time) = self.clock.calendar(std::time::Instant::now()).map_or_else(
            || ("Session".into(), String::new()),
            |d| {
                (
                    format!("{}-{:02}-{:02}", d.year, d.month, d.day),
                    format!("{:02}:{:02}", d.hour, d.minute),
                )
            },
        );
        for m in s
            .messages
            .iter()
            .filter(|m| m.id > prev && CHANNELS.contains(&m.channel))
        {
            c.log.push((
                date.clone(),
                time.clone(),
                m.channel,
                m.sender.clone(),
                m.recipient.clone(),
                m.text.clone(),
            ));
        }
        c.log.drain(..c.log.len().saturating_sub(1000));
        if self.save_log(s.character.identity).is_err() {
            self.social_ui.comm.recording = false;
        }
    }
    pub(super) fn open_whisper(&mut self, name: &str) {
        let look = self.peer_look(name);
        let ui = &mut self.social_ui;
        ui.comm.strip.remember(name, look, false);
        ui.comm.strip.reveal();
        if let Some(old) = ui.comm.peer.replace(name.into()) {
            if ui.comm.drafts.len() >= 32 {
                ui.comm.drafts.clear();
            }
            ui.comm
                .drafts
                .insert(old, std::mem::take(&mut ui.whisper_input));
        }
        ui.whisper_input = ui.comm.drafts.remove(name).unwrap_or_default();
        ui.whisper_minimized = false;
        ui.comm.faces = None;
        ui.active_input = Some(Field::Whisper);
    }
    fn log_dates(&self) -> Vec<&str> {
        let mut dates = Vec::new();
        for row in self.social_ui.comm.log.iter().rev() {
            if !dates.contains(&row.0.as_str()) {
                dates.push(row.0.as_str());
            }
        }
        dates
    }
    fn log_rows(&self) -> impl Iterator<Item = &LogRow> {
        let c = &self.social_ui.comm;
        let date = c.date.as_ref().or_else(|| c.log.last().map(|r| &r.0));
        c.log
            .iter()
            .rev()
            .filter(move |r| Some(&r.0) == date && (c.filter == 0 || r.2 == c.filter))
    }
    fn center(&self, w: f32, h: f32) -> [f32; 2] {
        [
            ((self.width as f32 - w) * 0.5).floor().max(0.),
            ((self.height as f32 - h) * 0.5).floor().max(0.),
        ]
    }
    fn pending_broadcasts(
        &self,
    ) -> impl Iterator<Item = &sandbox_net::communication::QueuedBroadcast> {
        let c = &self.social_ui.comm;
        self.status.iter().flat_map(move |s| {
            s.queue.iter().filter(move |r| {
                c.tab < 2
                    && r.page == (c.offset / 10) as u32
                    && (c.tab == 0 || r.sender_id == s.character.identity)
            })
        })
    }
    fn broadcast_rows(&self) -> Vec<(String, String)> {
        let Some(s) = &self.status else { return vec![] };
        let c = &self.social_ui.comm;
        if c.tab < 2 {
            return self
                .pending_broadcasts()
                .map(|r| (r.sender.clone(), r.text.clone()))
                .collect();
        }
        s.broadcasts
            .iter()
            .rev()
            .filter(|m| c.tab == 2 || m.sender == s.character.name)
            .skip(c.offset)
            .take(10)
            .map(|m| (m.sender.clone(), m.text.clone()))
            .collect()
    }
    fn board_rows(&self) -> &[(String, String, String)] {
        let c = &self.social_ui.comm;
        self.status
            .as_ref()
            .filter(|s| {
                s.board.channel == 2201 + c.category as u16 && s.board.index as usize == c.page
            })
            .map_or(&[], |s| s.board.rows.as_slice())
    }
}
mod actions;
mod controls;
mod render;
