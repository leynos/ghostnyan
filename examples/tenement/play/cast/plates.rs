//! Keep one close-up sheet per viewer and a single shared page at game scale.

use std::sync::OnceLock;

use image::{RgbaImage, SubImage, imageops};

use super::{Id, Result};

const CELL: u32 = 384;
const PAGES: [&[u8]; 6] = [
    include_bytes!("art/plate-1.png"),
    include_bytes!("art/plate-2.png"),
    include_bytes!("art/plate-3.png"),
    include_bytes!("art/plate-4.png"),
    include_bytes!("art/plate-5.png"),
    include_bytes!("art/plate-6.png"),
];

/// A field sprite is small enough to share between menus and all districts.
pub(super) fn field() -> Result<&'static RgbaImage> {
    static FIELD: OnceLock<image::ImageResult<RgbaImage>> = OnceLock::new();
    FIELD
        .get_or_init(|| {
            image::load_from_memory(include_bytes!("art/field.png"))
                .map(image::DynamicImage::into_rgba8)
        })
        .as_ref()
        .map_err(Into::into)
}

/// Ten close-ups occupy one sheet, e.g. Jackknife and Regular share a decode.
#[derive(Default)]
pub(in crate::play) struct Portraits(Option<(usize, RgbaImage)>);

impl Portraits {
    /// Return the requested pose, e.g. identity 51 starts the sixth sheet.
    pub(in crate::play) fn portrait(&mut self, id: Id) -> Result<SubImage<&RgbaImage>> {
        let offset = id.offset()?;
        let sheet = offset.div_euclid(10);
        let number = u32::try_from(offset.rem_euclid(10))?;
        if self.0.as_ref().is_none_or(|(index, _)| *index != sheet) {
            let art = PAGES.get(sheet).ok_or("missing field guide sheet")?;
            let image = image::load_from_memory(art)?.into_rgba8();
            if image.dimensions() != (CELL * 5, CELL * 2) {
                return Err("unexpected field guide sheet dimensions".into());
            }
            self.0 = Some((sheet, image));
        }
        let (_, page) = self.0.as_ref().ok_or("empty portrait cache")?;
        Ok(imageops::crop_imm(
            page,
            number.rem_euclid(5) * CELL,
            number.div_euclid(5) * CELL,
            CELL,
            CELL,
        ))
    }
}
