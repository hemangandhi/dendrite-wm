use smithay::backend::input::{InputBackend, InputEvent, KeyState, KeyboardKeyEvent};
use smithay::input::keyboard::{Keysym, KeysymHandle, ModifiersState};
use smithay::utils::{Logical, Size};

#[derive(Clone, Copy, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResizeType {
    Grow,
    Shrink,
    NextSize,
}

// TODO: store the configuration of what this is somewhere else.
const SIZES_LIST: [f32; 4] = [0.3, 0.5, 0.7, 1.0];
const RESIZE_STEP_SIZE: f32 = 0.1;

impl ResizeType {
    pub fn apply_to_size(
        self,
        child_size: Size<i32, Logical>,
        container_size: Size<i32, Logical>,
        direction: Direction,
    ) -> Size<i32, Logical> {
        let child_ratio = match direction {
            Direction::Up | Direction::Down => (child_size.h as f32) / (container_size.h as f32),
            Direction::Left | Direction::Right => (child_size.w as f32) / (container_size.w as f32),
        };
        let new_ratio = match self {
            ResizeType::NextSize => *SIZES_LIST
                .iter()
                .filter(|s| child_ratio < **s)
                .next()
                .unwrap_or(&SIZES_LIST[0]),
            ResizeType::Shrink => (child_ratio - RESIZE_STEP_SIZE).max(0.0),
            ResizeType::Grow => (child_ratio + RESIZE_STEP_SIZE).min(1.0),
        };
        match direction {
            Direction::Up | Direction::Down => {
                Size::new(child_size.w, ((container_size.h as f32) * new_ratio) as i32)
            }
            Direction::Left | Direction::Right => {
                Size::new(((container_size.w as f32) * new_ratio) as i32, child_size.h)
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    MoveFocus(Direction),
    MoveNode(Direction),
    Resize(Direction, ResizeType),
    MakeInnerTree,
    CloseWindow,
    Spawn,
}

impl Action {
    pub fn from_key_event<I: InputBackend>(
        event: &InputEvent<I>,
        mods: &ModifiersState,
        keysym: KeysymHandle,
    ) -> Option<Self> {
        let InputEvent::Keyboard { event } = event else {
            return None;
        };
        if !(event.state() == KeyState::Pressed) || !mods.alt {
            return None;
        }
        match keysym.raw_latin_sym_or_raw_current_sym() {
            Some(Keysym::Return) => Some(Action::Spawn),
            Some(Keysym::q) => Some(Action::CloseWindow),
            Some(Keysym::h) => {
                if mods.ctrl {
                    Some(Action::MoveNode(Direction::Left))
                } else if mods.shift {
                    Some(Action::Resize(Direction::Left, ResizeType::Shrink))
                } else {
                    Some(Action::MoveFocus(Direction::Left))
                }
            }
            Some(Keysym::j) => {
                if mods.ctrl {
                    Some(Action::MoveNode(Direction::Down))
                } else if mods.shift {
                    Some(Action::Resize(Direction::Down, ResizeType::Grow))
                } else {
                    Some(Action::MoveFocus(Direction::Down))
                }
            }
            Some(Keysym::k) => {
                if mods.ctrl {
                    Some(Action::MoveNode(Direction::Up))
                } else if mods.shift {
                    Some(Action::Resize(Direction::Up, ResizeType::Shrink))
                } else {
                    Some(Action::MoveFocus(Direction::Up))
                }
            }
            Some(Keysym::l) => {
                if mods.ctrl {
                    Some(Action::MoveNode(Direction::Right))
                } else if mods.shift {
                    Some(Action::Resize(Direction::Right, ResizeType::Grow))
                } else {
                    Some(Action::MoveFocus(Direction::Right))
                }
            }
            Some(Keysym::semicolon) => Some(Action::MakeInnerTree),
            Some(Keysym::r) => Some(Action::Resize(
                if mods.shift {
                    Direction::Down
                } else {
                    Direction::Right
                },
                ResizeType::NextSize,
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod test {
    use super::Direction;
    use super::ResizeType;

    use smithay::utils::{Logical, Size};

    #[test]
    fn test_shrink_vertical() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(10, 10), test_container, Direction::Up),
            Size::new(10, 0)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(10, 10), test_container, Direction::Down),
            Size::new(10, 0)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(20, 20), test_container, Direction::Up),
            Size::new(20, 10)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(20, 20), test_container, Direction::Down),
            Size::new(20, 10)
        );
    }

    #[test]
    fn test_grow_vertical() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(10, 0), test_container, Direction::Up),
            Size::new(10, 10)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(10, 0), test_container, Direction::Down),
            Size::new(10, 10)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(20, 10), test_container, Direction::Up),
            Size::new(20, 20)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(20, 10), test_container, Direction::Down),
            Size::new(20, 20)
        );
    }

    #[test]
    fn test_shrink_horizontal() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(10, 10), test_container, Direction::Left),
            Size::new(0, 10)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(10, 10), test_container, Direction::Right),
            Size::new(0, 10)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(20, 20), test_container, Direction::Left),
            Size::new(10, 20)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(20, 20), test_container, Direction::Right),
            Size::new(10, 20)
        );
    }

    #[test]
    fn test_grow_horizontal() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(0, 10), test_container, Direction::Left),
            Size::new(10, 10)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(0, 10), test_container, Direction::Right),
            Size::new(10, 10)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(10, 20), test_container, Direction::Left),
            Size::new(20, 20)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(10, 20), test_container, Direction::Right),
            Size::new(20, 20)
        );
    }

    #[test]
    fn test_resize_stepping_limits() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(100, 10), test_container, Direction::Left),
            Size::new(100, 10)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(0, 10), test_container, Direction::Right),
            Size::new(0, 10)
        );
        assert_eq!(
            ResizeType::Grow.apply_to_size(Size::new(10, 100), test_container, Direction::Up),
            Size::new(10, 100)
        );
        assert_eq!(
            ResizeType::Shrink.apply_to_size(Size::new(10, 0), test_container, Direction::Down),
            Size::new(10, 0)
        );
    }

    #[test]
    fn test_next_size() {
        let test_container: Size<i32, Logical> = Size::new(100, 100);

        assert_eq!(
            ResizeType::NextSize.apply_to_size(Size::new(100, 10), test_container, Direction::Left),
            Size::new(30, 10)
        );
        assert_eq!(
            ResizeType::NextSize.apply_to_size(Size::new(100, 0), test_container, Direction::Up),
            Size::new(100, 30)
        );
    }
}
