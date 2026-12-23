use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

pub const SIZE: u32 = 48;

fn icon_name(app_id: &str) -> Option<String> {
    let home = env::var("HOME").unwrap_or_default();
    let dirs = [
        format!("{home}/.local/share/applications"),
        "/usr/local/share/applications".into(),
        "/usr/share/applications".into(),
        "/var/lib/flatpak/exports/share/applications".into(),
    ];
    let wanted = app_id.to_lowercase();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            let Ok(text) = fs::read_to_string(&path) else { continue };
            let class = format!("startupwmclass={wanted}");
            if stem == wanted || text.lines().any(|l| l.to_lowercase() == class) {
                return text.lines().find_map(|l| l.strip_prefix("Icon=")).map(str::to_owned);
            }
        }
    }
    None
}

fn find_file(name: &str) -> Option<PathBuf> {
    if name.starts_with('/') {
        return Some(name.into());
    }
    freedesktop_icons::lookup(name).with_size(SIZE as u16).find()
}

fn render(path: PathBuf) -> Option<Pixmap> {
    let mut out = Pixmap::new(SIZE, SIZE)?;
    if path.extension()? == "svg" {
        let data = fs::read(&path).ok()?;
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).ok()?;
        let size = tree.size();
        let scale = SIZE as f32 / size.width().max(size.height());
        resvg::render(&tree, Transform::from_scale(scale, scale), &mut out.as_mut());
    } else {
        let img = Pixmap::load_png(&path).ok()?;
        let scale = SIZE as f32 / img.width().max(img.height()) as f32;
        out.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint::default(), Transform::from_scale(scale, scale), None);
    }
    Some(out)
}

pub fn load(app_id: &str) -> Pixmap {
    let name = icon_name(app_id).unwrap_or_else(|| app_id.to_string());
    find_file(&name).and_then(render).unwrap_or_else(|| {
        let mut p = Pixmap::new(SIZE, SIZE).expect("tamaño válido");
        p.fill(Color::from_rgba8(140, 140, 150, 255));
        p
    })
}