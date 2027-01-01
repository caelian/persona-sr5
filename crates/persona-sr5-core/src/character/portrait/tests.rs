use super::*;
use image::Rgba;

impl Portrait {
    /// The same for those that share it.
    pub(crate) fn jpeg_place(&self) -> *const u8 {
        self.jpeg.as_ptr()
    }
}

/// One of a single color, for tests.
pub(crate) fn plain_portrait(color: u8) -> Portrait {
    made_of(GrayImage::from_pixel(4, 5, Luma([color])))
}

fn made_of(picture: impl Into<DynamicImage>) -> Portrait {
    let png = written(&picture.into(), ImageFormat::Png).unwrap();
    Portrait::made_of(Cursor::new(png)).unwrap()
}

fn seen(portrait: &Portrait) -> RgbaImage {
    let (format, file) = portrait.picture();
    let image = image::load_from_memory_with_format(&file, format).unwrap();
    image.to_rgba8()
}

#[test]
fn a_picture_is_cut_and_scaled_down() {
    let size = |wide, tall| seen(&made_of(DynamicImage::new_rgb8(wide, tall))).dimensions();
    assert_eq!(size(1600, 1000), SIZE);
    assert_eq!(size(700, 3000), SIZE);
    // Never made larger.
    assert_eq!(size(300, 200), (160, 200));
    assert_eq!(size(40, 200), (40, 50));
    assert_eq!(size(1, 1), (1, 1));
}

#[test]
fn the_top_stays_and_so_does_what_shows_through() {
    // Scaled down by half: the edge falls within a pixel.
    let half = |_, y| match y < 501 {
        true => Rgba([200, 10, 20, 255]),
        false => Rgba([0; 4]),
    };
    let portrait = made_of(RgbaImage::from_fn(1200, 4500, half));
    let image = seen(&portrait);
    assert_eq!(image.dimensions(), SIZE);
    let close = |a: u8, b: u8| a.abs_diff(b) < 12;
    let Rgba([r, g, b, a]) = image[(300, 100)];
    assert!(close(r, 200) && close(g, 10) && close(b, 20) && a == 255);
    assert_eq!(image[(300, 700)].0[3], 0);
    assert!((1..255).contains(&image[(300, 250)].0[3]));
    // All of it shows.
    let opaque = made_of(RgbaImage::from_pixel(700, 875, Rgba([1, 2, 3, 255])));
    assert_eq!(opaque.mask, None);
}

#[test]
fn only_a_picture_of_its_own_kind_is_taken_from_a_file() {
    let clear = made_of(RgbaImage::new(4, 5));
    assert!(clear.mask.is_some());
    for portrait in [plain_portrait(100), clear] {
        let text = toml::to_string(&portrait).unwrap();
        assert_eq!(toml::from_str(&text), Ok(portrait));
    }
    let file = |wide, tall, format| {
        let file = written(&DynamicImage::new_rgb8(wide, tall), format).unwrap();
        BASE64_STANDARD.encode(file)
    };
    let taken = |jpeg, mask| Portrait::try_from(Stored { jpeg, mask });
    let small = || file(4, 5, ImageFormat::Jpeg);
    assert!(taken(small(), Some(file(4, 5, ImageFormat::Png))).is_ok());
    assert!(taken(small(), Some(file(5, 5, ImageFormat::Png))).is_err());
    assert!(taken(file(4, 5, ImageFormat::Png), None).is_err());
    assert!(taken("?".into(), None).is_err());
    let large = taken(file(601, 10, ImageFormat::Jpeg), None);
    assert!(large.unwrap_err().contains("601 x 10"));
}
