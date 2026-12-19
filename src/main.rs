mod app;
mod art;
mod game;
mod gear;
mod lan;
mod preferences;
mod siege;
mod sound;
mod ui;
mod valley;

use app::{Session, View};
use bevy::{prelude::*, window::WindowResolution};
use bevy_egui::EguiPlugin;
use game::Game;

fn main() {
    let seed = std::env::var("BELLWARD_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(app::new_seed);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bellward".into(),
                resolution: WindowResolution::new(1200, 675),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((EguiPlugin::default(), art::Art, sound::Sound, ui::Interface))
        .insert_resource(Game::new(seed, default(), default()))
        .insert_resource(Session::load())
        .init_resource::<View>()
        .add_systems(Update, (app::drive, lan::update, app::camera).chain())
        .add_systems(Last, preferences::save)
        .run();
}
