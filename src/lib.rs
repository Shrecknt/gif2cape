use std::io::{BufRead, Seek, Write};
use std::num::NonZeroU32;

use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::{AnimationDecoder, DynamicImage, Frame, GenericImage, ImageDecoder, Rgba};
use indicatif::{ProgressBar, ProgressStyle};

use constants::Rect;
use uv::{Scale, UvMapper};

pub use cli::{Args, CapeBack, CapeElytra, CapeSides};
pub use uv::Rotation;

mod cli;
mod constants;
mod uv;

pub fn encode_cape(
    input: impl BufRead + Seek,
    output: impl Write,
    scale: NonZeroU32,
    rotate: Rotation,
    fallback_color: (u8, u8, u8),
    back: CapeBack,
    sides: CapeSides,
    elytra: CapeElytra,
    progress_bar: bool,
) -> eyre::Result<()> {
    log::debug!("decoding input gif");
    let decoder = GifDecoder::new(input)?;
    let dimensions = decoder.dimensions();
    let dimensions = Rect::new(0, 0, dimensions.0, dimensions.1);
    let frames = decoder.into_frames().collect_frames()?;
    let frames_count = frames.len();
    let mut encoder = GifEncoder::new(output);
    encoder.set_repeat(Repeat::Infinite)?;

    log::debug!("generating mappings");

    let scale = scale.get();
    let bounds_front = constants::FRONT.scaled(scale);
    let bounds_back = constants::BACK.scaled(scale);
    let bounds_left = constants::LEFT.scaled(scale);
    let bounds_right = constants::RIGHT.scaled(scale);
    let bounds_top = constants::TOP.scaled(scale);
    let bounds_bottom = constants::BOTTOM.scaled(scale);
    let bounds_elytra_greedy = constants::ELYTRA_GREEDY.scaled(scale);

    let uv_front = UvMapper::new(
        bounds_front,
        dimensions,
        rotate,
        Scale::identity(),
        (false, false),
    );

    let uv_back = UvMapper::new(
        bounds_back,
        dimensions,
        rotate,
        Scale::identity(),
        (back == CapeBack::Mirror, false),
    );

    let mut uv_left_map = dimensions;
    uv_left_map.width /= 32;
    let uv_left = UvMapper::new(
        bounds_left,
        uv_left_map,
        rotate,
        Scale::identity(),
        (false, false),
    );

    let mut uv_right_map = dimensions;
    uv_right_map.x = uv_right_map.width - uv_right_map.width / 32;
    uv_right_map.width /= 32;
    let uv_right = UvMapper::new(
        bounds_right,
        uv_right_map,
        rotate,
        Scale::identity(),
        (false, false),
    );

    let mut uv_top_map = dimensions;
    uv_top_map.height /= 32;
    let uv_top = UvMapper::new(
        bounds_top,
        uv_top_map,
        rotate,
        Scale::identity(),
        (false, false),
    );

    let mut uv_bottom_map = dimensions;
    uv_bottom_map.y = uv_bottom_map.height - uv_bottom_map.height / 32;
    uv_bottom_map.height /= 32;
    let uv_bottom = UvMapper::new(
        bounds_bottom,
        uv_bottom_map,
        rotate,
        Scale::identity(),
        (false, false),
    );

    let uv_elytra = UvMapper::new(
        bounds_elytra_greedy,
        dimensions,
        rotate,
        Scale::identity(),
        (elytra == CapeElytra::Mirror, false),
    );

    log::debug!("encoding cape");
    let pb = if progress_bar {
        let pb = ProgressBar::new(frames_count as u64);
        pb.set_style(
            ProgressStyle::with_template("[{bar:40}] ({eta_precise})")?.progress_chars("=> "),
        );
        Some(pb)
    } else {
        None
    };
    let fallback_color = Rgba([fallback_color.0, fallback_color.1, fallback_color.2, 255]);
    let mut cape_frame = DynamicImage::new_rgba8(64 * scale, 32 * scale);
    for (idx, frame) in frames.into_iter().enumerate() {
        map_pixels(&bounds_front, &uv_front, &frame, &mut cape_frame);

        match back {
            CapeBack::None => {
                fill_pixels(&bounds_back, fallback_color, &mut cape_frame);
            }
            CapeBack::Include | CapeBack::Mirror => {
                map_pixels(&bounds_back, &uv_back, &frame, &mut cape_frame);
            }
        }

        match sides {
            CapeSides::None => {
                for bounds in [bounds_left, bounds_right, bounds_top, bounds_bottom] {
                    fill_pixels(&bounds, fallback_color, &mut cape_frame);
                }
            }
            CapeSides::Repeat => {
                map_pixels(&bounds_left, &uv_left, &frame, &mut cape_frame);
                map_pixels(&bounds_right, &uv_right, &frame, &mut cape_frame);
                map_pixels(&bounds_top, &uv_top, &frame, &mut cape_frame);
                map_pixels(&bounds_bottom, &uv_bottom, &frame, &mut cape_frame);
            }
        }

        for rect in constants::ELYTRA_COMPONENTS {
            let scaled = rect.scaled(scale);
            map_pixels(&scaled, &uv_elytra, &frame, &mut cape_frame);
        }

        let frame = Frame::from_parts(cape_frame.to_rgba8(), 0, 0, frame.delay());
        encoder.encode_frame(frame)?;
        if let Some(ref pb) = pb {
            pb.set_position(idx as u64 + 1);
        }
    }
    if let Some(pb) = pb {
        pb.finish_and_clear();
    }

    Ok(())
}

fn map_pixels(c_bounds: &Rect, uv: &UvMapper, v: &Frame, c: &mut DynamicImage) {
    for (c_x, c_y) in c_bounds.pixels() {
        let (v_x, v_y) = uv.map(c_x, c_y);
        let color = v.buffer().get_pixel(v_x, v_y);
        c.put_pixel(c_x, c_y, *color);
    }
}

fn fill_pixels(c_bounds: &Rect, color: Rgba<u8>, c: &mut DynamicImage) {
    for (c_x, c_y) in c_bounds.pixels() {
        c.put_pixel(c_x, c_y, color);
    }
}
