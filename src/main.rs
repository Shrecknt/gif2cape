use std::ffi::OsString;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use gif2cape::Args;

fn main() -> eyre::Result<()> {
    simple_logger::SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .env()
        .without_timestamps()
        .init()?;

    let args: Args = clap::Parser::parse();
    let mut success = 0u32;
    if args.input.len() > 1 {
        if !args.output.is_dir() {
            log::error!(
                "cannot use multiple input files with a single output file, try setting the output location to be a directory instead"
            );
            return Ok(());
        }
        for (idx, input_path) in args.input.iter().enumerate() {
            let Some(input_file_name) = validate_file(input_path) else {
                continue;
            };
            let mut output_path = args.output.clone();
            output_path.push(input_file_name);
            if try_encode_cape(&args, input_path, &output_path, idx, args.input.len()) {
                success += 1;
            }
        }
    } else if let Some(input_path) = args.input.first() {
        if let Some(input_file_name) = validate_file(input_path) {
            let mut output_path = args.output.clone();
            if output_path.is_dir() {
                output_path.push(input_file_name);
            }
            if try_encode_cape(&args, input_path, &output_path, 0, 1) {
                success += 1;
            }
        }
    } else {
        log::warn!("no input files provided");
    }

    log::info!(
        "successfully encoded {success} of {} capes",
        args.input.len()
    );

    Ok(())
}

fn try_encode_cape(
    args: &Args,
    input_path: &Path,
    output_path: &Path,
    idx: usize,
    total: usize,
) -> bool {
    log::info!("creating cape {input_path:?} ({}/{total})", idx + 1);
    let input_file = match File::open(input_path) {
        Ok(input_file) => BufReader::new(input_file),
        Err(err) => {
            log::warn!("failed to read input file {input_path:?}: {err}");
            return false;
        }
    };
    let output_file = match File::create(output_path) {
        Ok(output_file) => output_file,
        Err(err) => {
            log::warn!("failed to create output file {output_path:?}: {err}");
            return false;
        }
    };
    if let Err(err) = gif2cape::encode_cape(
        input_file,
        output_file,
        args.scale,
        args.rotate,
        args.fallback_color.into_components(),
        args.back,
        args.sides,
        args.elytra,
        true,
    ) {
        log::warn!("failed to create cape {input_path:?}: {err}");
        return false;
    }
    log::info!(
        "successfully encoded cape {output_path:?} ({}/{total})",
        idx + 1
    );
    true
}

fn validate_file(path: &Path) -> Option<OsString> {
    if !path.exists() {
        log::error!("input file {path:?} does not exist");
        return None;
    }
    if !path.is_file() {
        log::error!("input file {path:?} is not a file");
        return None;
    }
    let file_name = path.file_name().map(ToOwned::to_owned);
    if file_name.is_none() {
        log::error!(
            "failed to find file name of a file that should exist (you should probably make a bug report)"
        );
    }
    file_name
}
