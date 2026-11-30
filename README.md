# Colors of a Film (Rust)

Create a color palette image from a video. Each video frame contributes its
average color, arranged from left to right in the output PNG. The image is then
resized to the requested dimensions.

This is a small Rust implementation inspired by
[Colors of Film](https://github.com/sacert/Colors-of-Film).

## Requirements

- Rust and Cargo (stable; Rust 1.85 or newer for the 2024 edition)
- FFmpeg available on your `PATH`

FFmpeg performs video decoding and is a runtime requirement. OpenCV development
libraries are not needed to compile this project.

## Build

```sh
cargo build --release
```

## Usage

```sh
cargo run --release -- --input sample_video.mp4 --output output.png
```

Options:

```text
-i, --input <INPUT>     Input video file [default: sample_video.mp4]
-o, --output <OUTPUT>   Output PNG image [default: output.png]
-w, --width <WIDTH>     Output width in pixels [default: 1024]
-H, --height <HEIGHT>   Output height in pixels [default: 64]
-V, --version           Print version
    --help              Print help
```

For example, create a 1600-by-90 palette:

```sh
./target/release/rust-colors-of-film -i movie.mp4 -o palette.png -w 1600 -H 90
```

The output path must have an image format supported by the `image` crate. PNG
is recommended and is used by default.

## Example

The repository includes `sample_video.mp4` and `output.png` as an example input
and result.
