use std::{
    error::Error,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
};

use clap::Parser;
use image::{ImageBuffer, Rgb, RgbImage, imageops::FilterType};

#[derive(Parser, Debug)]
#[command(version, about = "Generate a color palette image from a video file.")]
struct Args {
    /// Input video file
    #[arg(short, long, default_value = "sample_video.mp4")]
    input: PathBuf,

    /// Output PNG image
    #[arg(short, long, default_value = "output.png")]
    output: PathBuf,

    /// Width of the output image in pixels
    #[arg(short, long, default_value_t = 1024, value_parser = clap::value_parser!(u32).range(1..))]
    width: u32,

    /// Height of the output image in pixels
    #[arg(short = 'H', long, default_value_t = 64, value_parser = clap::value_parser!(u32).range(1..))]
    height: u32,
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    if !args.input.is_file() {
        return Err(format!("input file does not exist: {}", args.input.display()).into());
    }

    // FFmpeg's area scaler reduces every frame to one RGB pixel. This avoids
    // OpenCV's native build dependency while retaining a per-frame color mean.
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&args.input)
        .args([
            "-vf",
            "scale=1:1:flags=area,format=rgb24",
            "-f",
            "rawvideo",
            "-",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| {
            format!("could not start ffmpeg (install FFmpeg and ensure it is on PATH): {e}")
        })?;

    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut frame_colors = Vec::new();
    let mut pixel = [0_u8; 3];
    loop {
        let mut read = 0;
        while read < pixel.len() {
            let count = stdout.read(&mut pixel[read..])?;
            if count == 0 {
                break;
            }
            read += count;
        }
        if read == 0 {
            break;
        }
        if read != pixel.len() {
            return Err("ffmpeg returned incomplete RGB frame data".into());
        }
        frame_colors.push(Rgb(pixel));
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("ffmpeg failed with exit status {status}").into());
    }
    if frame_colors.is_empty() {
        return Err("no video frames were decoded".into());
    }

    let source: RgbImage = ImageBuffer::from_fn(frame_colors.len() as u32, 1, |x, _| {
        frame_colors[x as usize]
    });
    let palette = image::imageops::resize(&source, args.width, args.height, FilterType::Triangle);
    palette.save(&args.output)?;
    println!(
        "Wrote {} ({} frames)",
        args.output.display(),
        frame_colors.len()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
