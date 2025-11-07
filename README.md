# ffmpeg-yuv-iterators

## Summary
`ffmpeg-yuv-iterators` provides an easy-to-use interface to edit video frame data in various YUV-based formats.

This library heavily relies on `ffmpeg-next` to access frame data. The main type is `YuvFrame420p` which wraps a regular video `Frame` type from `ffmpeg-next` and can be iterated over. The iterators yield YuvBox's, which contain 4 Y (brightness) components, a U (green-blue color) component, and a V (green-red color) component for every 2x2 pixel square of the frame.

## Documentation
Examples are provided in the `examples` directory.
Run `cargo run --example yuv-monochrome-filter` to view an example program that removes color from the provided video.


## Features
Currently, only the Yuv420p format is supported

## Future Features
* Proper error types for error handling
* Support more popular YUV formats
* Improved documentation

## Disclaimer
This crate is still in development and has not been properly tested. Use at your own risk

