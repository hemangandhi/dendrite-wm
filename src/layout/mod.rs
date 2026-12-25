use smithay::desktop::Window;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Size};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::render::RenderData;

pub mod action;
mod dendrite_tree;

enum LayoutRenderRequirement {
    NoRenderingNeeded,
    Rerender,
    UnmapAll,
}

impl Default for LayoutRenderRequirement {
    fn default() -> Self {
        LayoutRenderRequirement::NoRenderingNeeded
    }
}

#[derive(Default)]
pub struct Root {
    tree: dendrite_tree::DendriteTree<Window>,
    active_window: Vec<usize>,
    rerender_requirement: LayoutRenderRequirement,
    windows_to_deactivate: Vec<Window>,
    output_size: Size<i32, Logical>,
}

impl From<Size<i32, Logical>> for Root {
    fn from(value: Size<i32, Logical>) -> Self {
        Self {
            tree: value.into(),
            active_window: vec![],
            rerender_requirement: LayoutRenderRequirement::NoRenderingNeeded,
            windows_to_deactivate: vec![],
            output_size: value,
        }
    }
}

impl Root {
    pub fn render_to_space(&mut self, render_data: &mut RenderData) {
        if let LayoutRenderRequirement::UnmapAll = self.rerender_requirement {
            self.tree.unmap_tree(render_data);
            self.rerender_requirement = LayoutRenderRequirement::NoRenderingNeeded;
            return;
        }

        if let LayoutRenderRequirement::Rerender = self.rerender_requirement {
            for w in self.windows_to_deactivate.drain(..) {
                w.set_activated(false);
            }
            if let Some(w) = self.tree.window_at_path(&self.active_window) {
                w.set_activated(true);
            }
        }
        self.rerender_requirement = LayoutRenderRequirement::NoRenderingNeeded;

        self.tree.render_to_space_root(
            if self.active_window.is_empty() {
                None
            } else {
                Some(&self.active_window)
            },
            render_data,
        );
    }

    pub fn new_toplevel(&mut self, surface: ToplevelSurface) {
        self.rerender_requirement = LayoutRenderRequirement::Rerender;
        self.tree.new_toplevel(surface, &self.active_window);
    }

    /// Destroy a top-level if it's found. Returns whether the top-level was found.
    pub fn toplevel_destroyed(&mut self, window: &Window) -> bool {
        self.rerender_requirement = LayoutRenderRequirement::Rerender;
        let Some((suggestion, w)) = self
            .tree
            .path_to_window(window)
            .map(|(s, w)| (s, w.clone()))
        else {
            return false;
        };

        let mut path: Vec<usize> = suggestion.into();
        let needs_focus_update = path == self.active_window;
        let _needs_path_adjustment = self.tree.toplevel_destroyed(&mut path);
        // If the old window was focused, update the focus.
        if needs_focus_update {
            self.windows_to_deactivate.push(w);
            self.active_window = path;
        }
        return true;
    }

    pub fn handle_action(&mut self, action: action::LayoutAction) {
        let old_window = self.tree.window_at_path(&self.active_window).cloned();
        if !self
            .tree
            .handle_action(&mut self.active_window, action, self.output_size)
            .is_none()
        {
            // Move failed or something
            return;
        }
        self.rerender_requirement = LayoutRenderRequirement::Rerender;
        if let Some(w) = old_window {
            self.windows_to_deactivate.push(w);
        }
    }

    pub fn get_focused_window(&self) -> Option<&Window> {
        self.tree.window_at_path(&self.active_window)
    }

    pub fn kill_focus(&mut self) {
        if let Some(w) = self.tree.window_at_path(&self.active_window) {
            self.windows_to_deactivate.push(w.clone());
        }
        self.active_window = vec![];
        self.rerender_requirement = LayoutRenderRequirement::Rerender;
    }

    pub fn focus_surface(&mut self, surface: WlSurface) {
        let old_focus = self.tree.window_at_path(&self.active_window).cloned();
        let Some((p, _w)) = self.tree.path_to_surface(&surface) else {
            tracing::info!("No path to surface {surface:?}");
            return;
        };

        if let Some(w) = old_focus {
            self.windows_to_deactivate.push(w);
        }
        self.active_window = p.into();
        self.tree.apply_focus(&self.active_window);
        self.rerender_requirement = LayoutRenderRequirement::Rerender;
    }

    pub fn resize_output(&mut self, new_size: Size<i32, Logical>) {
        self.output_size = new_size;
        self.tree.resize_output(new_size);
    }

    pub fn recover_focus(&mut self) {
        self.tree.deepen_focus_from_last(&mut self.active_window);
    }

    pub fn swap_rendering_with(&mut self, target: &mut Self) {
        self.rerender_requirement = LayoutRenderRequirement::UnmapAll;
        target.resize_output(self.output_size);
        // The assumption is that this happened because of some kill
        // while the workspace wasn't focused.
        if target.active_window.is_empty() {
            target.recover_focus();
        }
        target.rerender_requirement = LayoutRenderRequirement::Rerender;
    }
}
