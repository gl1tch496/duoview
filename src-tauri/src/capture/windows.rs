//! Uses Windows Graphics Capture, which hands over frames that stay on the GPU.

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError, sync_channel},
    time::Duration,
};

use windows::{
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::{
            Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem,
            GraphicsCaptureSession,
        },
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        SizeInt32,
    },
    Win32::{
        Foundation::{HANDLE, HMODULE, LUID},
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
            Direct3D11::{
                D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
                ID3D11Multithread, ID3D11Texture2D,
            },
            Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1},
            Gdi::HMONITOR,
        },
        Media::{
            MediaFoundation::{MF_VERSION, MFSTARTUP_LITE, MFShutdown, MFStartup},
            timeBeginPeriod, timeEndPeriod,
        },
        System::{
            Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
            Threading::{
                AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, GetCurrentProcess,
                PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
                PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION, PROCESS_POWER_THROTTLING_STATE,
                ProcessPowerThrottling, SetProcessInformation,
            },
            WinRT::{
                Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
                Graphics::Capture::IGraphicsCaptureItemInterop,
            },
        },
    },
    core::{IInspectable, Interface, factory, w},
};

use crate::{
    display::Display,
    error::{AppError, Result},
};

/// The shortest time between two captured frames. Longer times, and the default of
/// Windows 11, lose up to half of the frames of a 60 Hz screen. `stream/video.rs`
/// limits the frame rate instead.
const MIN_INTERVAL: Duration = Duration::from_millis(1);

/// Prepares a thread for the system's video APIs, and cleans up when dropped.
pub struct SystemThread {
    /// Set when Windows gave this thread the priority of video work.
    priority: Option<HANDLE>,
}

impl SystemThread {
    pub fn start() -> Result<Self> {
        // SAFETY: each call is undone once in `drop`, on the same thread.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .map_err(AppError::system("start video"))?;
            if let Err(error) = MFStartup(MF_VERSION, MFSTARTUP_LITE) {
                CoUninitialize();
                return Err(AppError::system("start video")(error));
            }
            // Timers are otherwise up to 16 ms late, which would delay the video.
            timeBeginPeriod(1);
        }
        allow_throttling(false);
        // SAFETY: undone in `drop`. The video also works without the priority.
        let priority = unsafe { AvSetMmThreadCharacteristicsW(w!("Capture"), &mut 0) }.ok();
        Ok(Self { priority })
    }
}

/// Windows 11 slows down programs whose window is hidden, and makes their timers
/// late. The video has to go on evenly then. Older versions ignore this.
fn allow_throttling(allow: bool) {
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        // Without a mask, Windows decides by itself again.
        ControlMask: if allow {
            0
        } else {
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED
                | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION
        },
        StateMask: 0,
    };
    // SAFETY: the pointer and size describe `state`, which outlives the call.
    unsafe {
        let _ = SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            (&raw const state).cast(),
            size_of_val(&state) as u32,
        );
    }
}

impl Drop for SystemThread {
    fn drop(&mut self) {
        allow_throttling(true);
        // SAFETY: undoes the calls in `start`.
        unsafe {
            if let Some(priority) = self.priority {
                let _ = AvRevertMmThreadCharacteristics(priority);
            }
            timeEndPeriod(1);
            let _ = MFShutdown();
            CoUninitialize();
        }
    }
}

/// The graphics card that drives a screen.
pub struct Gpu {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    /// Identifies the card, to find the video encoder on it.
    pub luid: LUID,
}

impl Gpu {
    /// Using the screen's own card avoids copying frames between two cards.
    pub fn for_display(display: &Display) -> Result<Self> {
        let adapter = adapter_of(HMONITOR(display.handle as *mut _))?;
        Self::create(&adapter).map_err(AppError::system("use the graphics card"))
    }

