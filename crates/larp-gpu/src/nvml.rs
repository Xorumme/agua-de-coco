//! The card's load, temperature, power and clock, from NVIDIA's own monitoring library (`nvml.dll`, which
//! the driver puts in System32), for the detailed stats panel of Agua de Coco. Read off the frame path and
//! only while that panel shows; nothing is changed on the card, and no rights are asked for.

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{PCSTR, w};

type Device = *mut c_void;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Card {
    /// Percent of the time the card had work.
    pub(crate) busy: Option<u32>,
    pub(crate) celsius: Option<u32>,
    pub(crate) watts: Option<u32>,
    pub(crate) mhz: Option<u32>,
}

/// `nvmlUtilization_t`.
#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: u32,
    memory: u32,
}

struct Library {
    device: usize,
    utilization: unsafe extern "C" fn(Device, *mut Utilization) -> i32,
    temperature: unsafe extern "C" fn(Device, u32, *mut u32) -> i32,
    power: unsafe extern "C" fn(Device, *mut u32) -> i32,
    clock: unsafe extern "C" fn(Device, u32, *mut u32) -> i32,
}

/// `NVML_SUCCESS`, `NVML_TEMPERATURE_GPU` and `NVML_CLOCK_GRAPHICS` are all 0 in `nvml.h`.
const OK: i32 = 0;
const GPU_SENSOR: u32 = 0;
const GRAPHICS_CLOCK: u32 = 0;

fn open() -> Option<Library> {
    // SAFETY: the driver's library from System32 alone; each entry is checked and has the signature that
    // `nvml.h` gives it; the device is asked for after the library's start succeeded.
    unsafe {
        let dll = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let entry = |name: &std::ffi::CStr| GetProcAddress(dll, PCSTR::from_raw(name.as_ptr().cast()));
        let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(entry(c"nvmlInit_v2")?);
        let first: unsafe extern "C" fn(u32, *mut Device) -> i32 = std::mem::transmute(entry(c"nvmlDeviceGetHandleByIndex_v2")?);
        let utilization = std::mem::transmute(entry(c"nvmlDeviceGetUtilizationRates")?);
        let temperature = std::mem::transmute(entry(c"nvmlDeviceGetTemperature")?);
        let power = std::mem::transmute(entry(c"nvmlDeviceGetPowerUsage")?);
        let clock = std::mem::transmute(entry(c"nvmlDeviceGetClockInfo")?);
        let mut device: Device = std::ptr::null_mut();
        (init() == OK && first(0, &mut device) == OK && !device.is_null())
            .then_some(Library { device: device as usize, utilization, temperature, power, clock })
    }
}

/// The first NVIDIA card's figures; `None` on a PC without one.
pub(crate) fn read() -> Option<Card> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    let l = LIBRARY.get_or_init(open).as_ref()?;
    let device = l.device as Device;
    let one = |ask: &dyn Fn(*mut u32) -> i32| {
        let mut v = 0;
        (ask(&mut v) == OK).then_some(v)
    };
    let mut load = Utilization::default();
    // SAFETY: the library's own handle, and room for what each call writes.
    unsafe {
        Some(Card {
            busy: ((l.utilization)(device, &mut load) == OK).then_some(load.gpu),
            celsius: one(&|v| (l.temperature)(device, GPU_SENSOR, v)),
            watts: one(&|v| (l.power)(device, v)).map(|milliwatts| (milliwatts + 500) / 1000),
            mhz: one(&|v| (l.clock)(device, GRAPHICS_CLOCK, v)),
        })
    }
}

#[cfg(test)]
#[test]
fn what_the_library_says_is_believable_where_there_is_one() {
    let Some(card) = read() else { return };
    let started = std::time::Instant::now();
    let again = read().expect("still there");
    eprintln!("{card:?} {again:?} in {:?}", started.elapsed());
    assert!(again.busy.is_none_or(|v| v <= 100) && again.celsius.is_none_or(|v| (5..120).contains(&v)));
    assert!(again.watts.is_none_or(|v| v < 1500) && again.mhz.is_none_or(|v| v < 6000));
}
