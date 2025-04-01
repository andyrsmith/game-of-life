use wasm_bindgen::prelude::*;

#[repr(u8)]
#[wasm_bindgen]
#[derive(Clone, Eq, PartialEq, Copy, Debug)]
pub enum Cell {
    DEAD= 0,
    HOST= 1,
    VIRUS=2,
}

#[wasm_bindgen]
pub struct Universe {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
}

#[wasm_bindgen]
impl Universe {
    pub fn new() -> Universe {
        let width = 64;
        let height = 64;
        let cells = (0..width * height)
            .map(|_i| {
                if js_sys::Math::random() < 0.5 {
                    Cell::DEAD
                } else {
                    Cell::HOST
                }
            })
            .collect();

        Universe {
            width,
            height,
            cells,
        }
    }
    pub fn tick(&mut self) {
        let mut next_cells = self.cells.clone();

        for row in 0..self.height {
            for column in 0..self.width {
                let idx = self.get_index(row, column);
                let cell = self.cells[idx];
                let count = self.get_neighbor_count(row, column);

                let next_cell = match(cell, count) {
                    (Cell::HOST, x) if x < 2 => Cell::DEAD,
                    (Cell::HOST, x) if x == 2 || x == 3 => Cell::HOST,
                    (Cell::HOST, x) if x > 3 => Cell::DEAD,
                    (Cell::DEAD, x) if x == 3 => Cell::HOST,
                    (otherwise, _) => otherwise
                };
                
                next_cells[idx]= next_cell;
            }
        }

        self.cells = next_cells;
    }

    pub fn get_neighbor_count(&self, row: u32, col: u32) -> u8 {
        let mut count = 0;
        for delta_row in [self.height - 1, 0, 1].iter().cloned() {
            for delta_col in [self.width - 1, 0, 1].iter().cloned() {
                if delta_row == 0 && delta_col == 0 {
                    continue
                }

                let neighbor_row = (delta_row + row) % self.height;
                let neighbor_col = (delta_col + col) % self.width;
                let neighbor_idx = self.get_index(neighbor_row, neighbor_col);
                count += self.cells[neighbor_idx] as u8;
            }
        }
        count
    }

    pub fn get_width(&self) -> u32 {
        self.width
    }

    pub fn get_height(&self) -> u32 {
        self.height
    }

    pub fn get_cells(&self) -> *const Cell {
        self.cells.as_ptr()
    }

    pub fn get_index(&self, row: u32, column: u32) -> usize {
        (row * self.width + column) as usize
    }
}


#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}
