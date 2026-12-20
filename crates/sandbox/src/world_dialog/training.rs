use super::*;
use sandbox_net::session::training::Offer;
type Control = (Action, &'static str, [u32; 4]);
const START: [Control; 3] = [
    (Action::DialogAccept, "ExeConfirm01", [17, 141, 77, 25]),
    (Action::TrainingHelp, "ExerciseHelp01", [100, 141, 77, 25]),
    (Action::DialogCancel, "ExeCancel", [183, 141, 77, 25]),
];
const CALC: [Control; 5] = [
    (Action::TrainingClose, "ExerciseClose", [345, 8, 22, 19]),
    (Action::TrainingHelp, "ExerciseHelp", [316, 8, 22, 19]),
    (Action::TrainingContinue, "ExeContinue", [30, 333, 73, 20]),
    (Action::DialogAccept, "ExeConfirm", [156, 333, 73, 20]),
    (Action::TrainingClose, "ExerciseExit", [282, 333, 73, 20]),
];
pub(super) struct PageInfo<'a> {
    offer: Offer,
    current: &'a str,
    cp: Option<u64>,
}
impl<'a> PageInfo<'a> {
    pub fn current(f: &'a Frontend) -> Option<Self> {
        if f.modal_action() != Action::DialogAccept {
            return None;
        }
        let Confirmation::Training(offer, current, cp) = f.confirmation.as_ref()? else {
            return None;
        };
        Some(Self {
            offer: *offer,
            current,
            cp: *cp,
        })
    }
    pub fn size(&self) -> [f32; 2] {
        match self.offer {
            Offer::Start(_) => [289., 197.],
            _ => [400., 380.],
        }
    }
    fn controls(&self) -> &'static [Control] {
        match self.offer {
            Offer::Start(_) => &START,
            _ => &CALC,
        }
    }
    pub fn hit(&self, [x, y]: [f32; 2]) -> Option<Action> {
        self.controls()
            .iter()
            .find(|(_, _, [l, t, w, h])| {
                (*l as f32..(l + w) as f32).contains(&x) && (*t as f32..(t + h) as f32).contains(&y)
            })
            .map(|c| c.0)
    }
}
pub(super) struct Art(std::collections::HashMap<&'static str, Vec<RgbaImage>>);
impl Art {
    pub fn load(mut load: impl FnMut(&str) -> Result<Vec<RgbaImage>>) -> Result<Self> {
        let mut art = std::collections::HashMap::new();
        for name in [
            "PublicInfoBG",
            "ExerciseBG",
            "ExerciseClock",
            "Emoney",
            "ExeBlessBG",
        ]
        .into_iter()
        .chain(START.iter().chain(&CALC).map(|c| c.1))
        {
            art.insert(name, load(name)?);
        }
        Ok(Self(art))
    }
    pub fn render(&self, t: PageInfo<'_>, f: &Frontend, font: &fontdue::Font) -> RgbaImage {
        let [w, h] = t.size();
        let mut img = RgbaImage::new(w as u32, h as u32);
        let put = |i: &mut RgbaImage, name: &str, x, y| {
            image::imageops::overlay(i, &self.0[name][0], x, y)
        };
        let label = |i: &mut RgbaImage, text: &str, x, y| {
            crate::labels::write_sized(i, font, text, [x, y], 12., [255, 244, 173])
        };
        match t.offer {
            Offer::Start(m) => {
                put(&mut img, "PublicInfoBG", 0, 0);
                label(
                    &mut img,
                    &format!("Total training time: {} h {} min", m / 60, m % 60),
                    35.,
                    35.,
                );
                label(&mut img, "Start training and log out?", 60., 105.);
            }
            Offer::Settle {
                trained,
                remaining,
                level,
                fraction,
            } => {
                put(&mut img, "ExerciseBG", 0, 0);
                put(&mut img, "ExerciseClock", 165, 84);
                put(&mut img, "Emoney", 158, 142);
                put(&mut img, "ExeBlessBG", 190, 195);
                let total = u32::from(trained) + u32::from(remaining);
                label(
                    &mut img,
                    &format!("{} h {} min", trained / 60, trained % 60),
                    200.,
                    88.,
                );
                let balance =
                    t.cp.map_or_else(|| "--".into(), |v| crate::currency::text(v.to_string()));
                label(&mut img, &balance, 200., 140.);
                label(
                    &mut img,
                    &format!("Total training time: {} h {} min", total / 60, total % 60),
                    60.,
                    247.,
                );
                label(
                    &mut img,
                    &format!(
                        "Remaining time: {} h {} min",
                        remaining / 60,
                        remaining % 60
                    ),
                    52.,
                    264.,
                );
                label(&mut img, "Level", 100., 284.);
                label(
                    &mut img,
                    &format!(
                        "{} => {:.5}",
                        t.current,
                        f64::from(level) + f64::from(fraction) * 1e-7
                    ),
                    160.,
                    283.,
                );
            }
        }
        for (a, key, [x, y, _, _]) in t.controls() {
            let frames = &self.0[key];
            let index = if f.pressed == Some(*a) {
                1
            } else if f.hover == Some(*a) && frames.len() > 2 {
                2
            } else {
                0
            };
            image::imageops::overlay(
                &mut img,
                &frames[index.min(frames.len() - 1)],
                i64::from(*x),
                i64::from(*y),
            );
        }
        img
    }
}
#[cfg(any(test, feature = "dev-checks"))]
pub(crate) fn check(assets: &mut Assets, out: &std::path::Path) -> Result<()> {
    let mut f = Frontend::new(
        sandbox_data::servers::ServerCatalog { groups: Vec::new() },
        false,
    );
    f.page = Page::World;
    let mut view = View::load(assets)?;
    for (name, o) in [
        ("start", Offer::Start(900)),
        (
            "settle",
            Offer::Settle {
                trained: 321,
                remaining: 579,
                level: 95,
                fraction: 3210000,
            },
        ),
    ] {
        f.confirmation = Some(Confirmation::Training(o, "93.20100".into(), Some(4983089)));
        f.edited();
        let t = PageInfo::current(&f).unwrap();
        for vp in [[1024., 768.], [800., 600.], [1600., 900.]] {
            let [left, top, w, h] = bounds(&f, vp);
            for (a, _, [x, y, bw, bh]) in t.controls() {
                let p = [
                    left + (x + bw / 2) as f32 * w / t.size()[0],
                    top + (y + bh / 2) as f32 * h / t.size()[1],
                ];
                if hit(&f, p, vp) != Some(*a) {
                    return Err("Training control hit mismatch".into());
                }
            }
        }
        view.render(&f)
            .unwrap()
            .0
            .save(out.join(format!("training-{name}.png")))?;
    }
    Ok(())
}
