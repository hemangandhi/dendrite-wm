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

// TODO: figure out a more principled way to manage this.
// This has been empirically found and 1e-3 feels rather high
// (intuitively, though, it is roughly a pixel on a 1080p screen, right?).
const SIZE_EPSILON: f32 = 1.0e-3_f32;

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
                .filter(|s| child_ratio < **s - SIZE_EPSILON)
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

/// Actions that interact with a layout, the contents of a workspace.
#[derive(Clone, Copy, Debug)]
pub enum LayoutAction {
    MoveFocus(Direction),
    MoveNode(Direction),
    Resize(Direction, ResizeType),
    MakeInnerTree,
    CloseWindow,
}

impl LayoutAction {
    pub fn from_key_event<I: InputBackend>(
        event: &InputEvent<I>,
        mods: &ModifiersState,
        keysym: &KeysymHandle,
    ) -> Option<Self> {
        let InputEvent::Keyboard { event } = event else {
            return None;
        };
        if !(event.state() == KeyState::Pressed) || !mods.alt {
            return None;
        }
        match keysym.raw_latin_sym_or_raw_current_sym() {
            Some(Keysym::q) => Some(LayoutAction::CloseWindow),
            Some(Keysym::h) => {
                if mods.ctrl {
                    Some(LayoutAction::MoveNode(Direction::Left))
                } else if mods.shift {
                    Some(LayoutAction::Resize(Direction::Left, ResizeType::Shrink))
                } else {
                    Some(LayoutAction::MoveFocus(Direction::Left))
                }
            }
            Some(Keysym::j) => {
                if mods.ctrl {
                    Some(LayoutAction::MoveNode(Direction::Down))
                } else if mods.shift {
                    Some(LayoutAction::Resize(Direction::Down, ResizeType::Grow))
                } else {
                    Some(LayoutAction::MoveFocus(Direction::Down))
                }
            }
            Some(Keysym::k) => {
                if mods.ctrl {
                    Some(LayoutAction::MoveNode(Direction::Up))
                } else if mods.shift {
                    Some(LayoutAction::Resize(Direction::Up, ResizeType::Shrink))
                } else {
                    Some(LayoutAction::MoveFocus(Direction::Up))
                }
            }
            Some(Keysym::l) => {
                if mods.ctrl {
                    Some(LayoutAction::MoveNode(Direction::Right))
                } else if mods.shift {
                    Some(LayoutAction::Resize(Direction::Right, ResizeType::Grow))
                } else {
                    Some(LayoutAction::MoveFocus(Direction::Right))
                }
            }
            Some(Keysym::semicolon) => Some(LayoutAction::MakeInnerTree),
            Some(Keysym::r) => Some(LayoutAction::Resize(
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

#[derive(Clone, Copy, Debug)]
pub enum WorkspaceAction {
    LayoutAction(LayoutAction),
    FocusWorkspace(u32),
    Spawn,
}

impl WorkspaceAction {
    pub fn from_key_event<I: InputBackend>(
        event: &InputEvent<I>,
        mods: &ModifiersState,
        keysym: &KeysymHandle,
    ) -> Option<Self> {
        let InputEvent::Keyboard { event: inner_event } = event else {
            return None;
        };
        if !(inner_event.state() == KeyState::Pressed) || !mods.alt {
            return None;
        }
        if let Some(inner) = LayoutAction::from_key_event(event, mods, keysym) {
            return Some(WorkspaceAction::LayoutAction(inner));
        }

        match keysym.raw_latin_sym_or_raw_current_sym() {
            Some(Keysym::Return) => Some(WorkspaceAction::Spawn),
            Some(Keysym::_0) => Some(WorkspaceAction::FocusWorkspace(0)),
            Some(Keysym::_1) => Some(WorkspaceAction::FocusWorkspace(1)),
            Some(Keysym::_2) => Some(WorkspaceAction::FocusWorkspace(2)),
            Some(Keysym::_3) => Some(WorkspaceAction::FocusWorkspace(3)),
            Some(Keysym::_4) => Some(WorkspaceAction::FocusWorkspace(4)),
            Some(Keysym::_5) => Some(WorkspaceAction::FocusWorkspace(5)),
            Some(Keysym::_6) => Some(WorkspaceAction::FocusWorkspace(6)),
            Some(Keysym::_7) => Some(WorkspaceAction::FocusWorkspace(7)),
            Some(Keysym::_8) => Some(WorkspaceAction::FocusWorkspace(8)),
            Some(Keysym::_9) => Some(WorkspaceAction::FocusWorkspace(9)),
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
