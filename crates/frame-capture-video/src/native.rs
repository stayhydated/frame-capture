//! In-process H.264 encoding through FFrames' software frame pool and muxer.

use std::{ffi::CString, io, num::NonZeroU32, path::Path, sync::Arc};

use fframes::{
    AVPixelFormat, EncoderOptions, EncoderOutput, FFramesLogger, RenderOptions, RgbaFrameConverter,
    SilentLogger,
    concatenator::AvPacketAutoFree,
    ffmpeg_sys_fframes::{AVCodecID, av_image_check_size},
};
use frame_capture::PixelSize;

pub(super) struct Encoder {
    output: fframes::Encoder,
    converter: RgbaFrameConverter,
    packet: AvPacketAutoFree,
    next_pts: i64,
}

impl Encoder {
    pub(super) fn new(path: &Path, size: PixelSize, fps: NonZeroU32) -> io::Result<Self> {
        // FFrames passes this path through a UTF-8 C string to libavformat.
        if path.to_str().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "FFrames requires a UTF-8 output directory",
            ));
        }
        // SAFETY: libav accepts a null logging context. This checks that strides
        // and padded image planes are addressable with libav's signed sizes.
        if unsafe { av_image_check_size(size.width(), size.height(), 0, std::ptr::null_mut()) } < 0
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "frame dimensions exceed the native encoder's limit",
            ));
        }
        let width = size.width() as i32;
        let height = size.height() as i32;
        let fps =
            i32::try_from(fps.get()).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let pixel_format = if width % 2 == 0 && height % 2 == 0 {
            AVPixelFormat::AV_PIX_FMT_YUV420P
        } else {
            AVPixelFormat::AV_PIX_FMT_YUV444P
        };
        let options = RenderOptions {
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec: Some(AVCodecID::AV_CODEC_ID_H264),
                pixel_format,
                // Let x264 choose the profile for 4:2:0 or 4:4:4. FFrames'
                // default animation preset forces Main, which rejects 4:4:4.
                codec_params: Some(&[("crf", "23")]),
                ..Default::default()
            },
            ..Default::default()
        };
        let logger: Arc<dyn FFramesLogger> = Arc::new(SilentLogger);
        // SAFETY: sizes and rate are positive and representable. FFrames owns
        // the newly opened stream and copies settings during initialization.
        let output = unsafe {
            fframes::Encoder::new(
                EncoderOutput::Final { with_audio: false },
                width,
                height,
                fps,
                path,
                &options,
                &logger,
            )
        }
        .map_err(encoding_error)?;
        let converter = RgbaFrameConverter::with_matrix(
            pixel_format,
            options.video_encoder_options.color_matrix,
            width,
            height,
        )
        .map_err(encoding_error)?;
        let mut packet = AvPacketAutoFree::new();
        if packet.get().is_null() {
            return Err(io::Error::other("could not allocate an encoder packet"));
        }
        Ok(Self {
            output,
            converter,
            packet,
            next_pts: 0,
        })
    }

    pub(super) fn write_rgba(&mut self, pixels: &[u8]) -> io::Result<()> {
        let next = self
            .next_pts
            .checked_add(1)
            .ok_or_else(|| io::Error::other("video timestamp overflow"))?;
        let frame = self.converter.convert(pixels).map_err(encoding_error)?;
        // SAFETY: the converter and video stream share dimensions and format.
        // The allocated scratch packet is exclusively borrowed throughout the call.
        unsafe {
            self.output
                .send_video_frame(&frame, self.next_pts, self.packet.get())
        }
        .map_err(encoding_error)?;
        self.next_pts = next;
        Ok(())
    }

    pub(super) fn finish(self, path: &Path) -> io::Result<()> {
        // SAFETY: finish consumes the sole writer and flushes its own stream once.
        // Dropping the encoder then writes the MP4 trailer and closes the file.
        unsafe { self.output.flush_stream(&self.output.video_stream) }.map_err(encoding_error)?;
        let frames = self.next_pts;
        drop(self);
        // FFrames writes the trailer in Drop, which cannot report an I/O error.
        // Read back the finalized sample table before publishing the staged file.
        verify_sample_count(path, frames)
    }
}

fn encoding_error(error: fframes::RenderEncodingError) -> io::Error {
    io::Error::other(error.to_string())
}

fn verify_sample_count(path: &Path, expected: i64) -> io::Result<()> {
    use fframes::ffmpeg_sys_fframes::{avformat_close_input, avformat_open_input};
    let filename = CString::new(path.as_os_str().as_encoded_bytes())?;
    let mut input = std::ptr::null_mut();
    // SAFETY: libav allocates the context and releases it on failure. On
    // success the stream array is valid until we close the input below.
    let count = unsafe {
        let result = avformat_open_input(
            &raw mut input,
            filename.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        if result < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                fframes::av_error_to_string(result),
            ));
        }
        let count = ((*input).nb_streams == 1).then(|| (**(*input).streams).nb_frames);
        avformat_close_input(&raw mut input);
        count
    };
    if count != Some(expected) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("expected {expected} frames in the finalized MP4, found {count:?}"),
        ));
    }
    Ok(())
}
