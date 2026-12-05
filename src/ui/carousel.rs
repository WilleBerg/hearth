use iced::widget::{pin, responsive, stack};
use iced::{Element, Task};
use log::{info};

use crate::app::LaunchState;
use crate::config::AppEntry;
use crate::ui::tile::{self, TileState, TileView};

pub const SPACING: f32 = 24.0;
pub const TILE_SCALING: f32 = 0.25;
pub const MAX_VISIBLE_TILES: usize = 5;

const LOADING_SPINNER_FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

pub struct Carousel {
    apps: Vec<AppEntry>,
    focused: usize,
}

impl Carousel {
    pub fn new(apps: Vec<AppEntry>) -> Self {
        Self { apps, focused: 0 }
    }

    pub fn focused_app(&self) -> Option<&AppEntry> {
        self.apps.get(self.focused)
    }

    pub fn focused_index(&self) -> usize {
        self.focused
    }

    pub fn navigate<Message: 'static>(&mut self, direction: Direction) -> Task<Message> {
        self.focused = next_index(self.focused, direction, self.apps.len());
        Task::none()
    }

    pub fn view<'a, Message: 'a>(
        &'a self,
        launch_state: &'a LaunchState,
        frame: usize,
    ) -> Element<'a, Message> {
        responsive(move |size| {
            let launch_state_index = launch_state.get_index();
            let max_tiles = get_max_fitting_tiles(size.width, tile::WIDTH);
            info!("MAX TILES: {max_tiles}");
            let tiles = self.apps
                .iter()
                .enumerate()
                .filter(|(index, _)|
                    !(offset_from_focused(self.focused, *index, self.apps.len()).unsigned_abs() >= (max_tiles))
                )
                .map(|(index, app)| {
                let tile_state = if launch_state_index == Some(index) {
                    match launch_state {
                        LaunchState::Launching(_) => {
                            let glyph = LOADING_SPINNER_FRAMES[frame % LOADING_SPINNER_FRAMES.len()];
                            TileState::Launching(glyph)
                        }
                        LaunchState::Running(_) => TileState::Running,
                        _ => TileState::Idle,
                    }
                } else {
                    TileState::Idle
                };
                let offset = offset_from_focused(self.focused, index, self.apps.len()).unsigned_abs();
                let tile_scaling = tile_scaling_by_offset(offset);
                let tile_view = TileView {
                    focused: index == self.focused,
                    tile_state,
                    scaling: tile_scaling,
                };
                pin(tile::view(app, tile_view))
                    .x(get_tile_x_position(size.width, self.focused, index, self.apps.len()))
                    .y(0)
                    .into()
            });

            stack(tiles).into()
        }).height(tile::HEIGHT).into()

    }
}

fn tile_scaling_by_offset(offset: usize) -> f32 {
    1.0 - TILE_SCALING * offset as f32
}

fn get_max_fitting_tiles(width: f32, tile_width: f32) -> usize {
    let mut counter = 0;
    let mut half_width = width / 2.0;
    loop {
        half_width -= tile_width * tile_scaling_by_offset(counter);
        if half_width >= 0.0 && counter <= MAX_VISIBLE_TILES {
            counter += 1;
        } else {
            break;
        }
    }
    counter

}

fn get_tile_x_position(width: f32, focused: usize, tile: usize, total: usize) -> f32 {
    let offset = offset_from_focused(focused, tile, total);
    let non_focused_offset = get_tile_position_offset(offset);
    let base_offset = (width / 2.0) 
      - (tile::WIDTH / 2.0);
    base_offset + non_focused_offset
}

fn get_tile_position_offset(offset: isize) -> f32 {
    if offset == 0 {return 0.0}
    let mut non_focused_offset = 0.0;
    if offset.is_positive() {
        for i in 0..offset.unsigned_abs() {
            let scaling = tile_scaling_by_offset(i);
            info!("POSITIVE: Placing {i} offset is {offset}, scaling is {scaling}");
            non_focused_offset += (SPACING + tile::WIDTH) * scaling;
        }
    } else {
        for i in 0..offset.unsigned_abs() {
            let scaling = tile_scaling_by_offset(i + 1);
            info!("NEGATIVE: Placing {i} offset is {offset}, scaling is {scaling}");
            non_focused_offset -= (SPACING * (scaling + 0.25)) + (tile::WIDTH) * scaling;
        }
    }
    non_focused_offset
}

fn offset_from_focused(focused: usize, tile: usize, total: usize) -> isize {
    if total == 0 {
        return 0;
    }
    let distance = (total + tile - focused) % total;
    let distance: isize = distance
        .try_into()
        .expect("Carousel should never be large enough for this to cause issues.");
    let total: isize = total 
        .try_into()
        .expect("Carousel should never be large enough for this to cause issues.");

    if distance > total / 2 {
        distance - total
    } else {
        distance
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

fn next_index(current: usize, direction: Direction, total: usize) -> usize {
    match direction {
        Direction::Left => (current + total - 1) % total,
        Direction::Right => (current + 1) % total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_from_focused_right_correct_distance_and_dir() {
        assert_eq!(offset_from_focused(0, 3, 10), 3);
    }

    #[test]
    fn offset_from_focused_left_correct_distance_and_dir() {
        assert_eq!(offset_from_focused(3, 0, 10), -3);
    }

    #[test]
    fn offset_from_focused_right_goes_around() {
        assert_eq!(offset_from_focused(9, 1, 10), 2);
    }

    #[test]
    fn offset_from_focused_right_goes_around_rev() {
        assert_eq!(offset_from_focused(1, 9, 10), -2);
    }

    #[test]
    fn offset_from_focused_one_tile() {
        assert_eq!(offset_from_focused(0, 0, 1), 0);
    }

    #[test]
    fn right_advances_by_one() {
        assert_eq!(next_index(2, Direction::Right, 7), 3);
    }

    #[test]
    fn left_retreats_by_one() {
        assert_eq!(next_index(2, Direction::Left, 7), 1);
    }

    #[test]
    fn right_wraps_from_last_to_first() {
        assert_eq!(next_index(6, Direction::Right, 7), 0);
    }

    #[test]
    fn left_wraps_from_first_to_last() {
        assert_eq!(next_index(0, Direction::Left, 7), 6);
    }

    #[test]
    fn single_item_stays_put() {
        assert_eq!(next_index(0, Direction::Right, 1), 0);
        assert_eq!(next_index(0, Direction::Left, 1), 0);
    }
}
