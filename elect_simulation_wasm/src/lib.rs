use wasm_bindgen::prelude::*;

use crate::elect::{Elect, Ty, Vec2};

pub mod elect;

#[wasm_bindgen]
pub fn hello() -> String {
    "Hello from Rust".to_string()
}

#[derive(Debug, Default)]
#[wasm_bindgen]
pub struct Simulator {
    width: usize,
    height: usize,
    radis: usize,
    list: Vec<Elect>,
}

#[wasm_bindgen]
impl Simulator {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize, radis: usize) -> Self {
        Self {
            width,
            height,
            radis,
            ..Default::default()
        }
    }

    #[wasm_bindgen(js_name = "getList")]
    pub fn get_list(&self) -> Vec<Elect> {
        self.list.clone()
    }

    #[wasm_bindgen(js_name = "addElect")]
    pub fn add_elect(&mut self, x: f64, y: f64, ty: Ty) {
        self.list.push(Elect::new(x, y, ty));
    }

    pub fn update(&mut self) {
        self.list
            .iter_mut()
            .for_each(|elect| elect.acceleration = Vec2::default());

        let list = self.get_list();
        for (idx, elect) in list.iter().enumerate() {
            for (other_idx, other) in list.iter().skip(idx + 1).enumerate() {
                let other_idx = other_idx + idx + 1;
                let dx = elect.x - other.x;
                let dy = elect.y - other.y;

                let d2 = dx * dx + dy * dy;
                const MIN_DISTANCE: f64 = 10.0;
                let d2_clamped = d2.max(MIN_DISTANCE * MIN_DISTANCE);
                let d = d2_clamped.sqrt();

                let q1 = match elect.ty {
                    Ty::Negative => -1.,
                    Ty::Positive => 1.,
                };
                let q2 = match other.ty {
                    Ty::Negative => -1.,
                    Ty::Positive => 1.,
                };

                let f = 30. * q1 * q2 / d2_clamped;

                let fx = f * dx / d;
                let fy = f * dy / d;

                self.list
                    .get_mut(idx)
                    .expect("there must be a elect")
                    .acceleration += Vec2::new(fx, fy);

                self.list
                    .get_mut(other_idx)
                    .expect("there must be a elect")
                    .acceleration -= Vec2::new(fx, fy);
            }
        }

        self.list.iter_mut().for_each(Elect::update);
        self.check_bound();
    }
}

impl Simulator {
    fn check_bound(&mut self) {
        self.list.iter_mut().for_each(|elect| {
            let radis = self.radis as f64;
            if elect.x < radis {
                elect.x = radis;
                elect.velocity.x = -elect.velocity.x;
            }
            if elect.x > self.width as f64 - radis {
                elect.x = self.width as f64 - radis;
                elect.velocity.x = -elect.velocity.x;
            }

            if elect.y < radis {
                elect.y = radis;
                elect.velocity.y = -elect.velocity.y;
            }
            if elect.y > self.height as f64 - radis {
                elect.y = self.height as f64 - radis;
                elect.velocity.y = -elect.velocity.y;
            }
        });
    }
}
