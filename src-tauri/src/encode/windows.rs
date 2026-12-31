//! Encodes with Media Foundation, which reaches the encoders of NVIDIA, Intel and
//! AMD. When none works, it uses the encoder that is part of Windows.

use std::{
    mem::ManuallyDrop,
    ptr, slice,
    thread::sleep,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::LUID,
        Graphics::{
            Direct3D11::{
                D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
                D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, ID3D11DeviceContext, ID3D11Texture2D,
            },
            Dxgi::Common::{DXGI_FORMAT_NV12, DXGI_SAMPLE_DESC},
        },
        Media::MediaFoundation::*,
        System::{Com::CoTaskMemFree, Variant::VARIANT},
    },
    core::{GUID, Interface, Result as WinResult},
};

use super::{EncodedFrame, FRAME_RATE, has_unit, windows_convert::Converter};
use crate::{
    capture::Gpu,
    error::{AppError, Result},
};

/// How long to wait for the encoder before going on without its frame.
const PATIENCE: Duration = Duration::from_millis(100);

pub struct Encoder {
    converter: Converter,
    transform: IMFTransform,
    controls: Option<ICodecAPI>,
    mode: Mode,
    size: (u32, u32),
}

enum Mode {
    /// Takes frames from the GPU, and reports through events when it is ready.
    Hardware {
        events: IMFMediaEventGenerator,
        /// Frames the encoder has asked for and not received yet.
        wanted: u32,
        _manager: IMFDXGIDeviceManager,
    },
    /// Takes frames from main memory.
    Software {
        context: ID3D11DeviceContext,
        staging: ID3D11Texture2D,
    },
}

impl Encoder {
    pub fn new(gpu: &Gpu, from: (u32, u32), to: (u32, u32), bitrate: u32) -> Result<Self> {
        Self::hardware(gpu, from, to, bitrate)
            .or_else(|_| Self::software(gpu, from, to, bitrate))
            .map_err(AppError::system("start the video encoder"))
    }

    pub fn is_hardware(&self) -> bool {
        matches!(self.mode, Mode::Hardware { .. })
    }

    fn hardware(gpu: &Gpu, from: (u32, u32), to: (u32, u32), bitrate: u32) -> WinResult<Self> {
        // SAFETY: Media Foundation runs on this thread, see `SystemThread`.
        unsafe {
            let transform = find(
                MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER,
                Some(gpu.luid),
            )?;
            let attributes = transform.GetAttributes()?;
            attributes.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)?;

            let (mut token, mut manager) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
            let manager = manager.expect("Windows returned a device manager");
            manager.ResetDevice(&gpu.device, token)?;
            transform.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, manager.as_raw() as usize)?;

