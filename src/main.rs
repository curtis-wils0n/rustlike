use rltk::{GameState, RGB, Rltk};
use specs::prelude::*;
use specs_derive::Component;
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::*;

#[wasm_bindgen]
extern "C" {}

#[derive(Component)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Renderable {
    glyph: rltk::FontCharType,
    fg: RGB,
    bg: RGB,
}

struct State {
    ecs: World,
}
impl GameState for State {
    fn tick(&mut self, ctx: &mut Rltk) {
        ctx.cls();
        ctx.print(1, 1, "Hello Rust World");
    }
}

fn main() -> rltk::BError {
    use rltk::RltkBuilder;
    let context = RltkBuilder::simple80x50().with_title("Rustlike").build()?;
    let gs = State { ecs: World::new() };
    rltk::main_loop(context, gs)
}
