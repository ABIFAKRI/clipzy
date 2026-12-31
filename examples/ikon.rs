//! Membuat semua ikon Clipzy dari logo milik pengguna (assets/logo-asli.png, persegi):
//! assets/logo.png, assets/clipzy.ico, ikon depan Android, dan logo di docs.
//! Jalankan: cargo run --example ikon
use image::{RgbaImage, imageops};

fn main() {
    let src = image::open("assets/logo-asli.png").unwrap().into_rgba8();
    assert_eq!(src.width(), src.height(), "logo harus persegi");
    // Ubin bersudut bulat dari logo utuh.
    const N: u32 = 1024;
    let (r, m) = (N as f32 * 0.21, N as f32 * 0.02);
    let mut tile = imageops::resize(&src, N, N, imageops::FilterType::Lanczos3);
    for (x, y, p) in tile.enumerate_pixels_mut() {
        let h = N as f32 / 2.0;
        let q = |v: u32| ((v as f32 + 0.5 - h).abs() - (h - m - r)).max(0.0);
        p.0[3] = ((r - q(x).hypot(q(y)) + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
    }
    let small = |n| imageops::resize(&tile, n, n, imageops::FilterType::Lanczos3);
    small(256).save("assets/logo.png").unwrap();
    small(256).save("docs/donate/logo.png").unwrap();
    small(400).save("docs/gambar/logo-clipzy.png").unwrap();
    // Ikon adaptif Android: 108 dp, yang terlihat hanya 72 dp di tengah. Sisanya warna latar logo,
    // sama dengan `latar_ikon` di android/res/values/tema.xml.
    let mut front = RgbaImage::from_pixel(432, 432, *src.get_pixel(0, 0));
    imageops::overlay(&mut front, &imageops::resize(&src, 288, 288, imageops::FilterType::Lanczos3), 72, 72);
    front.save("android/res/drawable-xxxhdpi/ikon_depan.png").unwrap();

    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256];
    let mut images = vec![];
    for n in sizes {
        let rgba = small(n).into_raw();
        let mut b = vec![];
        if n == 256 {
            RgbaImage::from_raw(n, n, rgba).unwrap().write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        } else {
            // Bitmap 32-bit, baris dari bawah, disusul topeng 1-bit.
            for v in [40u32, n, n * 2] {
                b.extend(v.to_le_bytes());
            }
            b.extend(1u16.to_le_bytes());
            b.extend(32u16.to_le_bytes());
            b.extend([0u8; 24]);
            for y in (0..n).rev() {
                for x in 0..n {
                    let i = ((y * n + x) * 4) as usize;
                    b.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
                }
            }
            b.extend(vec![0u8; (n.div_ceil(32) * 4 * n) as usize]);
        }
        images.push(b);
    }
    let mut f = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (n, b) in sizes.iter().zip(&images) {
        f.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]);
        f.extend((b.len() as u32).to_le_bytes());
        f.extend(at.to_le_bytes());
        at += b.len() as u32;
    }
    f.extend(images.concat());
    std::fs::write("assets/clipzy.ico", f).unwrap();
}
