use crate::Dock;
use smithay_client_toolkit::shm::ShmHandler;
use smithay_client_toolkit::{
    delegate_pointer, delegate_seat,
    seat::{
        pointer::{CursorIcon, PointerEvent, PointerEventKind, PointerHandler, ThemeSpec},
        Capability, SeatHandler, SeatState,
    },
    shell::WaylandSurface,
};
use wayland_client::{
    protocol::{wl_pointer, wl_seat},
    Connection, QueueHandle,
};

impl PointerHandler for Dock {
    fn pointer_frame(&mut self, conn: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        for event in events {
            if &event.surface != self.layer.wl_surface() {
                continue;
            }
            if matches!(event.kind, PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. }) {
                let icon = if self.over_icon(event.position) { CursorIcon::Pointer } else { CursorIcon::Default };
                if let Some(pointer) = &self.pointer {
                    let _ = pointer.set_cursor(conn, icon);
                }
            }
            match event.kind {
                PointerEventKind::Enter { .. } => {
                    self.hovered = true;
                    self.draw();
                }
                PointerEventKind::Leave { .. } => {
                    self.hovered = false;
                    self.draw();
                }
                PointerEventKind::Press { button: 0x110, .. } => self.click(event.position.0),
                _ => {}
            }
        }
    }
}

impl SeatHandler for Dock {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, capability: Capability) {
        if capability == Capability::Pointer && self.pointer.is_none() {
                        let cursor = self.compositor.create_surface(qh);
            let shm = self.shm_state().wl_shm().clone();
            self.pointer = self.seats.get_pointer_with_theme(qh, &seat, &shm, cursor, ThemeSpec::System).ok();
            self.seat = Some(seat);
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, capability: Capability) {
        if capability == Capability::Pointer {
            self.pointer = None;
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

delegate_seat!(Dock);
delegate_pointer!(Dock);