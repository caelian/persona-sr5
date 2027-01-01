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
