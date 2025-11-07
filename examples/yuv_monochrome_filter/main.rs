mod filter;

use ez_ffmpeg::{filter::frame_pipeline_builder::FramePipelineBuilder, stream_info::StreamInfo, AVMediaType, FfmpegContext, Input, Output};
use ez_ffmpeg::stream_info::find_video_stream_info;

use crate::filter::MonochromeFilter;


fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        panic!("Please provide a video file name")
    }
    let file_path = &args[1];
    let video_codec_name;
    let video_width;
    let video_height;
    let has_video;
    match find_video_stream_info(file_path) {
        Ok(Some(StreamInfo::Video {codec_name, height, width, ..} )) => {
            video_codec_name = codec_name;
            video_height = height;
            video_width = width;
            has_video = true;
        },
        Ok(_) => panic!("No video stream found for {}", file_path),
        Err(e) => panic!("Failed to find video stream: {}", e)
    }

    if has_video {
        if video_width <= 0 || video_height <= 0 {
            panic!("Invalid dimensions: width {}, height, {}", video_width, video_height);
        }
    }


    // Monochrome filtering
    let video_pipeline_builder: FramePipelineBuilder = AVMediaType::AVMEDIA_TYPE_VIDEO.into();
    let mono_filter = MonochromeFilter::new();
    let video_pipeline_builder = video_pipeline_builder.filter("mono", Box::new(mono_filter));

    println!("Codec: {}", video_codec_name);
    println!("Video dimensions: {} x {}", video_width, video_height);

    FfmpegContext::builder()
        .input(Input::from(file_path.as_str())
        )
        .output(
            Output::from("output.mp4")
                .add_frame_pipeline(video_pipeline_builder)
        ) // Output file with applied filter
        .build().unwrap() // Build the FFmpeg context
        .start().unwrap() // Start the FFmpeg processing
        .wait().unwrap(); // Wait for the process to finish
}


