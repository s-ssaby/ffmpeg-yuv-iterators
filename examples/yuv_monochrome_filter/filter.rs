use ez_ffmpeg::filter::frame_filter::FrameFilter;
use ez_ffmpeg::AVMediaType;
use ffmpeg_yuv_iterators::yuv420p::Yuv420pFrame;


pub struct MonochromeFilter();

impl MonochromeFilter {
    pub fn new() -> Self {
        Self()
    }
}

impl FrameFilter for MonochromeFilter {
    fn media_type(&self) -> AVMediaType {
        AVMediaType::AVMEDIA_TYPE_VIDEO
    }

    fn filter_frame(
            &mut self,
            frame: ez_ffmpeg::Frame,
            _ctx: &ez_ffmpeg::filter::frame_filter_context::FrameFilterContext,
        ) -> Result<Option<ez_ffmpeg::Frame>, String> {
        unsafe {
            if frame.as_ptr().is_null() || frame.is_empty() {
                return Ok(Some(frame));
            }
        }

      
        let mut yuv_frame = unsafe { Yuv420pFrame::new(frame.into())? };
        for yuv_box in yuv_frame.iter_mut() {
            *yuv_box.u = 128;
            *yuv_box.v = 128;
        }

        Ok(Some(yuv_frame.to_frame()))
    }
}

