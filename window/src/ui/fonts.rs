//! The letters of the game. They belong to Mojang, so the program does not carry them: it reads
//! them from the folder `fonts` beside it. Without them the window writes in Pixelify Sans.

use super::view;
use slint::ComponentHandle;
use slint::fontique_012::{fontique::Blob, shared_collection};
use std::path::Path;
use std::sync::Arc;

/// For names, notes and buttons.
const LABEL: &str = "Minecraft-Seven_v2.ttf";
/// For headings.
const TITLE: &str = "Minecraft-Tenv2.ttf";

/// Gives the window the letters of the game, where they are on this PC.
pub fn load(window: &view::AppWindow, home: &Path) {
    let folder = oc24::app::install::app_dir(home).join("fonts");
    let theme = window.global::<view::Theme>();
    if let Some(family) = family(&folder.join(LABEL)) {
        theme.set_label(family.into());
    }
    if let Some(family) = family(&folder.join(TITLE)) {
        theme.set_title(family.into());
    }
}

/// Makes the fonts of a file known, and tells the name they go by.
fn family(file: &Path) -> Option<String> {
    let bytes = std::fs::read(file).ok()?;
    let mut fonts = shared_collection();
    let (family, _) = fonts.register_fonts(Blob::new(Arc::new(bytes)), None).into_iter().next()?;
    fonts.family_name(family).map(str::to_string)
}
