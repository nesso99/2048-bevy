use bevy::prelude::*;
use twenty48::plugin::{primary_window, GamePlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(primary_window()),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run();
}
