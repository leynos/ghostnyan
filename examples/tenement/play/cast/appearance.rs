//! Select the physical form an identity has at a particular campaign beat.

use std::sync::OnceLock;

use image::{RgbaImage, SubImage, imageops};

use super::{Id, Person, roster};
use crate::Result;

const FINCH: Id = Id(59);
const PIP: Id = Id(60);
const CORE_PIVOT: [i32; 2] = [18, 35];

impl Person {
    /// True only while Finch is still a portable core before the foundry casting.
    pub(in crate::play) fn is_precast(&self, mission: usize) -> bool {
        self.id == FINCH && matches!(mission, 15 | 16)
    }

    /// Give Finch his recoverable core until casting; keep the guide's new body afterwards.
    ///
    /// For example, Finch in operation 16 uses a small case, while operation 17
    /// uses his full foundry figure. The returned pivot belongs to that figure.
    pub(in crate::play) fn field_form(
        &self,
        mission: usize,
    ) -> Result<(SubImage<&'static RgbaImage>, [i32; 2])> {
        static CORE: OnceLock<RgbaImage> = OnceLock::new();
        if !self.is_precast(mission) {
            return Ok((self.figure()?, self.pivot));
        }
        let pip = roster()?.person(PIP)?.figure()?;
        let art = CORE.get_or_init(|| steel_case(pip));
        Ok((
            imageops::crop_imm(art, 0, 0, art.width(), art.height()),
            CORE_PIVOT,
        ))
    }
}

/// Give the identical core chassis a steel shell without changing eyes or scarf.
fn steel_case(source: SubImage<&RgbaImage>) -> RgbaImage {
    let mut art = source.to_image();
    for (x, y, pixel) in art.enumerate_pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;
        let eyes = (18..30).contains(&x) && (10..19).contains(&y);
        let shell = alpha > 0 && !eyes;
        if shell && red > green.max(blue).saturating_add(20) {
            let shade = u16::from(red);
            pixel.0[..3].copy_from_slice(&[
                u8::try_from((shade * 2).div_euclid(5)).unwrap_or_default(),
                u8::try_from((shade * 3).div_euclid(5)).unwrap_or_default(),
                u8::try_from((shade * 4).div_euclid(5)).unwrap_or_default(),
            ]);
        }
    }
    art
}

#[cfg(test)]
mod tests {
    //! Guard the form change and the distinction between two adjacent cores.

    use image::GenericImageView;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::press(15, true)]
    #[case::cradle(16, true)]
    #[case::cast(17, false)]
    #[case::workshop(24, false)]
    fn finch_has_the_correct_form(#[case] mission: usize, #[case] core: bool) {
        let guide = roster().expect("field guide");
        let finch = guide.person(FINCH).expect("Finch");
        let pip = guide.person(PIP).expect("Pip");
        let (figure, pivot) = finch.field_form(mission).expect("campaign form");
        if core {
            assert_eq!(
                figure.dimensions(),
                pip.figure().expect("second core").dimensions(),
                "Finch must be core-sized before the casting in {mission}"
            );
            assert_eq!(pivot, CORE_PIVOT, "the case needs its own ground pivot");
            assert_ne!(
                figure.to_image(),
                pip.figure().expect("red case").to_image(),
                "Finch's steel case must remain distinct from Pip's red case"
            );
        } else {
            assert_eq!(
                figure.to_image(),
                finch.figure().expect("new body").to_image(),
                "the foundry body must appear after casting in {mission}"
            );
            assert_eq!(
                pivot, finch.pivot,
                "the body retains its printed registration"
            );
        }
    }
}
