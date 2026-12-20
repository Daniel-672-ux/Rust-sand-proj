

pub mod grid;
pub mod elements;
pub mod renderer;
pub mod Ui;

use raylib::ffi::{CloseWindow, SetTargetFPS, WindowShouldClose};

use crate::main_vars::{App, update_draw_frame};
use raylib::prelude::*;


mod main_vars {
    use crate::Ui::{UiState, is_mouse_over_ui};
    use crate::elements::ElementId;
    use crate::grid::Grid;
    use crate::renderer::Renderer;
    use raylib::ffi::MouseButton::{MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT};
    use raylib::ffi::{BeginDrawing, ClearBackground, Color, EndDrawing, GetMousePosition, GetScreenHeight, GetScreenWidth, IsMouseButtonDown, Vector2};
    use raylib::prelude::Rectangle;
    use raylib::{RaylibHandle, RaylibThread};
    use std::ffi::c_int;

    pub const KgridWidth: u32 = 320;
    pub const KgridHeight: u32 = 180;
    pub const KpixelScale: u8 = 4;

    pub struct App{
        pub grid: Grid,
        pub renderer: Renderer,
        pub stroking: bool,
        pub ui: UiState,
        pub lastx: u32,
        pub lasty: u32,
    }
    pub struct AppRender{}
impl App{
        pub fn new(rl:RaylibHandle, thread: RaylibThread ) -> Self{
            let mut grid = Grid::new(KgridWidth, KgridHeight);
            let mut render = Renderer::new(rl, thread, &grid);

            App
            {

                grid,
                renderer: render,
                stroking: false,
                ui: UiState::new(),
                lastx: 0,
                lasty: 0,

            }
        }

    }
    unsafe fn mouse_to_grid(grid: &Grid,) -> (i32, i32){
        let mouse : Vector2 = GetMousePosition();
        let X = mouse.x as i32 * grid.width as i32 / GetScreenWidth() as i32;
        let Y = mouse.y as i32 * grid.height as i32 / GetScreenHeight() as i32;
        (X, Y)
    }
    pub unsafe fn update_draw_frame(app: &mut App){
        UiState::handle_ui_input(&mut app.ui, &mut app.grid);

        let paint: bool = IsMouseButtonDown(MOUSE_BUTTON_LEFT as c_int);
        let erasing : bool = IsMouseButtonDown(MOUSE_BUTTON_RIGHT as c_int);

        if (paint || erasing) && !is_mouse_over_ui(){

            let (x,y) = mouse_to_grid(&app.grid);
            if !app.stroking{  // determines new stroke
                app.lastx = x as u32;
                app.lasty = y as u32;
            }
            app.grid.paint_line(app.lastx as i32, app.lasty as i32, x, y, app.ui.brush_radius as i32, if erasing{ElementId::Empty} else {app.ui.selected}  );
            app.lastx = x as u32;
            app.lasty = y as u32;
            app.stroking = true;
        }
        else {
            app.stroking = false;
        }
        if !app.ui.paused{app.grid.step()};
        BeginDrawing();
        ClearBackground(Color::BLACK);
        let screen : Rectangle = Rectangle {
            x:0f32,
            y:0f32,
            width:GetScreenWidth() as f32,
            height:GetScreenHeight() as f32,
            };
        app.renderer.draw(&app.grid, screen);
        UiState::draw_ui(app.ui, &app.grid);
        EndDrawing();
    }

}// modspace



fn main() {
    unsafe {


        let (rl, thread) = init()
            .size(1280, 720)
            .title("RustGrain")
            .vsync()
            .msaa_4x()
            .build();
        let mut app = App::new(rl, thread);
        SetTargetFPS(60);
        while !WindowShouldClose(){update_draw_frame(&mut app )}

        CloseWindow();
    }
}
