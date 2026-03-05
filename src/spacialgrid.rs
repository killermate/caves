use macroquad::prelude::Vec2;

type Cell = (i32, i32);

pub struct SpatialGrid {
    cell_size: f32,
    cells:HashMap <Cell, Vec<Vec2>>,
}

impl SpatialGrid {
    fn cell(&self, pos: Vec2) -> Cell {
        (
            (pos.x / self.cell_size).floor() as i32,
            (pos.y / self.cell_size).floor() as i32,
        )
    }
}