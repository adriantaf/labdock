use crate::Dock;
use wayland_client::{
    event_created_child,
    globals::{BindError, GlobalList},
    Connection, Dispatch, Proxy, QueueHandle,
};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self as handle, ZwlrForeignToplevelHandleV1 as Handle},
    zwlr_foreign_toplevel_manager_v1::{self as manager, ZwlrForeignToplevelManagerV1 as Manager},
};

pub struct Window {
    pub minimized: bool,
    pub handle: Handle,
    pub app_id: String,
    pub active: bool,
    pub icon: Option<tiny_skia::Pixmap>,
}

pub fn bind(globals: &GlobalList, qh: &QueueHandle<Dock>) -> Result<(), BindError> {
    let _: Manager = globals.bind(qh, 1..=3, ())?;
    Ok(())
}

impl Dispatch<Manager, ()> for Dock {
    fn event(state: &mut Self, _: &Manager, event: manager::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let manager::Event::Toplevel { toplevel } = event {
            state.windows.push(Window { handle: toplevel, app_id: String::new(), active: false, icon: None, minimized: false, });
        }
    }

    event_created_child!(Dock, Manager, [
        manager::EVT_TOPLEVEL_OPCODE => (Handle, ()),
    ]);
}

impl Dispatch<Handle, ()> for Dock {
    fn event(state: &mut Self, proxy: &Handle, event: handle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = state.windows.iter().position(|w| w.handle.id() == proxy.id()) else { return };
        let win = &mut state.windows[i];
        match event {
            handle::Event::AppId { app_id } => win.app_id = app_id,
            handle::Event::State { state: bytes } => {
                let has = |flag: handle::State| {
                    bytes.chunks_exact(4).any(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]]) == flag as u32)
                };
                win.active = has(handle::State::Activated);
                win.minimized = has(handle::State::Minimized);
            }
            handle::Event::Done => {
                if win.icon.is_none() {
                    win.icon = Some(crate::icons::load(&win.app_id));
                }
                state.update();
            }
            handle::Event::Closed => {
                state.windows.remove(i).handle.destroy();
                state.update();
            }
            _ => {}
        }
    }
}

impl Dock {
    pub fn click(&mut self, x: f64) {
        if x < crate::PAD as f64 {
            return;
        }
        let index = ((x as u32 - crate::PAD) / crate::CELL) as usize;
        let (Some(win), Some(seat)) = (self.windows.get(index), &self.seat) else { return };
        if win.active {
            win.handle.set_minimized();
        } else {
            win.handle.unset_minimized();
            win.handle.activate(seat);
        }
    }

    pub fn over_icon(&self, (x, y): (f64, f64)) -> bool {
        let x = x - crate::PAD as f64;
        if x < 0.0 || !(4.0..52.0).contains(&y) {
            return false;
        }
        let cell = crate::CELL as f64;
        ((x / cell) as usize) < self.windows.len() && (4.0..52.0).contains(&(x % cell))
    }
}