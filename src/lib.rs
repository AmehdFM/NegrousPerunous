#[cfg(feature = "client")]
pub mod app;
pub mod game;
pub mod integrations;
#[cfg(feature = "client")]
mod presentation;
#[cfg(feature = "client")]
mod screens;

#[cfg(all(target_os = "android", feature = "client"))]
#[bevy::prelude::bevy_main]
fn main() {
    app::run();
}
