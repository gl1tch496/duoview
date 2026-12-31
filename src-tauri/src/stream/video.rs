//! Captures and encodes on a thread of its own, away from the network code.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use tokio::sync::{
    mpsc::{self, error::TrySendError},
    watch,
};

use crate::{
    capture::{Capture, Gpu, Next, SystemThread},
    display::{self, Display},
    encode::{EncodedFrame, Encoder, FRAME_RATE, video_size},
    error::{AppError, Result},
    settings::Settings,
};

/// Sends the picture again when nothing changes. The repeats sharpen it, and they
/// repair a phone that missed something.
const REPEAT: Duration = Duration::from_millis(500);
/// How many times to repeat at that pace. A still screen then needs very little.
const QUICK_REPEATS: u32 = 6;
const SLOW_REPEAT: Duration = Duration::from_secs(2);
/// Full frames are large, so requests for them are limited.
const FULL_FRAME_GAP: Duration = Duration::from_millis(400);

/// How much too early a frame may be. Frames never arrive perfectly evenly, and
/// without this every slightly early one would be skipped.
const EARLY: Duration = Duration::from_millis(4);

pub enum Message {
    Started {
        display: Display,
        size: (u32, u32),
        hardware: bool,
    },
    Frame(EncodedFrame),
    Failed(AppError),
}

#[derive(Default)]
struct Control {
    stop: AtomicBool,
    full_frame: AtomicBool,
    /// What the network can carry, in bits per second. 0 means not known yet.
    bitrate: AtomicU32,
}

/// The running video. It stops when dropped.
pub struct Video {
    control: Arc<Control>,
    pub messages: mpsc::Receiver<Message>,
}

impl Video {
    pub fn start(settings: watch::Receiver<Settings>) -> Self {
        let control = Arc::new(Control::default());
        let (sender, messages) = mpsc::channel(4);
        let shared = Arc::clone(&control);
        thread::spawn(move || {
            if let Err(error) = run(&shared, settings, &sender) {
                let _ = sender.blocking_send(Message::Failed(error));
            }
        });
        Self { control, messages }
    }

    /// Asks for a frame that does not depend on earlier ones.
    pub fn request_full_frame(&self) {
        self.control.full_frame.store(true, Ordering::Relaxed);
    }

    pub fn set_available_bitrate(&self, bitrate: u32) {
        self.control.bitrate.store(bitrate, Ordering::Relaxed);
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Relaxed);
    }
}

fn run(
    control: &Control,
    mut settings: watch::Receiver<Settings>,
    sender: &mpsc::Sender<Message>,
) -> Result<()> {
    let _system = SystemThread::start()?;
    let clock = Instant::now();
    // Each round shows one screen at one size.
    while !control.stop.load(Ordering::Relaxed) {
        show(control, &mut settings, sender, clock)?;
    }
    Ok(())
}