            let mode = Mode::Hardware {
                events: transform.cast()?,
                wanted: 0,
                _manager: manager,
            };
            Self::start(gpu, transform, mode, from, to, bitrate)
        }
    }

    fn software(gpu: &Gpu, from: (u32, u32), to: (u32, u32), bitrate: u32) -> WinResult<Self> {
        // SAFETY: as in `hardware`.
        unsafe {
            let transform = find(MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER, None)?;
            let mut staging = None;
            gpu.device.CreateTexture2D(
                &D3D11_TEXTURE2D_DESC {
                    Width: to.0,
                    Height: to.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_NV12,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                },
                None,
                Some(&mut staging),
            )?;
            let mode = Mode::Software {
                context: gpu.context.clone(),
                staging: staging.expect("Windows returned a texture"),
            };
            Self::start(gpu, transform, mode, from, to, bitrate)
        }
    }

    unsafe fn start(
        gpu: &Gpu,
        transform: IMFTransform,
        mode: Mode,
        from: (u32, u32),
        to: (u32, u32),
        bitrate: u32,
    ) -> WinResult<Self> {
        let encoder = Self {
            converter: Converter::new(gpu, from, to)?,
            controls: transform.cast().ok(),
            transform,
            mode,
            size: to,
        };
        // Encoders differ in what they accept, so every control is optional.
        encoder.control(&CODECAPI_AVLowLatencyMode, true.into());
        encoder.control(
            &CODECAPI_AVEncCommonRateControlMode,
            (eAVEncCommonRateControlMode_CBR.0 as u32).into(),
        );
        encoder.control(&CODECAPI_AVEncCommonMeanBitRate, bitrate.into());
        encoder.control(&CODECAPI_AVEncMPVDefaultBPictureCount, 0u32.into());
        // Phones ask for a full frame when they need one, so a rare one is enough.
        encoder.control(&CODECAPI_AVEncMPVGOPSize, (FRAME_RATE * 20).into());

        // SAFETY: the types and messages are used in the order the encoder expects.
        unsafe {
            let output = video_type(&MFVideoFormat_H264, to)?;
            output.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
            // Every phone browser can decode this profile.
            output.SetUINT32(
                &MF_MT_MPEG2_PROFILE,
                eAVEncH264VProfile_ConstrainedBase.0 as u32,
            )?;
            encoder.transform.SetOutputType(0, &output, 0)?;
            encoder
                .transform
                .SetInputType(0, &video_type(&MFVideoFormat_NV12, to)?, 0)?;
            encoder
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            encoder
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        }
        Ok(encoder)
    }

    fn control(&self, name: &GUID, value: VARIANT) {
        if let Some(controls) = &self.controls {
            // SAFETY: both pointers are valid during the call.
            let _ = unsafe { controls.SetValue(name, &value) };
        }
    }

    pub fn set_bitrate(&self, bitrate: u32) {
        self.control(&CODECAPI_AVEncCommonMeanBitRate, bitrate.into());
    }

    /// Converts a new frame. `encode` then uses it, as often as needed.
    pub fn load(&mut self, frame: &ID3D11Texture2D) -> Result<()> {
        self.converter
            .convert(frame)
            .map_err(AppError::system("prepare a frame"))
    }

    /// Encodes the last loaded frame. A full frame does not depend on earlier ones.
    pub fn encode(&mut self, time: i64, full: bool) -> Result<Vec<EncodedFrame>> {
        // SAFETY: Media Foundation runs on this thread, see `SystemThread`.
        unsafe { self.encode_frame(time, full) }.map_err(AppError::system("encode a frame"))
    }

    unsafe fn encode_frame(&mut self, time: i64, full: bool) -> WinResult<Vec<EncodedFrame>> {
        let mut encoded = Vec::new();
        let Some(texture) = self.converter.newest().cloned() else {
            return Ok(encoded);
        };
        // SAFETY: see `encode`.
        unsafe {
            if !self.wait(&mut encoded, |mode, _| {
                !matches!(mode, Mode::Hardware { wanted: 0, .. })
            })? {
                return Ok(encoded);
            }

            let sample = MFCreateSample()?;
            sample.AddBuffer(&self.buffer(&texture)?)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(10_000_000 / i64::from(FRAME_RATE))?;
            if full {
                self.control(&CODECAPI_AVEncVideoForceKeyFrame, 1u32.into());
            }
            self.transform.ProcessInput(0, &sample, 0)?;

            match &mut self.mode {
                Mode::Hardware { wanted, .. } => {
                    *wanted -= 1;
                    let before = encoded.len();
                    self.wait(&mut encoded, |_, count| count > before)?;
                }
                Mode::Software { .. } => {
                    while let Some(frame) = self.take()? {
                        encoded.push(frame);
                    }
                }
            }
        }
        Ok(encoded)
    }

    /// Handles encoder events until `done`, and returns false if that takes too long.
    unsafe fn wait(
        &mut self,
        encoded: &mut Vec<EncodedFrame>,
        done: impl Fn(&Mode, usize) -> bool,
    ) -> WinResult<bool> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let mut ready = 0;
            if let Mode::Hardware { events, wanted, .. } = &mut self.mode {
                // SAFETY: plain COM calls. Without an event, GetEvent returns an error.
                unsafe {
                    while let Ok(event) = events.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                        event.GetStatus()?.ok()?;
                        let kind = event.GetType()?;
                        if kind == METransformNeedInput.0 as u32 {
                            *wanted += 1;
                        } else if kind == METransformHaveOutput.0 as u32 {
                            ready += 1;
                        }
                    }
                }
            }
            for _ in 0..ready {
                // SAFETY: the encoder said it has this output.
                encoded.extend(unsafe { self.take()? });
            }
            if done(&self.mode, encoded.len()) {
                return Ok(true);
            }
            if Instant::now() > deadline {
                return Ok(false);
            }
            sleep(Duration::from_micros(500));
        }
    }

    /// Takes one encoded frame, if there is one.
    unsafe fn take(&mut self) -> WinResult<Option<EncodedFrame>> {
        // SAFETY: the output structure is released on every path.
        unsafe {
            let info = self.transform.GetOutputStreamInfo(0)?;
            let own = (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0
                | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32;
            let sample = if info.dwFlags & own != 0 {
                None
            } else {
                let sample = MFCreateSample()?;
                sample.AddBuffer(&MFCreateMemoryBuffer(info.cbSize)?)?;
                Some(sample)
            };
            let mut output = MFT_OUTPUT_DATA_BUFFER {
                pSample: ManuallyDrop::new(sample),
                ..Default::default()
            };
            let mut status = 0;
            let result = self
                .transform
                .ProcessOutput(0, slice::from_mut(&mut output), &mut status);
            let sample = ManuallyDrop::take(&mut output.pSample);
            ManuallyDrop::drop(&mut output.pEvents);

            match result {
                Ok(()) => {}
                Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(None),
                Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    let output = self.transform.GetOutputAvailableType(0, 0)?;
                    self.transform.SetOutputType(0, &output, 0)?;
                    return Ok(None);
                }
                Err(error) => return Err(error),
            }
            let Some(sample) = sample else {
                return Ok(None);
            };
            let mut data = read(&sample.ConvertToContiguousBuffer()?)?;
            // A full frame (type 5) needs the stream description (type 7) with it.
            if has_unit(&data, 5) && !has_unit(&data, 7) {
                let mut described = self.description()?;
                described.append(&mut data);
                data = described;
            }
            Ok(Some(EncodedFrame {
                data,
                time: sample.GetSampleTime()?,
            }))
        }
    }

    unsafe fn description(&self) -> WinResult<Vec<u8>> {
        // SAFETY: the vector has the length that the encoder reports.
        unsafe {
            let output = self.transform.GetOutputCurrentType(0)?;
            let mut header = vec![0; output.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER)? as usize];
            output.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut header, None)?;
            Ok(header)
        }
    }

    unsafe fn buffer(&self, texture: &ID3D11Texture2D) -> WinResult<IMFMediaBuffer> {
        // SAFETY: rows are copied within the sizes that Windows reports.
        unsafe {
            let Mode::Software { context, staging } = &self.mode else {
                let buffer = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, texture, 0, false)?;
                buffer.SetCurrentLength(buffer.cast::<IMF2DBuffer>()?.GetContiguousLength()?)?;
                return Ok(buffer);
            };
            let (width, rows) = (self.size.0 as usize, self.size.1 as usize * 3 / 2);
            let buffer = MFCreateMemoryBuffer((width * rows) as u32)?;

            context.CopyResource(staging, texture);
            let mut pixels = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut pixels))?;
            let mut target = ptr::null_mut();
            let locked = buffer.Lock(&mut target, None, None);
            if locked.is_ok() {
                // NV12 keeps the colors in half as many rows right below the brightness.
                for row in 0..rows {
                    ptr::copy_nonoverlapping(
                        pixels
                            .pData
                            .cast::<u8>()
                            .add(row * pixels.RowPitch as usize),
                        target.add(row * width),
                        width,
                    );
                }
            }
            context.Unmap(staging, 0);
            locked?;
            buffer.Unlock()?;
            buffer.SetCurrentLength((width * rows) as u32)?;
            Ok(buffer)
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: the encoder is not used after this.
        unsafe {
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
            if self.is_hardware()
                && let Ok(shutdown) = self.transform.cast::<IMFShutdown>()
            {
                let _ = shutdown.Shutdown();
            }
        }
    }
}

