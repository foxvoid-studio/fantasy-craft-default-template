use macroquad::prelude::*;
use fantasy_craft::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Fantasy Craft".to_owned(),
        window_width: 1920,
        window_height: 1080,
        ..Default::default()
    }
}

// Entry point macro
#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new(window_conf());

    app
        .with_splash_screen_enabled(false)
        .add_plugin(Default2dPlugin);

    // Start the game loop
    app.run().await
}
