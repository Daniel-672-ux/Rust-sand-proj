use crate::Ui::ui::{Button_Gap, Button_Height, Button_Width, Margin, Max_brush_radius, Palette_Size, palette_button, palette_element};
use crate::elements::ElementId;
use crate::grid::Grid;
use raylib::ffi::KeyboardKey::KEY_SPACE;
use raylib::ffi::{CheckCollisionPointRec, GetMousePosition, GetMouseWheelMove, IsKeyPressed, IsMouseButtonPressed, Rectangle};
use raylib::prelude::KeyboardKey::{KEY_C, KEY_ZERO};
use raylib::prelude::MouseButton::MOUSE_BUTTON_LEFT;
use raylib::prelude::*;
use std::cmp::{max, min};
use std::ffi::c_int;
use std::ffi::CString;
#[derive(Clone, Copy)]
pub struct UiState{
    pub selected : ElementId,
    pub brush_radius : u8,
    pub paused : bool
}


pub unsafe  fn is_mouse_over_ui() -> bool{
    let palette: Rectangle = Rectangle{
        x: Margin as f32,
        y: Margin as f32,
        width: (Palette_Size as f32 *(Button_Width + Button_Gap)as f32),
        height: Button_Height as f32
    };
    return CheckCollisionPointRec(GetMousePosition(), palette)
}
pub mod ui{
    use std::ffi::CString;
    use crate::Ui::{UiState, is_mouse_over_ui};
    use crate::elements::{ElementId, element_def};
    use crate::grid::Grid;
    use raylib::ffi::{DrawCircleLinesV, DrawRectangle, DrawRectangleLinesEx, DrawRectangleRec, DrawText, GetFPS, GetMousePosition, GetScreenHeight, GetScreenWidth, MeasureText, Rectangle};
    use raylib::prelude::Color;
    use raylib::prelude::*;
    use std::os::raw::c_char;

    pub const Max_brush_radius: u8 = 30;

    pub const Button_Width: u8 = 84;
    pub const Button_Height : u8 = 26;
    pub const Button_Gap : u8 = 4;
    pub const Margin : u8 = 10;
    pub const Font_Size : u8 = 16;
    pub const Palette_Size: u8 = ElementId::Count as u8;

    pub fn palette_element(slot: u8) -> ElementId {
        num::FromPrimitive::from_u8(slot).unwrap()
    }

    pub fn palette_name(slot: u8) -> &'static str {
        if slot == 0 { "Eraser"} else { element_def(palette_element(slot)).id }
    }

    pub fn palette_button(slot: u8) -> Rectangle{
        Rectangle{
            x:(Margin as f32 + slot as f32 * (Button_Width as f32 + Button_Gap as f32)) as f32 ,
            y: Margin as f32,
            width: Button_Width as f32,
            height: Button_Height as f32
        }
    }

    pub fn label_color(bg : Color) -> Color{
        let luminance: f32 = 0.299f32 * bg.r as f32 + 0.587f32 * bg.g as f32 + 0.114f32 * bg.b as f32;
        return if luminance > 140.0f32 {Color::BLACK} else {Color::RAYWHITE};
    }

    pub unsafe fn draw_palette(ui : UiState){
        for slot in 0..Palette_Size {
            let r : Rectangle = palette_button(slot);
            let bg : Color = if slot == 0 {Color{r:55, g:55, b:62, a:255}} else {element_def(palette_element(slot)).color};
            DrawRectangleRec(r,bg);

            let selected: bool = palette_element(slot) == ui.selected;
            DrawRectangleLinesEx(r, if selected{3f32} else {1f32}, if selected{Color::RED} else {Color{r:0,g:0,b:0,a:160}});

        }
    }//todo draw text

    pub unsafe fn draw_HUD(ui: UiState){
        let right:i32 = GetScreenWidth()as i32 - Margin as i32;
        let fps = CString::new(format!("FPS: {}", GetFPS())).unwrap();
        DrawText(
            fps.as_ptr() ,
            right - MeasureText(fps.as_ptr(), 20),
            Margin as i32,
            20,
            Color::LIME
        );
        let brush = CString::new(format!("Brush {}", ui.brush_radius)).unwrap();
        DrawText(brush.as_ptr() , right - MeasureText(brush.as_ptr() ,Font_Size as i32), (Margin + 24) as i32, Font_Size as i32, Color::RAYWHITE);

        if ui.paused{ DrawText(c"Paused".as_ptr() ,(right - MeasureText(c"Paused".as_ptr() ,20i32)) as i32,(Margin + 44)as i32, (Font_Size + 12)  as i32, Color::YELLOW ); }

        let help = c"LMB paint   RMB erase   Wheel brush size   Space pause   C clear";
        let y = GetScreenHeight() as i32 - Margin as i32 - Font_Size as i32;
        DrawRectangle(0 , (y - 6),MeasureText(help.as_ptr(),Font_Size as i32 ) + 2 * Margin as i32, (Font_Size + 12) as i32, Color{r:0,g:0,b:0,a:120} ) ;
        DrawText(help.as_ptr() , Margin as i32, y, Font_Size as i32, Color{r:220, g:220, b:220, a:255} ) ;
    }

    pub unsafe fn draw_brush_outline(ui: UiState,grid: &Grid){
        if is_mouse_over_ui(){return;}
        let cell_size: f32 = GetScreenWidth() as f32 / grid.width as f32;
        DrawCircleLinesV(
            GetMousePosition(),
            (ui.brush_radius as f32 + 0.5f32) * cell_size,
            Color{r:255,g:255,b:255,a:140} ) ;


    }
} // namespace


impl UiState{
    pub fn new() -> Self{
        UiState{
            selected: ElementId::Sand,
            brush_radius: 3,
            paused: false
        }
    }



pub unsafe fn handle_ui_input(mut ui: &mut UiState, grid: &mut Grid){
    for slot in 0..min(Palette_Size, 10){
        if IsKeyPressed(KEY_ZERO as c_int + slot as c_int){ui.selected = palette_element(slot) ;}
    }

    if IsMouseButtonPressed(MOUSE_BUTTON_LEFT as c_int){
        for slot in 0..Palette_Size{
            if CheckCollisionPointRec(GetMousePosition(), palette_button(slot)){ui.selected = palette_element(slot) ;}
        }
    }

    let wheel = GetMouseWheelMove();
    if wheel > 0f32 {ui.brush_radius = min(ui.brush_radius + 1, Max_brush_radius)}
    if wheel < 0f32 { ui.brush_radius = max(ui.brush_radius - 1, 0)}

    if IsKeyPressed(KEY_SPACE as c_int){ ui.paused = !ui.paused;}
    if IsKeyPressed(KEY_C as c_int){ grid.clear()}

}



pub unsafe  fn draw_ui(ui: UiState, grid: &Grid){
    ui::draw_palette(ui);
    ui::draw_HUD(ui);
    ui::draw_brush_outline(ui, &grid);
}
}