/// Finds an H.264 encoder, on one graphics card if asked.
unsafe fn find(flags: MFT_ENUM_FLAG, card: Option<LUID>) -> WinResult<IMFTransform> {
    let input = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_NV12,
    };
    let output = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    // SAFETY: Windows returns an array of `count` entries, which is freed below.
    unsafe {
        let mut filter = None;
        MFCreateAttributes(&mut filter, 1)?;
        let filter = filter.expect("Windows returned attributes");
        if let Some(card) = card {
            let bytes = slice::from_raw_parts((&raw const card).cast::<u8>(), size_of::<LUID>());
            filter.SetBlob(&MFT_ENUM_ADAPTER_LUID, bytes)?;
        }
        let (mut found, mut count) = (ptr::null_mut::<Option<IMFActivate>>(), 0);
        MFTEnum2(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            Some(&input),
            Some(&output),
            &filter,
            &mut found,
            &mut count,
        )?;
        let mut transform = Err(MF_E_TOPO_CODEC_NOT_FOUND.into());
        for index in 0..count as usize {
            // Reading moves each entry out, so all of them are released.
            if let Some(activate) = found.add(index).read()
                && transform.is_err()
            {
                transform = activate.ActivateObject();
            }
        }
        CoTaskMemFree(Some(found.cast()));
        transform
    }
}

