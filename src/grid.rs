
use crate::elements;
use crate::elements::{Element, ElementId};

#[derive(Default)]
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
    
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.get_cell_type_at(self.get_index(x as u32, y as u32)) == &ElementId::Empty
    }
}