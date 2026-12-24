use crate::Ui::ui::{BUTTON_GAP, BUTTON_HEIGHT, BUTTON_WIDTH, MARGIN, MAX_BRUSH_RADIUS, PALETTE_SIZE, palette_button, palette_element};
use crate::elements::ElementId;
use crate::grid::Grid;
use raylib::prelude::*;


#[derive(Clone, Copy)]
pub struct UiState{
    pub selected : ElementId,
    pub brush_radius : u8,
    pub paused : bool
}


pub fn is_mouse_over_ui(rl: &RaylibHandle) -> bool{
    let palette: Rectangle = Rectangle{
        x: MARGIN as f32,
        y: MARGIN as f32,
        width: (PALETTE_SIZE as f32 *(BUTTON_WIDTH + BUTTON_GAP)as f32),
        height: BUTTON_HEIGHT as f32
    };
    return palette.check_collision_point_rec(rl.get_mouse_position())
}
pub mod ui{
    use crate::Ui::{UiState, is_mouse_over_ui};
    use crate::elements::{ElementId, element_def};
    use crate::grid::Grid;
    use raylib::prelude::Color;
    use raylib::prelude::*;

    pub const MAX_BRUSH_RADIUS: u8 = 30;

    pub const BUTTON_WIDTH: u8 = 84;
    pub const BUTTON_HEIGHT : u8 = 26;
    pub const BUTTON_GAP : u8 = 4;
    pub const MARGIN : u8 = 10;
    pub const FONT_SIZE : u8 = 16;
    pub const PALETTE_SIZE: u8 = ElementId::Count as u8;

    pub fn palette_element(slot: u8) -> ElementId {
        num::FromPrimitive::from_u8(slot).unwrap()
    }

    pub fn palette_name(slot: u8) -> &'static str {
        if slot == 0 { "Eraser"} else { element_def(palette_element(slot)).id }
    }

    pub fn palette_button(slot: u8) -> Rectangle{
        Rectangle{
            x:(MARGIN as f32 + slot as f32 * (BUTTON_WIDTH as f32 + BUTTON_GAP as f32)) as f32 ,
            y: MARGIN as f32,
            width: BUTTON_WIDTH as f32,
            height: BUTTON_HEIGHT as f32
        }
    }

    pub fn label_color(bg : Color) -> Color{
        let luminance: f32 = 0.299f32 * bg.r as f32 + 0.587f32 * bg.g as f32 + 0.114f32 * bg.b as f32;
        return if luminance > 140.0f32 {Color::BLACK} else {Color::RAYWHITE};
    }

    pub fn draw_palette(ui : UiState, d: &mut RaylibDrawHandle){
        for slot in 0..PALETTE_SIZE {
            let r : Rectangle = palette_button(slot);
            let bg : Color = if slot == 0 {Color{r:55, g:55, b:62, a:255}} else {element_def(palette_element(slot)).color};
            d.draw_rectangle_rec(r,bg);

            let selected: bool = palette_element(slot) == ui.selected;
            d.draw_rectangle_lines_ex(r, if selected{3f32} else {1f32}, if selected{Color::RED} else {Color{r:0,g:0,b:0,a:160}});

        }
    }//todo draw text

    pub fn draw_hud(ui: UiState,  d: &mut RaylibDrawHandle){
        let right:i32 = d.get_screen_width() - MARGIN as i32;
        let fps = format!("FPS: {}", d.get_fps());
        d.draw_text(
            &fps ,
            right - d.measure_text(&fps, 20),
            MARGIN as i32,
            20,
            Color::LIME
        );
        let brush = format!("Brush {}", ui.brush_radius);
        d.draw_text(&brush , right - d.measure_text(&brush ,FONT_SIZE as i32), (MARGIN + 24) as i32, FONT_SIZE as i32, Color::RAYWHITE);

        if ui.paused{ d.draw_text("Paused" ,(right - d.measure_text("Paused" ,20i32)) as i32,(MARGIN + 44)as i32, (FONT_SIZE + 12)  as i32, Color::YELLOW ); }

        let help = "LMB paint   RMB erase   Wheel brush size   Space pause   C clear";
        let y = d.get_screen_height() as i32 - MARGIN as i32 - FONT_SIZE as i32;
        d.draw_rectangle(0 , y - 6,d.measure_text(help,FONT_SIZE as i32 ) + 2 * MARGIN as i32, (FONT_SIZE + 12) as i32, Color{r:0,g:0,b:0,a:120} ) ;
        d.draw_text(help , MARGIN as i32, y, FONT_SIZE as i32, Color{r:220, g:220, b:220, a:255} ) ;
    }

    pub fn draw_brush_outline(d: &mut RaylibDrawHandle, ui: UiState, grid: &Grid) {
        if is_mouse_over_ui(d) {
            return;
        }

        let cell_size = d.get_screen_width() as f32 / grid.width as f32;
        d.draw_circle_lines_v(
            d.get_mouse_position(),
            (ui.brush_radius as f32 + 0.5) * cell_size,
            Color::new(255, 255, 255, 140),
        );


    }
} // namespace


impl UiState {
    pub fn new() -> Self {
        UiState {
            selected: ElementId::Sand,
            brush_radius: 3,
            paused: false
        }
    }

        pub fn handle_ui_input(&mut self, rl: &RaylibHandle, grid: &mut Grid) {
            let number_keys = [
                KeyboardKey::KEY_ZERO, KeyboardKey::KEY_ONE, KeyboardKey::KEY_TWO,
                KeyboardKey::KEY_THREE, KeyboardKey::KEY_FOUR, KeyboardKey::KEY_FIVE,
                KeyboardKey::KEY_SIX, KeyboardKey::KEY_SEVEN, KeyboardKey::KEY_EIGHT,
                KeyboardKey::KEY_NINE,
            ];

            for (slot, &key) in number_keys.iter().enumerate().take(PALETTE_SIZE as usize) {
                if rl.is_key_pressed(key) {
                    self.selected = palette_element(slot as u8)
                }
            }


            if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                for slot in 0..PALETTE_SIZE {
                    if palette_button(slot).check_collision_point_rec(rl.get_mouse_position()) {
                        self.selected = palette_element(slot)
                    }
                }
            }
            let wheel = rl.get_mouse_wheel_move();
            if wheel > 0.0 {
                self.brush_radius = self.brush_radius.saturating_add(1).min(MAX_BRUSH_RADIUS);
            } else if wheel < 0.0 {
                self.brush_radius = self.brush_radius.saturating_sub(1).max(1);
            }

            if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
                self.paused = !self.paused;
            }
            if rl.is_key_pressed(KeyboardKey::KEY_C) {
                grid.clear();
            }
        }


    pub fn draw_ui(&self, d: &mut RaylibDrawHandle, grid: &Grid) {
        ui::draw_palette(*self, d);
        ui::draw_hud(*self, d);
        ui::draw_brush_outline(d, *self, grid);
                    }
}