unsafe fn video_type(format: &GUID, (width, height): (u32, u32)) -> WinResult<IMFMediaType> {
    let pair = |a: u32, b: u32| u64::from(a) << 32 | u64::from(b);
    // SAFETY: plain COM calls on a new object.
    unsafe {
        let video = MFCreateMediaType()?;
        video.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        video.SetGUID(&MF_MT_SUBTYPE, format)?;
        video.SetUINT64(&MF_MT_FRAME_SIZE, pair(width, height))?;
        video.SetUINT64(&MF_MT_FRAME_RATE, pair(FRAME_RATE, 1))?;
        video.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
        video.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        // The colors `Converter` writes.
        video.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        video.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        video.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        video.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        Ok(video)
    }
}

unsafe fn read(buffer: &IMFMediaBuffer) -> WinResult<Vec<u8>> {
    let (mut start, mut length) = (ptr::null_mut(), 0);
    // SAFETY: the memory stays valid until Unlock, and is copied before that.
    unsafe {
        buffer.Lock(&mut start, None, Some(&mut length))?;
        let data = slice::from_raw_parts(start, length as usize).to_vec();
        buffer.Unlock()?;
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        capture::{Capture, Next, SystemThread},
        display,
    };

    /// Needs a real screen, so CI skips it. Run it with
    /// `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a screen and a graphics card"]
    fn both_encoders_encode_the_main_screen() {
        type Create = fn(&Gpu, (u32, u32), (u32, u32), u32) -> WinResult<Encoder>;
        let encoders: [(&str, Create); 2] = [
            ("hardware", Encoder::hardware),
            ("software", Encoder::software),
        ];

        let _system = SystemThread::start().unwrap();
        let display = display::find(None).unwrap();
        let gpu = Gpu::for_display(&display).unwrap();
        for (name, create) in encoders {
            let capture = Capture::start(&gpu, &display).unwrap();
            let mut encoder = create(&gpu, capture.size(), (1280, 720), 4_000_000).unwrap();
            let Next::Frame(frame) = capture.next(Duration::from_secs(2)).unwrap() else {
                panic!("no frame was captured");
            };
            encoder.load(&frame.texture).unwrap();

            let mut encoded = Vec::new();
            let start = Instant::now();
            for index in 0..30 {
                // The 20th frame is asked for as a full one.
                encoded.extend(encoder.encode(index * 166_667, index == 20).unwrap());
            }
            println!("{name}: {:?} for each frame", start.elapsed() / 30);

            assert!(encoded.len() >= 28, "{name} made {}", encoded.len());
            assert!(has_unit(&encoded[0].data, 7), "{name} has no description");
            let full: Vec<i64> = encoded
                .iter()
                .filter(|frame| has_unit(&frame.data, 5))
                .map(|frame| frame.time / 166_667)
                .collect();
            assert_eq!(full, [0, 20], "{name} full frames");
        }
    }
}
