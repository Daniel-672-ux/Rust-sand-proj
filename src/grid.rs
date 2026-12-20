use std::cmp::max;
use rand::random;
use raylib::ffi::abs;
use crate::elements;
use crate::elements::{element_def, Element, ElementId};

#[derive(Default, Copy, Clone)]
pub struct Cell {
    ElementId: ElementId,
    shade : u8,
    life : u8,
    curr_step : u8,
    lastDisplaced: u8
}

pub struct Grid{
    width: u32,
    height: u32,


    curr_step : u8,
    cell :  Vec<Cell>,
    frame : u8,

}

impl Grid {
    pub fn new(width: u32, height: u32) -> Self {
        let length = width * height;

        let mut cells = Vec::with_capacity(length as usize);

        for _ in 0..length {
            cells.push(Cell::default());
        }
        Grid {
            width,
            height,
            curr_step: 0,       // Start at generation 0
            cell: cells,
            frame: 0,

        }
    }
    pub fn get_width(&self) -> u32 {
        self.width
    }
    pub fn get_height(&self) -> u32 {
        self.height
    }
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
    }
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.get_cell_type_at(self.get_index(x as u32, y as u32)) == &ElementId::Empty
    }

    pub fn get_cell <'a>(&'a mut self, i: usize) ->&'a mut ElementId {
        &mut self.cell[i].ElementId
    }

    //sets the element type and stats to be used
    pub fn set (&mut self, x : i32, y : i32,  element: ElementId ) {
        if self.in_bounds(x, y) == false {return}
        let mut c = self.cell[self.get_index(x as u32, y as u32)];
        c.ElementId = element;
        c.shade =  random();


        let def: &Element = element_def(element);
        if def.lifetime_max == 0 {c.life = def.lifetime_max}
        else {c.life = def.lifetime_min + rand::random::<u8>() % (def.lifetime_max - def.lifetime_min + 1)}
    }
    //Builds a circle out of the chosen element
    pub fn paint_circle(&mut self, cx : i32, cy: i32, radius: i32, element: ElementId) {
        for dy in -radius..radius {
            for dx in -radius..radius {
                if dx * dx + dy * dy > radius * radius { continue; }
                if element == ElementId::Empty || self.is_empty(cx + dy, cy + dy)
                    { self.set(cx + dy, cy + dy, element); }
            }
        }
    }
    //Uses Circles to draw a line of chosen element
    pub fn paint_line(&mut self, x0:i32, y0:i32, x1: i32, y1: i32, radius: i32,  element: ElementId) {
        let length = max((x1-x0).abs(), (y1-y0).abs());
        let spacing = max(1, radius / 2);
        let stamps = max(1, length / spacing);
        for i in 0..=stamps{
            let x = x0 +(x1-x0) * i / stamps;
            let y = y0 +(y1-y0) * i / stamps;
            self.paint_circle(x, y, radius, element);
        }
    }
    //used to clear grid
    pub fn clear(&mut self) {
        for c in &mut self.cell {
            *c = Cell::default();
        }
    }



    pub fn get_curr_step(&self) -> u8 {
        self.curr_step
    }
    pub fn increment_curr_step(&mut self) {
        self.curr_step += 1;
    }

    pub fn update_cell(&mut self, i: usize) {
        self.cell[i].curr_step = self.curr_step;
    }
    pub fn get_cell_type_at(&self, i: usize) -> &ElementId {
        &self.cell[i].ElementId
    }
    pub fn get_index(&self, x: u32, y: u32) -> usize {
        (x + (y * self.width)) as usize
    }


}