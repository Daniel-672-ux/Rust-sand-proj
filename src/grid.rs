
use std::cmp::max;

use rand::random;
use crate::elements::{element_def, Element, ElementId, Movement};

#[derive(Default, Copy, Clone)]
pub struct Cell {
    pub element_id: ElementId,
    pub shade : u8,
    pub life : u8,
    curr_step : u8,
    last_displaced: u8
}
#[derive( Clone, )]
pub struct Grid{
    pub width: u32,
    pub height: u32,


    pub curr_step : u8,
    pub cell :  Vec<Cell>,
    pub frame : u8,

}

pub fn chance(out_of_256: u8) -> bool {
    random::<u8>() < out_of_256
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

    //grid size and space functions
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
    //Random chance functions
    pub fn coin_flip() -> bool {
        random::<bool>()
    }

    //getter functions for cells and simulation

    pub fn get_cell(&mut self, i: usize) -> &mut Cell {
        &mut self.cell[i]
    }
    pub fn get_curr_step(&self) -> u8 {
        self.curr_step
    }
    pub fn increment_curr_step(&mut self) {
        self.curr_step += 1;
    }
    pub fn get_cell_at(&self, x: u32, y: u32) -> Cell {
        let i = self.get_index(x, y);
        self.cell[i]
    }
    pub fn get_cell_type_at(&self, i: usize) -> &ElementId {
        &self.cell[i].element_id
    }
    pub fn get_index(&self, x: u32, y: u32) -> usize {
        (x + (y * self.width)) as usize
    }

    //functions for movement and swaps
    pub fn can_move_into(&mut self, mover: ElementId, to_x: i32, to_y: i32) -> bool {
        if !self.in_bounds(to_x, to_y) { return false; }
        let target: Cell = *self.get_cell(self.get_index(to_x as u32, to_y as u32));
        if target.element_id == ElementId::Empty { return true; }
        if element_def(mover).movement == Movement::Gas { return false; }


        if target.last_displaced == self.frame { return false; }
        let targetdef: Element = *element_def(target.element_id);
        let fluid: bool = targetdef.movement == Movement::Gas || targetdef.movement == Movement::Liquid;
        fluid && element_def(mover).density > targetdef.density
    }
    pub fn swap_cells(&mut self, x: i32, y: i32, to_x: i32, to_y: i32) {
        let idx = self.get_index(x as u32, y as u32);
        let to_idx = self.get_index(to_x as u32, to_y as u32);

        self.cell.swap(idx, to_idx);

        let displaced = &mut self.cell[idx];
        if displaced.element_id != ElementId::Empty { displaced.last_displaced = self.frame }
    }
    pub fn try_move(&mut self, x: i32, y: i32, to_x: i32, to_y: i32) -> bool {
        if !self.can_move_into(self.get_cell_at(x as u32, y as u32, ).element_id, to_x, to_y) { return false }
        self.swap_cells(x, y, to_x, to_y);
        true
    }
    pub fn try_sideways(&mut self, x: i32, y: i32, dir: i32, reach: i32) -> bool {
        let mover: ElementId = self.get_cell_at(x as u32, y as u32).element_id;
        let mut target_x = x;
        let mut i = 1;
        while i <= reach && self.can_move_into(mover, x + dir * i, y) {
            target_x = x + dir * i;
            i += 1;
        }
        if target_x == x { return false; }
        self.swap_cells(x, y, target_x, y);
        true
    }

    //Drawing functions

    //sets the element type and stats to be used
    pub fn set(&mut self, x: i32, y: i32, element: ElementId) {
        if self.in_bounds(x, y) == false { return }
        let idx = self.get_index(x as u32, y as u32);
        let c = &mut self.cell[idx];
        c.element_id = element;
        c.shade = random();
        c.curr_step = self.frame;


        let def: &Element = element_def(element);
        if def.lifetime_max == 0 { c.life = def.lifetime_max } else { c.life = def.lifetime_min + random::<u8>() % (def.lifetime_max - def.lifetime_min + 1) }
    }
    //Builds a circle out of the chosen element
    pub fn paint_circle(&mut self, cx: i32, cy: i32, radius: i32, element: ElementId) {
        for dy in -radius..radius {
            for dx in -radius..radius {
                if dx * dx + dy * dy > radius * radius { continue; }
                if element == ElementId::Empty || self.is_empty(cx + dx, cy + dy)
                { self.set(cx + dx, cy + dy, element); }
            }
        }
    }
    //Uses Circles to draw a line of chosen element
    pub fn paint_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, radius: i32, element: ElementId) {
        let length = max((x1 - x0).abs(), (y1 - y0).abs());
        let spacing = max(1, radius / 2);
        let stamps = max(1, length / spacing);
        for i in 0..=stamps {
            let x = x0 + (x1 - x0) * i / stamps;
            let y = y0 + (y1 - y0) * i / stamps;
            self.paint_circle(x, y, radius, element);
        }
    }
    //used to clear grid
    pub fn clear(&mut self) {
        for c in &mut self.cell {
            *c = Cell::default();
        }
    }

    //Update functions
    pub fn update_cell(&mut self, i: usize) {
        self.cell[i].curr_step = self.curr_step;
    }
    pub fn update_powder(&mut self, x: i32, y: i32) {
        if self.try_move(x, y, x, y + 1) { return; }
        let dir = if Self::coin_flip() { 1 } else { -1 };
        if self.try_move(x, y, x + dir, y + 1) { return; }
        self.try_move(x, y, x - dir, y + 1);
    }
    pub fn update_liquid(&mut self, x: i32, y: i32) {
        if self.try_move(x, y, x, y + 1) { return; }
        let dir = if Self::coin_flip() { 1 } else { -1 };
        if self.try_move(x, y, x + dir, y + 1) { return; }
        if self.try_move(x, y, x - dir, y + 1) { return; }
        let reach: i32 = element_def(self.get_cell_at(x as u32, y as u32).element_id).dispersion as i32;
        if self.try_sideways(x, y, dir, reach) { return; }
        self.try_sideways(x, y, -dir, reach);
    }
    pub fn update_gas(&mut self, x: i32, y: i32) {
        let wobble: i32 = (random::<u8>() % 3) as i32 - 1;
        if self.try_move(x, y, x + wobble, y - 1) { return; }

        let dir = if Self::coin_flip() { 1 } else { -1 };
        if self.try_move(x, y, x + dir, y - 1) { return; }
        if self.try_move(x, y, x - dir, y - 1) { return; }

        let reach: i32 = element_def(self.get_cell_at(x as u32, y as u32).element_id).dispersion as i32;
        if self.try_sideways(x, y, dir, reach) { return; }
        self.try_sideways(x, y, -dir, reach);
    }

    pub fn update_lifetime(&mut self, x: i32, y: i32) -> bool {
        let c =  self.get_index(x as u32, y as u32);
        let def : Element = *element_def(self.cell[c].element_id);
        if def.lifetime_max == 0 { return false; }
        if self.cell[c].life > 0 {
            self.cell[c].life -= 1;
            return false;
        }
        self.set(x, y, def.decays_into);
        true
    }
    pub fn update_burning(&mut self, x: i32, y: i32) -> bool {
        for dy in -1..=1{
            for dx in -1..=1 {
                let nx = x + dx;
                let ny = y + dy;
                if dx == 0 && dy == 0 || !self.in_bounds(nx, ny) { continue; }

                let neighbor : &Element = element_def(self.get_cell(self.get_index(nx as u32, ny as u32)).element_id);
                if neighbor.extinguishes{
                    let self_def = element_def(self.get_cell_at(x as u32, y as u32).element_id);
                    self.set(x, y, self_def.decays_into);
                    return true;
                }

                if neighbor.flammability > 0 && chance(neighbor.flammability) {
                    self.set(nx,ny, neighbor.burns_into)
                }
            }
        }
        false
    }
    pub fn update_emission(&mut self, x: i32, y: i32) {
        let def = element_def(self.get_cell_at(x as u32, y as u32).element_id);
        if def.emit_chance == 0 || !chance(def.emit_chance) {return;}

        let ex = x + (random::<i32>() % 3) -1;
        if self.is_empty(ex, y - 1i32){ self.set(ex, (y - 1), def.emits)}
    }


    //frame step function, advances the simulation
    pub fn step(&mut self) {
        self.frame = self.frame.wrapping_add(1);

        let left_right: bool = Self::coin_flip();
        for y in (0..self.height).rev() {
            for i in 0..self.width  {
                let x = if left_right { self.width - i - 1 } else { i };
                let idx = self.get_index(x, y);
                if self.cell[idx].element_id == ElementId::Empty || self.cell[idx].curr_step == self.frame {
                    continue;
                }
                self.cell[idx].curr_step = self.frame;

                if self.update_lifetime(x as i32, y as i32) {continue;}
                if element_def(self.cell[idx].element_id).ignites && self.update_burning(x as i32,y as i32) {continue;}
                self.update_emission(x as i32,y as i32);

                let element = element_def(self.cell[idx].element_id);
                match element.movement {
                    Movement::None => {}
                    Movement::Powder => self.update_powder(x as i32, y as i32),
                    Movement::Liquid => self.update_liquid(x as i32, y as i32),
                    Movement::Gas => self.update_gas(x as i32, y as i32),
                }
            }
        }
    }
}



