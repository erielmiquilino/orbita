#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
    use std::{fs, path::PathBuf};

    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut icons = IconDir::new(ResourceType::Icon);
    for size in [16, 20, 24, 32, 40, 48, 64, 96, 128, 256] {
        let rgba = render_logo(size);
        if size == 64 {
            fs::write(out.join("orbita.rgba"), &rgba)?;
        }
        let image = IconImage::from_rgba_data(size, size, rgba);
        icons.add_entry(IconDirEntry::encode(&image)?);
    }
    let path = out.join("orbita.ico");
    icons.write(fs::File::create(&path)?)?;
    winresource::WindowsResource::new()
        .set("ProductName", "Órbita")
        .set("FileDescription", "Órbita")
        .set_icon(path.to_str().unwrap())
        .compile_for("orbita-terminal")
}

#[cfg(not(windows))]
fn main() {}

// Keep the shell, tray and app on the same artwork, in 64-unit design coordinates.
#[cfg(windows)]
fn render_logo(size: u32) -> Vec<u8> {
    let scale = 64.0 / size as f32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) * scale - 32.0;
            let py = (y as f32 + 0.5) * scale - 32.0;
            let background = (px.abs() - 15.0).max(0.0).hypot((py.abs() - 15.0).max(0.0)) - 14.0;
            let u = px * 0.84 - py * 0.54;
            let v = px * 0.54 + py * 0.84;
            let ring = ((u / 21.0).hypot(v / 9.5) - 1.0).abs() * 12.0 - 1.55;
            let center = px.hypot(py) - 4.6;
            let body = (px - 17.0).hypot(py + 11.3) - 3.9;
            let coverage = (0.5 - background / scale).clamp(0.0, 1.0);
            let ink = (0.5 - ring.min(body).min(center) / scale).clamp(0.0, 1.0);
            let target = [222.0_f32, 207.0, 255.0];
            let base = [63.0 + py * 0.35, 46.0 + py * 0.19, 110.0 + py * 0.42];
            for (base, target) in base.into_iter().zip(target) {
                rgba.push((base + (target - base) * ink).round() as u8);
            }
            rgba.push((coverage * 255.0).round() as u8);
        }
    }
    rgba
}