fn show(
    control: &Control,
    settings: &mut watch::Receiver<Settings>,
    sender: &mpsc::Sender<Message>,
    clock: Instant,
) -> Result<()> {
    let current = settings.borrow_and_update().clone();
    let display = display::find(current.display_id.as_deref())?;
    let gpu = Gpu::for_display(&display)?;
    let capture = Capture::start(&gpu, &display)?;
    let size = video_size(capture.size(), current.quality.max_side());
    let limit = current.quality.max_bitrate();
    let allowed = || match control.bitrate.load(Ordering::Relaxed) {
        0 => limit / 2,
        available => available.min(limit),
    };
    let mut bitrate = allowed();
    let mut encoder = Encoder::new(&gpu, capture.size(), size, bitrate)?;
    let started = Message::Started {
        display,
        size,
        hardware: encoder.is_hardware(),
    };
    if sender.blocking_send(started).is_err() {
        return Ok(());
    }

    let interval = Duration::from_secs(1) / FRAME_RATE;
    let mut last_sent: Option<Instant> = None;
    let mut due: Option<Instant> = None;
    let mut repeats = 0;
    // From the screen's clock to `clock`, and the time stamp sent last.
    let mut shift = i64::MAX;
    let mut last_time = 0;
    let mut last_full: Option<Instant> = None;
    control.full_frame.store(true, Ordering::Relaxed);

    while !control.stop.load(Ordering::Relaxed) {
        if settings.has_changed().unwrap_or(true) {
            let new = settings.borrow_and_update();
            if new.display_id != current.display_id || new.quality != current.quality {
                // `run` starts again and reads the settings itself.
                return Ok(());
            }
        }

        // Fast screens send more frames than the phone gets. Waiting first means
        // that the newest one is used.
        if let Some(due) = due {
            thread::sleep(due.saturating_duration_since(Instant::now() + EARLY));
        }
        let mut shown_at = None;
        let changed = match capture.next(Duration::from_millis(30))? {
            Next::Frame(frame) => {
                shown_at = Some(frame.time);
                encoder.load(&frame.texture)?;
                true
            }
            Next::Unchanged => false,
            Next::Resized => return Ok(()),
            Next::Closed => return Err(AppError::DisplayMissing),
        };

        let full = control.full_frame.load(Ordering::Relaxed)
            && last_full.is_none_or(|at| at.elapsed() > FULL_FRAME_GAP);
        let pause = if repeats < QUICK_REPEATS {
            REPEAT
        } else {
            SLOW_REPEAT
        };
        if !changed && !full && last_sent.is_some_and(|at| at.elapsed() < pause) {
            continue;
        }
        repeats = if changed { 0 } else { repeats + 1 };

        let target = allowed();
        if target.abs_diff(bitrate) > bitrate / 10 {
            bitrate = target;
            encoder.set_bitrate(bitrate);
        }

        // Counts from when this frame was due, so that encoding does not add to the
        // interval. After a pause it starts again from now.
        let now = Instant::now();
        due = Some(due.map_or(now, |due| due.max(now - EARLY)) + interval);

        // The phone plays frames by their time stamps. The time the screen showed a
        // frame is even, while the time it gets here is not.
        let mut time = (clock.elapsed().as_nanos() / 100) as i64;
        if let Some(shown_at) = shown_at {
            shift = shift.min(time - shown_at);
            time = shown_at + shift;
        }
        time = time.max(last_time + 1);
        last_time = time;

        let frames = encoder.encode(time, full)?;
        last_sent = Some(Instant::now());
        if full && !frames.is_empty() {
            last_full = last_sent;
            control.full_frame.store(false, Ordering::Relaxed);
        }
        for frame in frames {
            match sender.try_send(Message::Frame(frame)) {
                Ok(()) => {}
                // The network is behind. Later frames build on the lost one, so the
                // phone needs a full one.
                Err(TrySendError::Full(_)) => control.full_frame.store(true, Ordering::Relaxed),
                Err(TrySendError::Closed(_)) => return Ok(()),
            }
        }
    }
    Ok(())
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use windows::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };

    use super::*;

    /// The processor time this program has used.
    fn processor_time() -> Duration {
        let mut times = [FILETIME::default(); 4];
        let [created, ended, kernel, user] = &mut times;
        // SAFETY: the pointers are valid for the call.
        unsafe { GetProcessTimes(GetCurrentProcess(), created, ended, kernel, user) }.unwrap();
        let ticks =
            |time: &FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
        Duration::from_nanos((ticks(&times[2]) + ticks(&times[3])) * 100)
    }

    /// Measures how evenly frames leave. It needs a screen where something moves
    /// all the time, named by `DUOVIEW_TEST_DISPLAY` if it is not the main one.
    /// Run it with `cargo test measure_pace -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a moving screen and a graphics card"]
    fn measure_pace() {
        let (_settings, receiver) = watch::channel(Settings {
            quality: crate::settings::Quality::Smooth,
            display_id: std::env::var("DUOVIEW_TEST_DISPLAY").ok(),
            ..Settings::default()
        });
        let mut video = Video::start(receiver);
        video.set_available_bitrate(6_000_000);

        let (mut stamps, mut arrivals, mut bytes) = (Vec::new(), Vec::new(), Vec::new());
        let mut begin: Option<(Instant, Duration)> = None;
        while begin.is_none_or(|(at, _)| at.elapsed() < Duration::from_secs(8)) {
            match video.messages.blocking_recv().expect("the video runs") {
                Message::Started { size, hardware, .. } => {
                    println!("{size:?}, hardware: {hardware}");
                    begin = Some((Instant::now(), processor_time()));
                }
                Message::Frame(frame) => {
                    stamps.push(frame.time as f64 / 10_000.0);
                    arrivals.push(Instant::now());
                    bytes.push(frame.data.len());
                }
                Message::Failed(error) => panic!("{error}"),
            }
        }
        let (at, before) = begin.unwrap();
        let wall = at.elapsed().as_secs_f64();
        let gaps = |mut gaps: Vec<f64>| {
            gaps.sort_by(f64::total_cmp);
            let part = |part: f64| gaps[(gaps.len() as f64 * part) as usize];
            format!(
                "median {:.1}, 95% {:.1}, 99% {:.1} ms",
                part(0.5),
                part(0.95),
                part(0.99)
            )
        };
        println!("{:.1} frames per second", stamps.len() as f64 / wall);
        println!(
            "time stamps: {}",
            gaps(stamps.windows(2).map(|p| p[1] - p[0]).collect())
        );
        println!(
            "arrivals: {}",
            gaps(
                arrivals
                    .windows(2)
                    .map(|p| (p[1] - p[0]).as_secs_f64() * 1000.0)
                    .collect()
            )
        );
        println!(
            "{:.1} Mbps, largest later frame {} kB",
            bytes.iter().sum::<usize>() as f64 * 8.0 / 1e6 / wall,
            bytes.iter().skip(30).max().unwrap() / 1000
        );
        println!(
            "{:.1}% of one processor core",
            (processor_time() - before).as_secs_f64() / wall * 100.0
        );
    }
}
