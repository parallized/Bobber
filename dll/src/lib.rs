use std::{
    ffi::{c_char, CString},
    ptr,
    sync::{Mutex, OnceLock},
    thread,
    time::Duration,
};

use windows::{
    core::PWSTR,
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{
            Endpoints::IAudioMeterInformation, eRender, IMMDevice, IMMDeviceCollection,
            IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        },
        System::Com::{
            StructuredStorage::{PropVariantClear, PropVariantToStringAlloc, PROPVARIANT},
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
        },
        UI::{
            Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
                KEYBD_EVENT_FLAGS, VIRTUAL_KEY,
            },
            Shell::PropertiesSystem::IPropertyStore,
        },
    },
};

#[repr(C)]
pub struct TestStruct {
    pub a: i32,
    pub b: *mut c_char,
}

#[derive(Default)]
struct CoreState {
    started: bool,
    devices: Vec<CString>,
    selected_idx: usize,
}

static CORE_STATE: OnceLock<Mutex<CoreState>> = OnceLock::new();

fn state() -> &'static Mutex<CoreState> {
    CORE_STATE.get_or_init(|| Mutex::new(CoreState::default()))
}

fn ensure_com() -> bool {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() || true }
}

fn sanitize_c_string(value: String) -> CString {
    let sanitized = value.replace('\0', " ");
    CString::new(sanitized).unwrap_or_else(|_| CString::new("Unknown Device").unwrap())
}

fn create_enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn get_device_collection() -> windows::core::Result<IMMDeviceCollection> {
    let enumerator = create_enumerator()?;
    unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }
}

fn get_device_friendly_name(device: &IMMDevice) -> windows::core::Result<String> {
    let store: IPropertyStore = unsafe { device.OpenPropertyStore(windows::Win32::System::Com::STGM_READ)? };
    let mut value: PROPVARIANT = unsafe { store.GetValue(&PKEY_Device_FriendlyName)? };

    unsafe {
        let text: PWSTR = PropVariantToStringAlloc(&value)?;

        let name = if text.is_null() {
            String::from("Unknown Device")
        } else {
            text.to_string().unwrap_or_else(|_| String::from("Unknown Device"))
        };

        if !text.is_null() {
            CoTaskMemFree(Some(text.0 as _));
        }
        PropVariantClear(&mut value).ok();

        Ok(name)
    }
}

fn refresh_devices() -> windows::core::Result<()> {
    ensure_com();

    let collection = get_device_collection()?;
    let count = unsafe { collection.GetCount()? } as usize;
    let mut devices = Vec::with_capacity(count);

    for index in 0..count {
        let device = unsafe { collection.Item(index as u32)? };
        let name = get_device_friendly_name(&device).unwrap_or_else(|_| format!("Device {}", index));
        devices.push(sanitize_c_string(name));
    }

    let mut core = state().lock().expect("lock core state");
    core.devices = devices;
    if core.selected_idx >= core.devices.len() {
        core.selected_idx = 0;
    }

    Ok(())
}

fn selected_device_meter() -> windows::core::Result<IAudioMeterInformation> {
    let selected_idx = state().lock().expect("lock core state").selected_idx;
    let collection = get_device_collection()?;
    let count = unsafe { collection.GetCount()? } as usize;

    if count == 0 {
        return Err(windows::core::Error::from_win32());
    }

    let safe_idx = selected_idx.min(count.saturating_sub(1));
    let device = unsafe { collection.Item(safe_idx as u32)? };
    unsafe { device.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None) }
}

fn send_key(vk: u16) {
    let key_down = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: KEYBD_EVENT_FLAGS(0),
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let key_up = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let inputs = [key_down, key_up];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

#[no_mangle]
pub extern "C" fn StartCore() -> bool {
    ensure_com();

    let result = refresh_devices().is_ok();
    let mut core = state().lock().expect("lock core state");
    core.started = result;
    result
}

#[no_mangle]
pub extern "C" fn RestartCore() {
    let result = refresh_devices().is_ok();
    let mut core = state().lock().expect("lock core state");
    core.started = result;
}

#[no_mangle]
pub extern "C" fn GetDeviceCount() -> i32 {
    let core = state().lock().expect("lock core state");
    core.devices.len() as i32
}

#[no_mangle]
pub extern "C" fn GetDeviceName(index: i32) -> *const c_char {
    let core = state().lock().expect("lock core state");

    if index < 0 {
        return ptr::null();
    }

    core.devices
        .get(index as usize)
        .map_or(ptr::null(), |value| value.as_ptr())
}

#[no_mangle]
pub extern "C" fn SelectDevice(index: i32) {
    let mut core = state().lock().expect("lock core state");

    if index < 0 || index as usize >= core.devices.len() {
        return;
    }

    core.selected_idx = index as usize;
}

#[no_mangle]
pub extern "C" fn GetPeakValue() -> f32 {
    ensure_com();

    let meter = match selected_device_meter() {
        Ok(meter) => meter,
        Err(_) => return 0.0,
    };

    let peak = unsafe { meter.GetPeakValue().unwrap_or(0.0) };

    peak.clamp(0.0, 1.0)
}

#[no_mangle]
pub extern "C" fn PressKey(key: i32) {
    if !(0..=0xFF).contains(&key) {
        return;
    }

    send_key(key as u16);
    thread::sleep(Duration::from_millis(20));
}

#[no_mangle]
pub extern "C" fn TestStructFunction(test: *mut TestStruct) {
    if test.is_null() {
        return;
    }

    unsafe {
        (*test).a += 1;
    }
}

#[no_mangle]
pub extern "C" fn TestArrayFunction(_items: *mut *mut c_char, _size: i32) {}

#[no_mangle]
pub extern "C" fn TestLogCoreInfo() {
    let core = state().lock().expect("lock core state");
    eprintln!(
        "[export.dll] started={}, devices={}, selected_idx={}",
        core.started,
        core.devices.len(),
        core.selected_idx
    );
}
