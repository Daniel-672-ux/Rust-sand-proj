
use raylib;
use raylib::ffi::{Color, DrawTexturePro, PixelFormat, Rectangle, Texture, TextureFilter, UpdateTexture, Vector2};
use raylib::prelude::Texture2D;
use raylib::{RaylibHandle, RaylibThread};
use raylib::core::texture::Image;
use raylib::texture::RaylibTexture2D;
use crate::elements;
use crate::elements::{element_def,};
use crate::grid::{Cell, Grid};


fn hash(mut v: i32) -> i32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846ca68bu32.cast_signed());
    v ^= v >> 16;
    v
}


pub struct Renderer{
    pub pixels : Vec<Color>,
    frame : u32,
    pub texture : Texture2D,
    rl :RaylibHandle,
    thread : RaylibThread,
}


impl Renderer{
    pub fn new(mut rl: RaylibHandle, thread: RaylibThread, grid: &Grid) -> Self{
        let width = grid.width;
        let height = grid.height;

        let  pixels : Vec<Color> = vec![Color::BLACK; (width * height) as usize];

        let mut image = Image::gen_image_color(width as i32 , height as i32, Color::BLACK);
        image.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8);

        let  texture = rl
            .load_texture_from_image(&thread, &image)
            .expect("Failed to load texture from image");

        texture.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_POINT);

        Self{pixels, texture, frame: 0, rl, thread}
    }
    // renderer should automatically drop through raylibhandle drop functions


    pub fn cell_color(&mut self, grid: &Grid, x:i32, y:i32) -> Color{
        let c : Cell = grid.get_cell_at(x as u32,y as u32);
        let def : elements::Element = *element_def(c.element_id);
        if def.color_jitter == 0 { return def.color;}

        let shade: i32 = if def.flickers {
            (hash(y * grid.width as i32 + x) ^ hash(self.frame as i32)) & 0xFF
        } else {
            c.shade as i32
        };
        let offset = (shade as i32 - 128) * def.color_jitter as i32 / 128;

        Color {
            r: (def.color.r as i32 + offset).clamp(0, 255) as u8,
            g: (def.color.g as i32 + offset).clamp(0, 255) as u8,
            b: (def.color.b as i32 + offset).clamp(0, 255) as u8,
            a: def.color.a,
        }
    }

    pub fn draw(&mut self, grid: &Grid, dest: Rectangle) {
        for y in 0..grid.height{
            for x in 0..grid.width{
                self.pixels[(y * grid.width + x) as usize] = self.cell_color(&grid, x as i32, y as i32);
            }
        }
        let bytes : Vec<u8> = self
            .pixels
            .iter()
            .flat_map(|c|[c.r, c.g, c.b, c.a])
            .collect();
    self.texture.update_texture(&bytes).expect("TODO: panic message");
    self.frame += 1;
    let src : Rectangle =Rectangle {x:0.0 ,
        y:0.0,
        width: grid.width as f32,
        height: grid.height as f32
    };
    unsafe {
        DrawTexturePro(*self.texture, src, dest,  Vector2::new(0.0, 0.0) , 0.0, Color::WHITE)
    }
    }
}

