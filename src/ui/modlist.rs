use super::{AMBER, DIM, GREEN, LINE, Mouse, RED, TEXT, background, footer, header, panel, wrap};
use crate::app::{App, ScreenId};
use crate::audio::Sfx;
use crate::input::Nav;
use crate::mods;
use crate::render::hex;
use macroquad::prelude::{KeyCode, is_key_pressed};

#[derive(Default)]
pub struct ModsView {
    pub sel: usize,
    pub scroll: usize,
}

const ROWS: usize = 6;
const ROW_H: f32 = 40.0;
const TOP: f32 = 40.0;

impl App {
    pub fn update_mods(&mut self, nav: Nav, mouse: Mouse) {
        let n = mods::get().entries.len();
        let v = &mut self.mods_view;
        if n > 0 {
            if nav.up {
                v.sel = (v.sel + n - 1) % n;
            }
            if nav.down {
                v.sel = (v.sel + 1) % n;
            }
            if mouse.wheel != 0.0 {
                v.sel = if mouse.wheel > 0.0 {
                    v.sel.saturating_sub(1)
                } else {
                    (v.sel + 1).min(n - 1)
                };
            }
            for r in 0..ROWS.min(n - v.scroll.min(n)) {
                if mouse.moved && mouse.over(14.0, TOP + r as f32 * ROW_H, 612.0, ROW_H) {
                    v.sel = v.scroll + r;
                }
            }
            v.scroll = super::scroll_to(v.sel, v.scroll, ROWS);
        }
        if is_key_pressed(KeyCode::O) {
            self.open_mod_folder();
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            self.go(ScreenId::Menu);
        }
    }

    fn open_mod_folder(&mut self) {
        let dir = self.storage.dir.join("mods");
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.toast(&format!("CANNOT CREATE MODS FOLDER: {e}").to_uppercase());
            return;
        }
        #[cfg(windows)]
        let opened = std::process::Command::new("explorer")
            .arg(&dir)
            .spawn()
            .is_ok();
        #[cfg(not(windows))]
        let opened = false;
        if !opened {
            self.toast("OPEN THE MODS FOLDER BY HAND");
        }
    }

    pub fn draw_mods(&mut self) {
        let p = self.painter(self.pipe(None));
        background(&p);
        let all = mods::get();
        let loaded = all.entries.iter().filter(|e| e.result.is_ok()).count();
        header(
            &p,
            "MODS",
            &format!("{loaded} OF {} LOADED", all.entries.len()),
        );
        panel(&p, 14.0, 34.0, 612.0, 252.0);
        if all.entries.is_empty() {
            p.text(26.0, 48.0, "NO MODS FOUND.", TEXT);
            p.text(26.0, 66.0, "PUT A MOD FOLDER WITH A MOD.JSON FILE IN:", DIM);
            for (i, folder) in all.folders.iter().enumerate() {
                let path = folder.display().to_string().to_uppercase();
                let shown = if path.len() > 72 {
                    format!("...{}", &path[path.len() - 69..])
                } else {
                    path
                };
                p.text(26.0, 80.0 + i as f32 * 12.0, &shown, GREEN);
            }
            p.text(
                26.0,
                112.0,
                "MODS CAN ADD COLOUR THEMES, SONGS AND RULE",
                DIM,
            );
            p.text(
                26.0,
                124.0,
                "VARIANTS. SEE DOCS/MODDING.MD FOR THE FORMAT.",
                DIM,
            );
        }
        let v = &self.mods_view;
        for (r, entry) in all.entries.iter().enumerate().skip(v.scroll).take(ROWS) {
            let y = TOP + (r - v.scroll) as f32 * ROW_H;
            if r == v.sel {
                p.rect(16.0, y - 2.0, 608.0, ROW_H - 2.0, hex(0x1d2333));
                p.rect(16.0, y - 2.0, 2.0, ROW_H - 2.0, AMBER);
            }
            let ok = entry.result.is_ok();
            let name = if entry.name.is_empty() {
                "UNNAMED MOD"
            } else {
                entry.name.as_str()
            };
            p.text(26.0, y + 2.0, name, if ok { GREEN } else { RED });
            if !entry.author.is_empty() {
                p.text_right(616.0, y + 2.0, &format!("BY {}", entry.author), DIM);
            }
            let (detail, colour) = match &entry.result {
                Ok(summary) => (summary.clone(), TEXT),
                Err(e) => (format!("SKIPPED: {}", e.to_uppercase()), RED),
            };
            let detail = mods::clean(&detail, 400);
            for (i, line) in wrap(&detail, 72).iter().take(2).enumerate() {
                p.text(26.0, y + 14.0 + i as f32 * 10.0, line, colour);
            }
        }
        if all.entries.len() > ROWS {
            let track = 244.0;
            let bar = track * ROWS as f32 / all.entries.len() as f32;
            let at = track * v.scroll as f32 / all.entries.len() as f32;
            p.rect(622.0, 38.0 + at, 2.0, bar, LINE);
        }
        p.text(
            22.0,
            294.0,
            "MODS ARE READ AT START-UP. RESTART AFTER ADDING OR CHANGING ONE.",
            DIM,
        );
        footer(&p, "UP DOWN  SELECT    O  OPEN MODS FOLDER    ESC  BACK");
    }
}
