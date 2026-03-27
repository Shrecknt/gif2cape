use std::{num::NonZeroU32, path::PathBuf};

use clap::Parser;
use palette::Srgb;

use crate::uv::Rotation;

#[derive(Parser)]
pub struct Args {
    #[clap(short, long, required = true, num_args = 1..)]
    pub input: Vec<PathBuf>,
    #[clap(short, long)]
    pub output: PathBuf,
    #[clap(short, long, default_value = "1")]
    pub scale: NonZeroU32,
    #[clap(long, short, default_value = "0")]
    pub rotate: Rotation,
    #[clap(long, short, default_value = "#000000")]
    pub fallback_color: Srgb<u8>,
    #[clap(long, default_value = "none")]
    pub back: CapeBack,
    #[clap(long, default_value = "none")]
    pub sides: CapeSides,
    #[clap(long, default_value = "normal")]
    pub elytra: CapeElytra,
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum CapeBack {
    None,
    Include,
    Mirror,
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum CapeSides {
    None,
    Repeat,
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum CapeElytra {
    Normal,
    Mirror,
}
