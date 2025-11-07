use ffmpeg_next::sys::AVPixelFormat::AV_PIX_FMT_YUV420P;
use ffmpeg_next::util::frame::Frame;
const BOX_WIDTH: u32 = 2;

pub struct Yuv420pFrame {
    frame: Frame
}

impl Yuv420pFrame {
    /// Contracts to uphold:
    /// * Frame is a video frame of the format YUV420p
    /// * Frame data is well formatted, i.e, no part of the frame data contradicts any other part
    /// * Frame width and height must reflect actual data layout, etc
    pub unsafe fn new(frame: Frame) -> Result<Self, String> {
        // TODO: Better error handling for empty frame error or invalid format error
        if unsafe { frame.is_empty() } || unsafe { frame.as_ptr().is_null() } {
            return Err("Frame has invalid data".to_owned());
        }

        // corresponds to integer value of pixel format enum
        let av_frame = unsafe { *(frame.as_ptr()) };
        let format = av_frame.format;
        let frame_width = av_frame.width;
        let frame_height = av_frame.height;
        let y_plane_linesize = av_frame.linesize[0];
        let u_plane_linesize = av_frame.linesize[1];
        let v_plane_linesize = av_frame.linesize[2];

        if frame_width <= 0 || frame_height <= 0 {
            // TODO: Better error
            return Err("Invalid frame dimensions".to_string());
        }

        if y_plane_linesize <= 0 || u_plane_linesize <= 0 || v_plane_linesize <= 0 {
            return Err("Non-positive linesizes not supported".to_string());
        }

        if format != AV_PIX_FMT_YUV420P as i32 {
            // TODO: Include actual format found in error
            // TODO: Create custom error type to handle this case
            return Err(format!("Pixel format must be YUV420P. Actual format code {}", format));
        }

        Ok(Self {frame})
    }

    pub fn new_unchecked(frame: Frame) -> Self {
        Self {frame}
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    // TODO: Should these return u32 instead?
    pub fn height(&self) -> i32 {
        unsafe { (*self.frame.as_ptr()).height }
    }

    // TODO: Should these return u32 instead?
    pub fn width(&self) -> i32 {
        unsafe { (*self.frame.as_ptr()).width }
    }

    pub fn to_frame(self) -> Frame {
        self.frame
    }

    pub fn iter_mut<'a> (&'a mut self) -> IterMut<'a> {
        let av_frame = unsafe { *self.frame.as_ptr()};
        IterMut {frame: &mut self.frame, width_in_boxes: av_frame.width as u32/BOX_WIDTH, height_in_boxes: av_frame.height as u32/BOX_WIDTH, box_idx: 0 }
    }

    pub fn iter<'a>(&'a self) -> Iter<'a> {
        let av_frame = unsafe { *self.frame.as_ptr()};
        Iter {frame: &self.frame, width_in_boxes: av_frame.width as u32/BOX_WIDTH, height_in_boxes: av_frame.height as u32/BOX_WIDTH, box_idx: 0 }
    }
}

/// y\[0\] refers to top left, y\[1\] top right,
/// y\[2\] bottom left, and y\[3\] bottom right
// TODO!: Should pos be made private?
pub struct YuvBoxMut<'a> {
    pub pos: (u32, u32),
    pub y: [&'a mut u8; 4],
    pub u: &'a mut u8,
    pub v: &'a mut u8
}

/// y\[0\] refers to top left, y\[1\] top right,
/// y\[2\] bottom left, and y\[3\] bottom right
// TODO!: Should pos be made private?
pub struct YuvBox {
    pub pos: (u32, u32),
    pub y: [u8; 4],
    pub u: u8,
    pub v: u8
}

pub struct IterMut<'a> {
    frame: &'a mut Frame,
    width_in_boxes: u32,
    height_in_boxes: u32,
    box_idx: u32
}

pub struct Iter<'a> {
    frame: &'a Frame,
    width_in_boxes: u32,
    height_in_boxes: u32,
    box_idx: u32
}

