//! Bounded native RGBA output for the trailer compositor.

use std::io::Write;

use crate::{Result, Scene};

/// Write the eight-second district shot, e.g. tenement ticks zero to 99.
pub(super) fn shot(scene: &Scene, output: &mut impl Write) -> Result<()> {
    if scene.dimensions() != (1440, 810) || scene.interval() != 80 {
        return Err("preview frames require a district".into());
    }
    for tick in 0..100 {
        output.write_all(scene.draw(tick).as_raw())?;
    }
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! A broken pipe must stop the exporter at the first failed frame.
    use std::io::{Error, ErrorKind};

    use super::*;

    struct First(Vec<u8>);

    impl Write for First {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            if !self.0.is_empty() {
                return Err(Error::from(ErrorKind::BrokenPipe));
            }
            self.0.extend_from_slice(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    #[test]
    fn export_stops_on_error() {
        let mut first = First(Vec::new());
        let scene = Scene::parse("@district\nscope 0 0 0").expect("parse test scene");
        let err = shot(&scene, &mut first).expect_err("lost the write failure");
        assert_eq!(
            err.downcast_ref::<Error>().map(Error::kind),
            Some(ErrorKind::BrokenPipe),
            "propagate the writer error"
        );
        assert!(
            first.0 == scene.draw(0).into_raw(),
            "export the unscaled first frame"
        );
    }

    #[test]
    fn reject_other_layouts() {
        let mut output = Vec::new();
        let result = shot(
            &crate::commands::layout("raid").expect("parse fixture layout"),
            &mut output,
        );
        assert!(
            result.is_err() && output.is_empty(),
            "reject incompatible sizes before writing"
        );
    }
}
