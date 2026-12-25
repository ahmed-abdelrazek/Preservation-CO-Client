//! Responsive reference coordinates. Foreground art scales uniformly; extra space is reflowed.
use crate::frontend::{Action, Page};
use crate::frontend_view::Rect;
pub fn intro_movie_rect(viewport: [f32; 2]) -> Rect {
    let scale = (viewport[0] / 1024.).max(viewport[1] / 768.);
    let width = (1024. * scale).ceil();
    let height = (768. * scale).ceil();
    Rect(
        ((viewport[0] - width) * 0.5).floor(),
        ((viewport[1] - height) * 0.5).floor(),
        width,
        height,
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            width: 1024,
            height: 768,
            scale: 1.0,
        }
    }
}
impl Layout {
    /// Keep the last drawable canvas while minimized, just like the GPU surface.
    /// Only a change in canvas dimensions requires recomposing cached art.
    pub fn resize_canvas(&mut self, viewport: [f32; 2]) -> bool {
        if !viewport.iter().all(|v| v.is_finite() && *v > 0.0) {
            return false;
        }
        let next = Self::new(viewport);
        let changed = (self.width, self.height) != (next.width, next.height);
        *self = next;
        changed
    }

    pub fn new(viewport: [f32; 2]) -> Self {
        if viewport[0] <= 0.0 || viewport[1] <= 0.0 {
            return Self::default();
        }
        let scale = (viewport[0] / 1024.0).min(viewport[1] / 768.0);
        Self {
            width: (viewport[0] / scale).round().clamp(1024.0, 4096.0) as u32,
            height: (viewport[1] / scale).round().clamp(768.0, 4096.0) as u32,
            scale,
        }
    }
    /// Sprite 150 spans the stage. Scale both axes from its 1024-pixel width.
    /// Vertical coordinates are relative to the center of the progress slot.
    pub fn loading_rect(self, Rect(x, y, w, h): Rect) -> Rect {
        let scale = self.width as f32 / 1024.;
        let center = self.height as f32 * 0.5;
        let top = (center + y * scale).round();
        Rect(
            (x * scale).round(),
            top,
            (w * scale).round(),
            (center + (y + h) * scale).round() - top,
        )
    }

    pub fn dx(self) -> f32 {
        self.width as f32 - 1024.0
    }
    pub fn dy(self) -> f32 {
        self.height as f32 - 768.0
    }
    pub fn point(self, p: [f32; 2]) -> [f32; 2] {
        [p[0] / self.scale, p[1] / self.scale]
    }
    /// Cinematic fill, with one scale for both axes and no pillarbox gutters.
    pub fn intro_movie(self) -> Rect {
        intro_movie_rect([self.width as f32, self.height as f32])
    }
    /// Reflow native frame-25/26/27 positions between the center and UI edges.
    pub fn intro_handoff(self, frame: usize) -> (f32, f32) {
        let (top, bottom) = match frame {
            25 => (282.4, 504.45),
            26 => (161.9, 611.75),
            _ => (84., 690.),
        };
        let travel = (self.height as f32 - 168.) / 600.;
        ((top - 84.) * travel, self.dy() + (bottom - 690.) * travel)
    }
    pub fn rect(self, page: Page, action: Action, mut rect: Rect) -> Rect {
        let (dx, dy) = (self.dx(), self.dy());
        match action {
            Action::Back => rect.1 += dy,
            Action::Next | Action::Create | Action::Login | Action::Exit => {
                rect.0 += dx;
                rect.1 += dy;
            }
            Action::Link(_) => rect.1 += dy,
            Action::Focus(crate::frontend::Field::Account | crate::frontend::Field::Password)
            | Action::ToggleHistory
            | Action::ChooseAccount(_)
            | Action::Remember
            | Action::ClearAccount => {
                rect.0 += dx * 0.5;
                rect.1 += dy;
            }
            Action::Card(i) => {
                rect.0 += dx * i as f32 / 7.0;
                rect.1 += dy * 0.5;
            }
            Action::Server(_) | Action::ServerPage(_) => {
                rect.0 += dx;
                rect.1 += dy * 0.5;
            }
            Action::Group(_) | Action::GroupPage(_) => rect.1 += dy * 0.5,
            Action::Accept
            | Action::Cancel
            | Action::Dismiss
            | Action::DialogAccept
            | Action::DialogCancel => {
                rect.0 += dx * 0.5;
                rect.1 += dy * 0.5;
            }
            _ => {
                rect.0 += dx;
                rect.1 += dy * 0.5;
            }
        }
        if matches!(action, Action::Large(_)) && rect.2 > 100.0 {
            rect.0 -= dx;
        }
        let _ = page;
        rect
    }
}
#[cfg(test)]
#[path = "tests/frontend_layout.rs"]
mod tests;
