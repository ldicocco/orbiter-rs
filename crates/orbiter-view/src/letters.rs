//! Letters for all names on the maps.
//!
//! New: Windows has fonts for the original. Bevy brings one that knows only the letters of
//! the English language, and so `Ürümqi` had two boxes in it.

use bevy::prelude::*;
use bevy::text::FontSource;

// ANCHOR: letters
/// A font that also has accents, Greek and Cyrillic letters. The windows of the program use
/// it for whatever a script writes.
const SECOND: (&str, &[u8]) = ("Hack", epaint_default_fonts::HACK_REGULAR);

/// The second font, for as long as the program runs.
#[derive(Resource)]
struct SecondFont(#[expect(dead_code, reason = "it holds the font")] Handle<Font>);

fn load(mut fonts: ResMut<Assets<Font>>, mut commands: Commands) {
    let font = Font::from_bytes(SECOND.1.to_vec());
    commands.insert_resource(SecondFont(fonts.add(font)));
}

/// Whatever the first font of a text does not know comes from the second one.
fn add_second(mut texts: Query<&mut TextFont, Changed<TextFont>>) {
    for mut text in &mut texts {
        if let FontSource::Handle(first) = &text.font {
            let first = FontSource::Handle(first.clone());
            text.font = FontSource::list([first, FontSource::family(SECOND.0)]);
        }
    }
}
// ANCHOR_END: letters

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, load.run_if(resource_exists::<Assets<Font>>))
        .add_systems(PostUpdate, add_second.before(bevy::ui::UiSystems::Content));
}
