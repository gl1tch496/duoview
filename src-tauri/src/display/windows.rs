//! Reads the screens from Windows.

use std::mem::size_of;

use windows::{
    Win32::{
        Devices::Display::{
            DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
            DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
            DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
            QueryDisplayConfig,
        },
        Foundation::{LPARAM, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
        },
        UI::WindowsAndMessaging::MONITORINFOF_PRIMARY,
    },
    core::BOOL,
};

use super::Display;
use crate::error::{AppError, Result};

pub fn list() -> Result<Vec<Display>> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: the callback only runs during this call, while `handles` is alive.
    unsafe { EnumDisplayMonitors(None, None, Some(collect), LPARAM(&raw mut handles as isize)) }
        .ok()
        .map_err(AppError::system("read the screens"))?;

    let names = monitor_names();
    let mut displays: Vec<Display> = handles
        .into_iter()
        .filter_map(|handle| describe(handle, &names))
        .collect();
    displays.sort_by_key(|display| (!display.primary, display.x, display.y));
    Ok(displays)
}

unsafe extern "system" fn collect(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    handles: LPARAM,
) -> BOOL {
    // SAFETY: `list` passes a pointer to its own vector.
    unsafe { (*(handles.0 as *mut Vec<HMONITOR>)).push(monitor) };
    true.into()
}

fn describe(handle: HMONITOR, names: &[(String, String)]) -> Option<Display> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: cbSize tells Windows that this is the larger EX structure.
    unsafe { GetMonitorInfoW(handle, (&raw mut info).cast::<MONITORINFO>()) }
        .ok()
        .ok()?;

    let id = text(&info.szDevice);
    let area = info.monitorInfo.rcMonitor;
    let name = names
        .iter()
        .find(|(device, name)| *device == id && !name.is_empty())
        .map(|(_, name)| name.clone())
        // Built-in laptop screens often have no name. "\\.\DISPLAY1" becomes "Screen 1".
        .unwrap_or_else(|| {
            let number: String = id.chars().filter(char::is_ascii_digit).collect();
            format!("Screen {number}")
        });

    Some(Display {
        id,
        name,
        x: area.left,
        y: area.top,
        width: area.right.abs_diff(area.left),
        height: area.bottom.abs_diff(area.top),
        primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        handle: handle.0 as isize,
    })
}

/// Pairs device names such as `\\.\DISPLAY1` with the monitor's own name.
fn monitor_names() -> Vec<(String, String)> {
    let (mut path_count, mut mode_count) = (0, 0);
    // SAFETY: both counts point to local variables.
    let sizes = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
    };
    if sizes.is_err() {
        return Vec::new();
    }
    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
    // SAFETY: the vectors have the lengths that the counts state.
    let query = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
    };
    if query.is_err() {
        return Vec::new();
    }
    paths.truncate(path_count as usize);

    paths
        .iter()
        .filter_map(|path| {
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: path.sourceInfo.adapterId,
                    id: path.sourceInfo.id,
                },
                ..Default::default()
            };
            let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                    size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
                    adapterId: path.targetInfo.adapterId,
                    id: path.targetInfo.id,
                },
                ..Default::default()
            };
            // SAFETY: each header states the size of the structure around it.
            let read = unsafe {
                DisplayConfigGetDeviceInfo(&mut source.header) == 0
                    && DisplayConfigGetDeviceInfo(&mut target.header) == 0
            };
            read.then(|| {
                (
                    text(&source.viewGdiDeviceName),
                    text(&target.monitorFriendlyDeviceName),
                )
            })
        })
        .collect()
}

fn text(wide: &[u16]) -> String {
    let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}
