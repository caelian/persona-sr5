//! The picture of a character.

use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, Cursor, Seek};
use std::path::Path;
use std::sync::Arc;

use base64::prelude::{BASE64_STANDARD, Engine};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{
    DynamicImage, GrayImage, ImageDecoder, ImageFormat, ImageReader, ImageResult, Luma, RgbaImage,
};

use super::*;

/// Enough to print it at 600 dpi (user 2026-12-30).
const SIZE: (u32, u32) = (600, 750);
const QUALITY: u8 = 85;

/// A picture of 4:5, shared by all copies of the character. In two parts, as a PDF has it.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "Stored", into = "Stored")]
pub struct Portrait {
    jpeg: Arc<[u8]>,
    /// How much of each pixel shows, as a grey PNG; `None` when all do.
    mask: Option<Arc<[u8]>>,
}

/// As the file has it, in Base64.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    jpeg: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mask: Option<String>,
}

impl Portrait {
    /// From a JPEG, PNG or WebP file of any size.
    pub fn read(path: &Path) -> Result<Self, String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        Self::made_of(std::io::BufReader::new(file)).map_err(|e| e.to_string())
    }

    /// Cut to 4:5 and scaled down to what is needed. Of a tall picture the top stays: that is
    /// where the face is.
    fn made_of(picture: impl BufRead + Seek) -> ImageResult<Self> {
        // It limits the memory for a picture by itself.
        let reader = ImageReader::new(picture).with_guessed_format()?;
        let mut decoder = reader.into_decoder()?;
        let turned = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(turned);
        let (wide, tall) = (image.width(), image.height());
        let width = wide.min(tall.saturating_mul(SIZE.0).div_ceil(SIZE.1));
        let height = tall.min(wide.saturating_mul(SIZE.1).div_ceil(SIZE.0));
        let mut image = image.crop_imm((wide - width) / 2, 0, width, height);
        let clear = image.color().has_alpha();
        if clear {
            // Scaling mixes pixels: what doesn't show must not color those beside it.
            image = weighted(image.to_rgba8(), |color, alpha| color * alpha / 255).into();
        }
        if width > SIZE.0 {
            image = image.resize_exact(SIZE.0, SIZE.1, FilterType::Triangle);
        }
        let mut mask = None;
        if clear {
            let pixels = weighted(image.to_rgba8(), |color, alpha| {
                (color * 255).checked_div(alpha).unwrap_or(255).min(255)
            });
            let shown = GrayImage::from_fn(pixels.width(), pixels.height(), |x, y| {
                Luma([pixels[(x, y)].0[3]])
            });
            if shown.pixels().any(|p| p.0[0] < 255) {
                mask = Some(written(&shown.into(), ImageFormat::Png)?);
            }
            image = pixels.into();
        }
        let mut jpeg = Vec::new();
        let image = DynamicImage::from(image.to_rgb8());
        image.write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, QUALITY))?;
        Ok(Portrait {
            jpeg: jpeg.into(),
            mask: mask.map(Into::into),
        })
    }

    /// As one file for the screen: a JPEG, or a PNG if some of it doesn't show.
    pub fn picture(&self) -> (ImageFormat, Vec<u8>) {
        let png = self.mask.as_ref().and_then(|mask| {
            let mut pixels = image::load_from_memory(&self.jpeg).ok()?.to_rgba8();
            let mask = image::load_from_memory(mask).ok()?.to_luma8();
            for (pixel, shown) in pixels.pixels_mut().zip(mask.pixels()) {
                pixel.0[3] = shown.0[0];
            }
            written(&pixels.into(), ImageFormat::Png).ok()
        });
        match png {
            Some(png) => (ImageFormat::Png, png),
            None => (ImageFormat::Jpeg, self.jpeg.to_vec()),
        }
    }

    /// For the layout of a sheet: a data URL, and after a space one of the mask.
    pub fn data_urls(&self) -> String {
        let jpeg = BASE64_STANDARD.encode(&self.jpeg);
        let mut urls = format!("data:image/jpeg;base64,{jpeg}");
        if let Some(mask) = &self.mask {
            urls += " data:image/png;base64,";
            urls += &BASE64_STANDARD.encode(mask);
        }
        urls
    }
}

fn weighted(mut pixels: RgbaImage, weigh: fn(u32, u32) -> u32) -> RgbaImage {
    for pixel in pixels.pixels_mut() {
        let [colors @ .., alpha] = &mut pixel.0;
        for color in colors {
            *color = weigh((*color).into(), (*alpha).into()) as u8;
        }
    }
    pixels
}

fn written(image: &DynamicImage, format: ImageFormat) -> ImageResult<Vec<u8>> {
    let mut file = Cursor::new(Vec::new());
    image.write_to(&mut file, format)?;
    Ok(file.into_inner())
}

/// Tells pictures apart without writing them out.
impl fmt::Debug for Portrait {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut hasher = DefaultHasher::new();
        (&self.jpeg, &self.mask).hash(&mut hasher);
        write!(f, "Portrait({:016x})", hasher.finish())
    }
}

/// A file can come from anybody: no more is taken than `read` makes.
impl TryFrom<Stored> for Portrait {
    type Error = String;

    fn try_from(stored: Stored) -> Result<Self, String> {
        let decoded = |text: String, format| {
            let failed = |e: &dyn fmt::Display| format!("the portrait can't be read: {e}");
            let data = BASE64_STANDARD.decode(text).map_err(|e| failed(&e))?;
            let size = ImageReader::with_format(Cursor::new(&data), format).into_dimensions();
            Ok::<_, String>((size.map_err(|e| failed(&e))?, Arc::from(data)))
        };
        let (size, jpeg) = decoded(stored.jpeg, ImageFormat::Jpeg)?;
        if size.0 > SIZE.0 || size.1 > SIZE.1 {
            return Err(format!(
                "the portrait has {} x {} pixels, at most {} x {} are allowed",
                size.0, size.1, SIZE.0, SIZE.1
            ));
        }
        let mask = stored.mask.map(|mask| decoded(mask, ImageFormat::Png));
        let mask = mask.transpose()?;
        if mask.as_ref().is_some_and(|(own, _)| *own != size) {
            return Err("the portrait and its mask differ in size".into());
        }
        let mask = mask.map(|(_, mask)| mask);
        Ok(Portrait { jpeg, mask })
    }
}

impl From<Portrait> for Stored {
    fn from(portrait: Portrait) -> Self {
        Stored {
            jpeg: BASE64_STANDARD.encode(portrait.jpeg),
            mask: portrait.mask.map(|mask| BASE64_STANDARD.encode(mask)),
        }
    }
}

#[cfg(test)]
impl Portrait {
    /// The same for those that share it.
    pub(crate) fn jpeg_place(&self) -> *const u8 {
        self.jpeg.as_ptr()
    }
}

/// One of a single color, for tests.
#[cfg(test)]
pub(crate) fn plain_portrait(color: u8) -> Portrait {
    made_of(GrayImage::from_pixel(4, 5, Luma([color])))
}

#[cfg(test)]
fn made_of(picture: impl Into<DynamicImage>) -> Portrait {
    let png = written(&picture.into(), ImageFormat::Png).unwrap();
    Portrait::made_of(Cursor::new(png)).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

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
}