impl <'a> Iterator for IterMut <'a> {
    type Item = YuvBoxMut<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let total_boxes = self.width_in_boxes*self.height_in_boxes;
        if self.box_idx < total_boxes {
            let av_frame = unsafe { *self.frame.as_ptr() };
            let y_planesize = av_frame.linesize[0];
            let u_planesize = av_frame.linesize[1];
            let v_planesize = av_frame.linesize[2];
            // Warning: Make sure to account for linesize when calculating indices
            unsafe {
                let y_data_start = av_frame.data[0];
                let u_data_start = av_frame.data[1];
                let v_data_start = av_frame.data[2];
                
                let y_top_left = (self.box_idx/self.width_in_boxes) *  BOX_WIDTH * y_planesize as u32 + (self.box_idx % self.width_in_boxes) * BOX_WIDTH;
                let y_bottom_left = y_top_left + y_planesize as u32; 
                let u_idx = (self.box_idx/self.width_in_boxes) * u_planesize as u32 + (self.box_idx % self.width_in_boxes);
                let v_idx = (self.box_idx/self.width_in_boxes) * v_planesize as u32 + (self.box_idx % self.width_in_boxes);

                let x_coord = (self.box_idx % self.width_in_boxes) * BOX_WIDTH;
                let y_coord = (self.box_idx/self.width_in_boxes) * BOX_WIDTH;
                self.box_idx += 1;

                Some(YuvBoxMut { pos: (x_coord, y_coord), y: 
                    [&mut *y_data_start.add(y_top_left as usize),
                    &mut *y_data_start.add((y_top_left + 1) as usize),
                    &mut *y_data_start.add(y_bottom_left as usize),
                    &mut *y_data_start.add((y_bottom_left + 1) as usize)],
                    u: &mut *u_data_start.add(u_idx as usize),
                    v: &mut *v_data_start.add(v_idx as usize)})
            }
        } else {
            None
        }
    }
}

impl <'a> Iterator for Iter<'a> {
    type Item = YuvBox;

    fn next(&mut self) -> Option<Self::Item> {
        let total_boxes = self.width_in_boxes*self.height_in_boxes;
        if self.box_idx < total_boxes {
            let av_frame = unsafe { *self.frame.as_ptr() };
            let y_planesize = av_frame.linesize[0];
            let u_planesize = av_frame.linesize[1];
            let v_planesize = av_frame.linesize[2];
            // Warning: Make sure to account for linesize when calculating indices
            unsafe {
                let y_data_start = av_frame.data[0];
                let u_data_start = av_frame.data[1];
                let v_data_start = av_frame.data[2];
                
                let y_top_left = (self.box_idx/self.width_in_boxes) *  BOX_WIDTH * y_planesize as u32 + (self.box_idx % self.width_in_boxes) * BOX_WIDTH;
                let y_bottom_left = y_top_left + y_planesize as u32; 
                let u_idx = (self.box_idx/self.width_in_boxes) * u_planesize as u32 + (self.box_idx % self.width_in_boxes);
                let v_idx = (self.box_idx/self.width_in_boxes) * v_planesize as u32 + (self.box_idx % self.width_in_boxes);

                let x_coord = (self.box_idx % self.width_in_boxes) * BOX_WIDTH;
                let y_coord = (self.box_idx/self.width_in_boxes) * BOX_WIDTH;
                self.box_idx += 1;

                Some(YuvBox { pos: (x_coord, y_coord), y: 
                    [*y_data_start.add(y_top_left as usize),
                    *y_data_start.add((y_top_left + 1) as usize),
                    *y_data_start.add(y_bottom_left as usize),
                    *y_data_start.add((y_bottom_left + 1) as usize)],
                    u: *u_data_start.add(u_idx as usize),
                    v: *v_data_start.add(v_idx as usize)})
            }
        } else {
            None
        }
    }
}