    fn create(adapter: &IDXGIAdapter1) -> windows::core::Result<Self> {
        let (mut device, mut context) = (None, None);
        // SAFETY: the pointers are valid for the call, and both are set on success.
        unsafe {
            D3D11CreateDevice(
                adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        let (device, context) = (
            device.expect("Windows returned a device"),
            context.expect("Windows returned a context"),
        );
        // The encoder uses the device from its own threads.
        // SAFETY: plain COM calls on valid objects.
        unsafe {
            let _ = context
                .cast::<ID3D11Multithread>()?
                .SetMultithreadProtected(true);
        }
        Ok(Self {
            device,
            context,
            luid: unsafe { adapter.GetDesc1()? }.AdapterLuid,
        })
    }
}

fn adapter_of(monitor: HMONITOR) -> Result<IDXGIAdapter1> {
    // SAFETY: these calls only read from the system.
    unsafe {
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(AppError::system("find the graphics card"))?;
        for adapter in (0..).map_while(|index| factory.EnumAdapters1(index).ok()) {
            for output in (0..).map_while(|index| adapter.EnumOutputs(index).ok()) {
                if output.GetDesc().is_ok_and(|desc| desc.Monitor == monitor) {
                    return Ok(adapter);
                }
            }
        }
    }
    Err(AppError::DisplayMissing)
}

pub enum Next {
    Frame(Frame),
    /// Nothing on the screen changed.
    Unchanged,
    /// The resolution changed, so capture has to start again.
    Resized,
    /// The screen was removed.
    Closed,
}

/// One captured frame. Dropping it gives the memory back to the system.
pub struct Frame {
    pub texture: ID3D11Texture2D,
    /// When the screen showed it, in units of 100 nanoseconds since the system started.
    pub time: i64,
    frame: Direct3D11CaptureFrame,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.frame.Close();
    }
}

pub struct Capture {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    arrived: Receiver<Signal>,
}

enum Signal {
    Frame,
    Closed,
}

impl Capture {
    pub fn start(gpu: &Gpu, display: &Display) -> Result<Self> {
        Self::open(gpu, HMONITOR(display.handle as *mut _))
            .map_err(AppError::system("capture the screen"))
    }

    fn open(gpu: &Gpu, monitor: HMONITOR) -> windows::core::Result<Self> {
        // SAFETY: plain COM calls. An outdated monitor handle returns an error.
        let (item, device) = unsafe {
            let item: GraphicsCaptureItem =
                factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?
                    .CreateForMonitor(monitor)?;
            let dxgi: IDXGIDevice = gpu.device.cast()?;
            let device: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
            (item, device)
        };
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;

        // One waiting signal is enough, because `next` takes the newest frame.
        let (sender, arrived) = sync_channel(2);
        let on_frame = sender.clone();
        pool.FrameArrived(
            &TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(move |_, _| {
                let _ = on_frame.try_send(Signal::Frame);
                Ok(())
            }),
        )?;
        item.Closed(
            &TypedEventHandler::<GraphicsCaptureItem, IInspectable>::new(move |_, _| {
                let _ = sender.try_send(Signal::Closed);
                Ok(())
            }),
        )?;

        let session = pool.CreateCaptureSession(&item)?;
        // Windows 11 can hide the yellow border. Windows 10 refuses, and keeps it.
        let _ = session.SetIsBorderRequired(false);
        // Older versions of Windows do not have this limit, and refuse.
        let _ = session.SetMinUpdateInterval(MIN_INTERVAL.into());
        session.StartCapture()?;
        Ok(Self {
            pool,
            session,
            size,
            arrived,
        })
    }

    pub fn size(&self) -> (u32, u32) {
        (self.size.Width as u32, self.size.Height as u32)
    }

    /// Waits for the newest frame.
    pub fn next(&self, wait: Duration) -> Result<Next> {
        match self.arrived.recv_timeout(wait) {
            Ok(Signal::Frame) => {}
            Ok(Signal::Closed) | Err(RecvTimeoutError::Disconnected) => return Ok(Next::Closed),
            Err(RecvTimeoutError::Timeout) => return Ok(Next::Unchanged),
        }
        let mut newest: Option<Direct3D11CaptureFrame> = None;
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            if let Some(older) = newest.replace(frame) {
                let _ = older.Close();
            }
        }
        let Some(frame) = newest else {
            return Ok(Next::Unchanged);
        };
        self.open_frame(frame)
            .map_err(AppError::system("read the screen"))
    }

    fn open_frame(&self, frame: Direct3D11CaptureFrame) -> windows::core::Result<Next> {
        if frame.ContentSize()? != self.size {
            let _ = frame.Close();
            return Ok(Next::Resized);
        }
        let time = frame.SystemRelativeTime()?.Duration;
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        // SAFETY: a captured surface is always a 2D texture.
        let texture = unsafe { access.GetInterface()? };
        Ok(Next::Frame(Frame {
            texture,
            time,
            frame,
        }))
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
