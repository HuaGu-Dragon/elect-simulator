use std::ops::{AddAssign, SubAssign};

use wasm_bindgen::prelude::*;

#[derive(Debug, Default, Clone, Copy)]
#[wasm_bindgen]
pub struct Elect {
    pub x: f64,
    pub y: f64,
    pub(crate) acceleration: Vec2,
    pub(crate) velocity: Vec2,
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
    pub(crate) x: f64,
    pub(crate) y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Elect {
    pub fn new(x: f64, y: f64, ty: Ty) -> Self {
        Self {
            x,
            y,
            ty,
            ..Default::default()
        }
    }

    pub fn update(&mut self) {
        self.velocity.x += self.acceleration.x;
        self.velocity.y += self.acceleration.y;

        self.velocity.x *= 0.98;
        self.velocity.y *= 0.98;

        self.x += self.velocity.x;
        self.y += self.velocity.y;
    }
}
