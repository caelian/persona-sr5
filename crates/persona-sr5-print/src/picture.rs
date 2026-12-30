//! Pictures of a layout, JPEG or PNG.

use crate::Read;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use std::io::Cursor;

/// How well a JPEG is kept. Each is written again, as a PDF would show some of them turned or in
/// wrong colors.
const QUALITY: u8 = 95;

pub struct Picture {
    pub file: String,
    pub size: (u32, u32),
    grey: bool,
    jpeg: bool,
    data: Vec<u8>,
    /// How much of each pixel shows, unless all do.
    alpha: Option<Vec<u8>>,
}

impl Picture {
    /// With a `mask`, a grey picture says how much of each pixel shows.
    pub fn new(file: &str, data: Vec<u8>, mask: Option<Vec<u8>>, grey: bool) -> Read<Self> {
        // Of a data URL only what kind it is.
        let name = file.split(";base64,").next().unwrap_or(file);
        Self::read(file, data, mask, grey).map_err(|error| format!("{name}: {error}"))
    }

    fn read(
        file: &str,
        data: Vec<u8>,
        mask: Option<Vec<u8>>,
        grey: bool,
    ) -> image::ImageResult<Self> {
        // It limits the memory for a picture by itself.
        let reader = ImageReader::new(Cursor::new(&data)).with_guessed_format()?;
        let jpeg = reader.format() == Some(ImageFormat::Jpeg);
        let mut decoder = reader.into_decoder()?;
        let turned = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(turned);
        let alpha = image.color().has_alpha();
        let alpha = alpha.then(|| image.to_rgba8().pixels().map(|p| p.0[3]).collect());
        let size = image.dimensions();
        let alpha = match mask {
            Some(mask) => {
                let mask = image::load_from_memory(&mask)?;
                Some(
                    mask.resize_exact(size.0, size.1, FilterType::Triangle)
                        .into_luma8()
                        .into_raw(),
                )
            }
            None => alpha,
        };
        let image = match grey {
            true => DynamicImage::from(image.to_luma8()),
            false => image.to_rgb8().into(),
        };
        let data = if jpeg {
            let mut data = Vec::new();
            image.write_with_encoder(JpegEncoder::new_with_quality(&mut data, QUALITY))?;
            data
        } else {
            image.into_bytes()
        };
        Ok(Picture {
            file: file.into(),
            size,
            grey,
            jpeg,
            data,
            alpha,
        })
    }

    pub fn weight(&self) -> usize {
        self.data.len() + self.alpha.as_ref().map_or(0, Vec::len)
    }

    pub fn embed(self, doc: &mut Document) -> ObjectId {
        let (wide, tall) = self.size;
        let about = |colors: &str| {
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => wide, "Height" => tall,
                "BitsPerComponent" => 8, "ColorSpace" => colors,
            }
        };
        let mut own: Dictionary = about(if self.grey { "DeviceGray" } else { "DeviceRGB" });
        if self.jpeg {
            own.set("Filter", "DCTDecode");
        }
        if let Some(alpha) = self.alpha {
            let alpha = doc.add_object(Stream::new(about("DeviceGray"), alpha));
            own.set("SMask", Object::Reference(alpha));
        }
        doc.add_object(Stream::new(own, self.data).with_compression(!self.jpeg))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;

    #[test]
    fn a_photo_stands_as_it_was_taken() {
        // Only its orientation: to be turned by a quarter.
        let exif = b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let mut photo = Vec::new();
        let mut encoder = JpegEncoder::new(&mut photo);
        encoder.set_exif_metadata(exif.to_vec()).unwrap();
        DynamicImage::new_rgb8(4, 2)
            .write_with_encoder(encoder)
            .unwrap();
        let picture = Picture::new("photo.jpg", photo, None, false).unwrap();
        assert_eq!(picture.size, (2, 4));
    }
}
