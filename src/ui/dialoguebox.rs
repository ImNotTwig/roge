use ggez::{
    Context,
    glam::{Vec2, vec2},
    graphics::{self, Canvas, Color, DrawParam, FillOptions, Mesh, Rect, StrokeOptions, Text},
};

pub struct DialogueBox {
    pub text: Text,
}
impl DialogueBox {
    pub fn draw(&mut self, ctx: &Context, bounds: Vec2, canvas: &mut Canvas) {
        let ww = bounds.x;
        let wh = bounds.y;
        let pad = 20.0;

        let w = ww - pad * 2.0;
        let h = wh / 5.0;
        let x = pad;
        let y = wh - h - pad;

        self.text.set_bounds(vec2(w, h)).set_scale(32.0);

        canvas.draw(
            &Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::Fill(FillOptions::DEFAULT),
                Rect::new(x, y, w, h),
                Color::from_rgb_u32(0x0F1010),
            )
            .unwrap(),
            DrawParam::new(),
        );

        canvas.draw(
            &Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::Stroke(StrokeOptions::default().with_line_width(5.0)),
                Rect::new(x, y, w, h),
                Color::from_rgb_u32(0xFFFFFF),
            )
            .unwrap(),
            DrawParam::new(),
        );

        canvas.draw(
            &self.text,
            DrawParam::default().offset(vec2(-x - 32.0, -y - 32.0)),
        );
    }
}
