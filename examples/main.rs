use std::time::Instant;

use zxing_rs_no_cmake::*;

fn main() -> anyhow::Result<()> {
    let now: Instant = Instant::now();

    let filename = std::env::args()
        .nth(1)
        .expect("no image file name provided");
    let formats = std::env::args().nth(2);

    let image = image::open(&filename)?;

    #[cfg(not(feature = "image"))]
    let lum_img = image.into_luma8();
    #[cfg(not(feature = "image"))]
    let iv = ImageView::from_slice(
        &lum_img,
        lum_img.width(),
        lum_img.height(),
        ImageFormat::Lum,
    )?;

    let formats = BarcodeFormats::from_str(formats.unwrap_or_default())?;
    let reader = read()
        .formats(formats)
        .try_harder(true)
        .try_invert(false)
        .try_rotate(false)
        .try_downscale(false);

    #[cfg(feature = "image")]
    let barcodes = reader.from(&image)?;
    #[cfg(not(feature = "image"))]
    let barcodes = reader.from(iv)?;

    if barcodes.is_empty() {
        println!("No barcode found.");
    } else {
        for barcode in barcodes {
            println!("Text:       {}", barcode.text());
            println!("Bytes:      {:?}", barcode.bytes());
            println!("Format:     {}", barcode.format());
            println!("Symbology:  {}", barcode.symbology());
            println!("Content:    {}", barcode.content_type());
            println!("Identifier: {}", barcode.symbology_identifier());
            println!("Error:      {}", barcode.error());
            println!("Rotation:   {}", barcode.rotation());
            println!("Position:   {}", barcode.position());
            println!("Extra:      {}", barcode.extra());
            println!();
        }
    }

    println!("running zxing-cpp took: {}ms", now.elapsed().as_millis());

    Ok(())
}
