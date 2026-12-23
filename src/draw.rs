use crate::{Dock, CELL, HEIGHT, PAD};
use tiny_skia::{Color, Paint, Pixmap, Rect, Transform, PixmapPaint};
use smithay_client_toolkit::{compositor::Region, shell::WaylandSurface};
use wayland_client::protocol::wl_shm;

impl Dock {
    pub fn draw(&mut self) {
        let (w, h) = self.requested;
        let Some(mut canvas) = Pixmap::new(w, h) else { return };
        if self.visible() {
            canvas.fill(Color::from_rgba8(30, 30, 36, 230));
            let mut paint = Paint::default();
            // 247, 98, 12
            paint.set_color_rgba8(247, 98, 12, 255);
            for (i, win) in self.windows.iter().enumerate() {
                let x = PAD + i as u32 * CELL + 4;
                if let Some(icon) = &win.icon {
                    canvas.draw_pixmap(x as i32, 4, icon.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
                if win.active {
                    if let Some(line) = Rect::from_xywh(x as f32 + 12.0, 55.0, 24.0, 3.0) {
                        canvas.fill_rect(line, &paint, Transform::identity(), None);
                    }
                }
            }
        }
        self.present(canvas);
    }

    pub fn update(&mut self) {
        let width = self.windows.len().max(1) as u32 * CELL + 2 * PAD;
        if width != self.requested.0 {
            self.requested.0 = width;
            self.layer.set_size(width, HEIGHT);
            self.layer.commit();
        } else if self.configured {
            self.draw();
        }
    }

    fn visible(&self) -> bool {
        self.hovered || (!self.windows.is_empty() && self.windows.iter().all(|w| w.minimized))
    }

    pub fn present(&mut self, canvas: Pixmap) {
        let (w, h) = (canvas.width() as i32, HEIGHT as i32);
        let Ok((buffer, data)) = self.pool.create_buffer(w, h, w * 4, wl_shm::Format::Argb8888) else {
            return;
        };

        for (dst, src) in data.chunks_exact_mut(4).zip(canvas.data().chunks_exact(4)) {
            dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
        }
        
        let surface = self.layer.wl_surface();

        let Ok(region) = Region::new(&self.compositor) else { return };
        let top = if self.visible() { 0 } else { h - 2 };
        region.add(0, top, w, h - top);
        surface.set_input_region(Some(region.wl_region()));

        if buffer.attach_to(surface).is_ok() {
            surface.damage_buffer(0, 0, w, h);
            self.layer.commit();
        }
    }
}