// TODO: Limit the amount of tiles that can be shown.

use iced::widget::{pin, responsive, stack};
use iced::{Element, Task};

use crate::app::LaunchState;
use crate::config::AppEntry;
use crate::ui::tile::{self, TileState, TileView};

pub const SPACING: f32 = 24.0;
pub const TILE_SCALING: f32 = 0.75;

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

    pub fn get_apps(&self) -> &Vec<AppEntry> {
        &self.apps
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
            let tiles = self
                .apps
                .iter()
                .enumerate()
                .filter(|(index, _)| {
                    let pos =
                        get_tile_x_position(size.width, self.focused, *index, self.apps.len());
                    let scaling = tile_scaling_by_offset(
                        offset_from_focused(self.focused, *index, self.apps.len()).unsigned_abs(),
                    );
                    pos > 0.0 && pos < size.width - tile::WIDTH * scaling
                })
                .map(|(index, app)| {
                    let tile_state = if launch_state_index == Some(index) {
                        match launch_state {
                            LaunchState::Launching(_) => {
                                let glyph =
                                    LOADING_SPINNER_FRAMES[frame % LOADING_SPINNER_FRAMES.len()];
                                TileState::Launching(glyph)
                            }
                            LaunchState::Running(_) => TileState::Running,
                            _ => TileState::Idle,
                        }
                    } else {
                        TileState::Idle
                    };
                    let offset =
                        offset_from_focused(self.focused, index, self.apps.len()).unsigned_abs();
                    let tile_scaling = tile_scaling_by_offset(offset);
                    let tile_view = TileView {
                        focused: index == self.focused,
                        tile_state,
                        scaling: tile_scaling,
                    };
                    pin(tile::view(app, tile_view))
                        .x(get_tile_x_position(
                            size.width,
                            self.focused,
                            index,
                            self.apps.len(),
                        ))
                        .y(0)
                        .into()
                });

            stack(tiles).into()
        })
        .height(tile::HEIGHT)
        .into()
    }
}

fn tile_scaling_by_offset(offset: usize) -> f32 {
    TILE_SCALING.powi(offset as i32)
}

/// Gets the tiles x position in the carousel.
fn get_tile_x_position(width: f32, focused: usize, tile: usize, total: usize) -> f32 {
    let offset = offset_from_focused(focused, tile, total);
    let non_focused_offset = get_tile_position_offset(offset);
    let base_offset = (width / 2.0) - (tile::WIDTH / 2.0);
    base_offset + non_focused_offset
}

/// Gets the position of a tile based on its offset from focused tile.
fn get_tile_position_offset(offset: isize) -> f32 {
    if offset == 0 {
        return 0.0;
    }
    let mut non_focused_offset = 0.0;
    for i in 0..offset.unsigned_abs() {
        let prev_scaling = tile_scaling_by_offset(i);
        if offset.is_positive() {
            non_focused_offset += SPACING * prev_scaling + tile::WIDTH * prev_scaling;
        } else {
            non_focused_offset -=
                SPACING * prev_scaling + tile::WIDTH * tile_scaling_by_offset(i + 1);
        }
    }

    non_focused_offset
}

/// Calculates the the tiles distance to the focused tile in the carousel.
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
    fn spacing_equal_on_both_side_of_focused() {
        let tiles_checked: isize = 10;
        for i in 1..tiles_checked {
            let scaling = tile_scaling_by_offset(i.unsigned_abs());
            let l = get_tile_position_offset(-i);
            let r = get_tile_position_offset(i);
            println!("{scaling} {l} {r}");
            let r_spacing = r
                - get_tile_position_offset(i - 1)
                - tile::WIDTH * tile_scaling_by_offset(i.unsigned_abs() - 1);
            let l_spacing = l.abs() - get_tile_position_offset(1 - i).abs() - tile::WIDTH * scaling;
            println!("{l_spacing}, {r_spacing}");
            assert!((l_spacing - r_spacing).abs() < 0.1);
        }
    }

    #[test]
    fn tile_x_position_offset_1_right_is_correct() {
        assert_eq!(get_tile_position_offset(1), tile::WIDTH + SPACING);
    }

    #[test]
    fn tile_x_position_offset_2_right_is_correct() {
        assert_eq!(
            get_tile_position_offset(2),
            tile::WIDTH + SPACING + tile_scaling_by_offset(1) * (tile::WIDTH + SPACING)
        );
    }

    #[test]
    fn tile_x_position_offset_1_left_is_correct() {
        assert_eq!(
            get_tile_position_offset(-1),
            -(tile::WIDTH * tile_scaling_by_offset(1) + SPACING)
        );
    }

    #[test]
    fn tile_x_position_offset_2_left_is_correct() {
        assert_eq!(
            get_tile_position_offset(-2),
            -(tile::WIDTH * tile_scaling_by_offset(1) + SPACING)
                - (tile::WIDTH * tile_scaling_by_offset(2) + (SPACING * tile_scaling_by_offset(1)))
        );
    }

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
