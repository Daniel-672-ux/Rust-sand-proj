

pub mod grid;
pub mod elements;
pub mod renderer;
pub mod Ui;


use crate::main_vars::{App, update_draw_frame};



mod main_vars {
    use crate::Ui::{UiState, is_mouse_over_ui};
    use crate::elements::ElementId;
    use crate::grid::Grid;
    use crate::renderer::Renderer;
    use raylib::prelude::*;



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
        pub fn new(rl:&mut RaylibHandle, thread: &RaylibThread ) -> Self{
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
    fn mouse_to_grid(rl: &RaylibHandle, grid: &Grid) -> (i32, i32) {
        let mouse = rl.get_mouse_position();
        let x = mouse.x as i32 * grid.width as i32 / rl.get_screen_width();
        let y = mouse.y as i32 * grid.height as i32 / rl.get_screen_height();
        (x, y)
    }
    pub fn update_draw_frame(rl: &mut RaylibHandle, thread: &RaylibThread, app: &mut App) {
        app.ui.handle_ui_input(rl, &mut app.grid);

        let paint = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        let erasing = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT);

        if (paint || erasing) && !is_mouse_over_ui(rl) {
            let (x, y) = mouse_to_grid(rl, &app.grid);
            if !app.stroking {
                app.lastx = x as u32;
                app.lasty = y as u32;
            }
            let elem = if erasing { ElementId::Empty } else { app.ui.selected };
            app.grid.paint_line(app.lastx as i32, app.lasty as i32, x, y, app.ui.brush_radius as i32, elem);
            app.lastx = x as u32;
            app.lasty = y as u32;
            app.stroking = true;
        } else {
            app.stroking = false;
        }

        if !app.ui.paused {
            app.grid.step();
        }

        // BeginDrawing + EndDrawing are now RAII-scoped via `d`
        let mut d = rl.begin_drawing(thread);
        d.clear_background(Color::BLACK);

        let screen = Rectangle::new(0.0, 0.0, d.get_screen_width() as f32, d.get_screen_height() as f32);
        app.renderer.draw(&mut d, &app.grid, screen);
        app.ui.draw_ui(&mut d, &app.grid);
    }

}// modspace



fn main() {
    unsafe {


        let (mut rl, thread) = raylib::init()
            .size(1280, 720)
            .title("RustGrain")
            .vsync()
            .msaa_4x()
            .build();
        rl.set_target_fps(60);
        let mut app = App::new( &mut rl, &thread);

        while !rl.window_should_close(){update_draw_frame(
            &mut rl,
            &thread,
            &mut app )}


    }
}
