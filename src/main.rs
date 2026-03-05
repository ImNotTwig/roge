#![feature(generic_const_exprs)]
#![feature(random)]

use ggez::ContextBuilder;

mod camera;
mod entity;
mod game;
mod id;
mod item;
mod ui;

use game::Game;

fn main() {
    let (ctx, event_loop) = ContextBuilder::new("roge", "twig")
        .window_mode(ggez::conf::WindowMode {
            maximized: true,
            fullscreen_type: ggez::conf::FullscreenType::Windowed,
            borderless: true,
            resizable: true,
            ..Default::default()
        })
        .build()
        .unwrap();

    let mut game = Game::new(&ctx);

    game.run(ctx, event_loop);
}
