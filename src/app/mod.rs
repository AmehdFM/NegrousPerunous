use crate::{game::catalog::GameCatalog, integrations::database_path, screens::Menu};
use bevy::prelude::*;

pub(crate) mod storage;

pub fn run() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "NegrousPerunous".into(),
                        resolution: (1152, 648).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::srgb_u8(7, 15, 18)))
        .insert_resource(Menu::new(
            GameCatalog::load(),
            storage::Storage::start(database_path()),
        ))
        .add_systems(
            Startup,
            |mut commands: Commands,
             mut images: ResMut<Assets<Image>>,
             mut fonts: ResMut<Assets<Font>>| {
                fonts
                    .insert(
                        AssetId::default(),
                        Font::from_bytes(
                            include_bytes!("../../resources/fonts/DejaVuSansMono-Bold.ttf")
                                .to_vec(),
                        ),
                    )
                    .unwrap();
                commands.spawn(Camera2d);
                commands.insert_resource(crate::presentation::art::build(&mut images));
            },
        )
        .add_systems(Update, crate::screens::update)
        .run();
}
