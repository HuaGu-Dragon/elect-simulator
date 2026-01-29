use wasm_bindgen::prelude::*;

#[derive(Debug, Default, Clone, Copy)]
#[wasm_bindgen]
pub struct Elect {
    pub x: usize,
    pub y: usize,
    acceleration: Vec2,
    velocity: Vec2,
    pub ty: Ty,
}

#[derive(Debug, Default, Clone, Copy)]
#[wasm_bindgen]
pub enum Ty {
    #[default]
    Negative,
    Positive,
}

#[derive(Debug, Default, Clone, Copy)]
#[wasm_bindgen]
pub struct Vec2 {
    x: f64,
    y: f64,
}

impl Elect {
    pub fn new(x: usize, y: usize, ty: Ty) -> Self {
        Self {
            x,
            y,
            ty,
            ..Default::default()
        }
    }

    pub fn update(&mut self) {
        self.x += self.velocity.x as usize;
        self.y += self.velocity.y as usize;

        self.velocity.x += self.acceleration.x;
        self.velocity.y += self.acceleration.y;

        self.acceleration.x *= 0.99;
        self.acceleration.y *= 0.99;
    }
}
