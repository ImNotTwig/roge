use std::cell::{RefCell, RefMut};
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ggez::context::Has;
use ggez::event::{self, EventHandler, EventLoop};
use ggez::glam::{UVec2, Vec2, vec2};
use ggez::graphics::{
    Canvas, Color, DrawParam, FillOptions, Image, InstanceArray, Mesh, Rect, Sampler,
    StrokeOptions, Text, TextLayout,
};
use ggez::input::keyboard::{KeyCode, KeyInput};
use ggez::{Context, graphics};

use crate::camera::Camera;
use crate::entity::player::Player;
use crate::entity::{Entity, Visual, VisualEntity, player};
use crate::id::{Id, IdGenerator};
use crate::item::Item;
use crate::ui::UI;
use crate::ui::dialoguebox::DialogueBox;

pub struct TileBoard {
    tiles: Vec<Vec<u32>>,
    rendered_entities: Vec<Rc<RefCell<dyn VisualEntity>>>,
}
impl TileBoard {
    pub fn draw(&self, ctx: &Context, canvas: &mut Canvas) {
        for x in 0..self.tiles.len() {
            for y in 0..self.tiles[0].len() {
                let w = 50.0;
                let h = 50.0;
                canvas.draw(
                    &Mesh::new_rectangle(
                        ctx,
                        graphics::DrawMode::Stroke(StrokeOptions::DEFAULT.with_line_width(5.0)),
                        Rect::new(x as f32 * w, y as f32 * h, w, h),
                        Color::from_rgb_u32(0xF0F0F0),
                    )
                    .unwrap(),
                    DrawParam::new(),
                );
            }
        }
    }

    pub fn scale_visual_entity_pos(&self, e: Vec2) -> Vec2 {
        vec2(e.x, e.y) * 50.0 + 25.0
    }

    pub fn w(&self) -> usize {
        self.tiles.len()
    }
    pub fn h(&self) -> usize {
        self.tiles[0].len()
    }

    pub fn draw_entities(&self, ctx: &Context, canvas: &mut Canvas) {
        for i in self.rendered_entities.as_slice() {
            let mut text = Text::new("o");
            text.set_scale(50.0).set_layout(TextLayout::center());

            canvas.draw(
                &text,
                DrawParam::default()
                    .offset(vec2(
                        -self.scale_visual_entity_pos(i.borrow().visual_location()).x,
                        -self.scale_visual_entity_pos(i.borrow().visual_location()).y,
                    ))
                    .color(Color::MAGENTA),
            );
        }
    }
}

pub struct Game {
    board: TileBoard,
    player: Rc<RefCell<Player>>,
    entities: Vec<Rc<RefCell<dyn Entity>>>,
    camera: Camera,
    idgen: IdGenerator,
}

impl Game {
    pub fn new(ctx: &Context) -> Self {
        let mut idgen = IdGenerator::new();
        let player_id = idgen.gen_new_unique();
        let player = Rc::new(RefCell::new(Player {
            inventory: std::array::from_fn(|_| {
                Some(Item {
                    id: Rc::clone(&player_id),
                    cursed: false,
                })
            }),
            location: Vec2::default(),
            visual: Visual {
                location: Vec2::new(0.0, 0.0),
                frame_delta: Instant::now(),
            },
        }));

        Self {
            board: TileBoard {
                tiles: vec![
                    vec![1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1],
                ],
                rendered_entities: vec![],
            },
            idgen,
            player: player.clone(),
            entities: vec![player.clone()],
            camera: Camera::new(),
        }
    }

    pub fn move_entity(&self, e: Rc<RefCell<dyn Entity>>, xy: Vec2) {
        let max_w = self.board.tiles.len();
        let max_h = self.board.tiles[0].len();
        let loc = e.borrow().location();

        if loc.x + xy.x >= 0.0 && loc.x + xy.x < max_w as f32 {
            (*e.borrow_mut()).set_location(vec2(loc.x + xy.x, loc.y));
        }

        let loc = e.borrow().location();

        if loc.y + xy.y >= 0.0 && loc.y + xy.y < max_h as f32 {
            (*e.borrow_mut()).set_location(vec2(loc.x, loc.y + xy.y));
        }
    }

    pub fn run(mut self, ctx: Context, event_loop: EventLoop<()>) {
        let player: Rc<RefCell<dyn VisualEntity>> = self.player.clone();
        self.board.rendered_entities.push(player);

        self.camera.set_delta();

        event::run(ctx, event_loop, self);
    }
}

impl EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> Result<(), ggez::GameError> {
        self.idgen.cleanup();

        self.player.borrow_mut().update_visual();

        self.camera.set_target(Rect::new(
            self.board
                .scale_visual_entity_pos(self.player.borrow().visual_location())
                .x,
            self.board
                .scale_visual_entity_pos(self.player.borrow().visual_location())
                .y,
            self.camera.area.w,
            self.camera.area.h,
        ));
        self.camera.update_position();

        Ok(())
    }

    fn mouse_wheel_event(
        &mut self,
        _ctx: &mut Context,
        // we arent looking for horizontal scrolling
        _x: f32,
        y: f32,
    ) -> Result<(), ggez::GameError> {
        self.camera.zoom += y * 0.1;
        Ok(())
    }

    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> Result<(), ggez::GameError> {
        match input.keycode {
            Some(KeyCode::Right) => {
                self.move_entity(self.player.clone(), vec2(1.0, 0.0));
            }
            Some(KeyCode::Left) => {
                self.move_entity(self.player.clone(), vec2(-1.0, 0.0));
            }
            Some(KeyCode::Down) => {
                self.move_entity(self.player.clone(), vec2(0.0, 1.0));
            }
            Some(KeyCode::Up) => {
                self.move_entity(self.player.clone(), vec2(0.0, -1.0));
            }
            None => {}
            _ => {}
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), ggez::GameError> {
        let mut canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from_rgba_u32(0x0F1010FF));

        let mut ui = UI {
            dialogue_box: DialogueBox {
                text: Text::new("Hogs are falling from the sky.\nhi"),
            },
        };

        canvas.set_screen_coordinates(Rect::new(
            (-self.camera.area.w / 2.0) / self.camera.zoom + self.camera.area.x,
            (-self.camera.area.h / 2.0) / self.camera.zoom + self.camera.area.y,
            self.camera.area.w / self.camera.zoom,
            self.camera.area.h / self.camera.zoom,
        ));

        self.board.draw(ctx, &mut canvas);
        self.board.draw_entities(ctx, &mut canvas);

        canvas.set_screen_coordinates(Rect::new(0.0, 0.0, self.camera.area.w, self.camera.area.h));

        ui.dialogue_box.draw(
            ctx,
            vec2(
                canvas.screen_coordinates().unwrap().w,
                canvas.screen_coordinates().unwrap().h,
            ),
            &mut canvas,
        );

        canvas.finish(ctx).unwrap();
        Ok(())
    }
}
