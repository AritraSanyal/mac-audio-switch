use core_foundation::string::CFStringRef;
use core_foundation::{base::TCFType, string::CFString};
use coreaudio_sys::{
    AudioObjectGetPropertyData, AudioObjectGetPropertyDataSize, AudioObjectID,
    AudioObjectPropertyAddress, kAudioDevicePropertyDeviceNameCFString,
    kAudioHardwarePropertyDevices, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectSystemObject,
};
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null;

fn main() {
    // Declared vars.
    let address = AudioObjectPropertyAddress {
        // contains Device or DeviceName
        mSelector: kAudioHardwarePropertyDevices,
        // contains direction like input or output or global
        mScope: kAudioObjectPropertyScopeGlobal,
        // contains which channel like which channel/sub-element
        mElement: kAudioObjectPropertyElementMain,
    };
    let mut data_size: u32 = 0;
    let status = unsafe {
        AudioObjectGetPropertyDataSize(
            kAudioObjectSystemObject,
            &address,
            0,
            null(),
            &mut data_size,
        )
    };
    let device_count = data_size as usize / size_of::<AudioObjectID>();
    println!("Status: {status}\nData Size:{data_size}\nDevice Count: {device_count}");

    let mut device_ids: Vec<AudioObjectID> = vec![0; device_count];

    let device_id_status = unsafe {
        AudioObjectGetPropertyData(
            kAudioObjectSystemObject,
            &address,
            0,
            null(),
            &mut data_size,
            device_ids.as_mut_ptr() as *mut c_void,
        )
    };

    println!("Device IDs: {device_ids:#?}");
    let name_address = AudioObjectPropertyAddress {
        mSelector: kAudioDevicePropertyDeviceNameCFString,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    };
    for &id in &device_ids {
        let mut name_ref: CFStringRef = null();
        let mut name_size = size_of::<CFStringRef>() as u32;
        let name_status = unsafe {
            AudioObjectGetPropertyData(
                id,
                &name_address,
                0,
                null(),
                &mut name_size,
                (&mut name_ref as *mut CFStringRef) as *mut c_void,
            )
        };
        if name_status == 0 && !name_ref.is_null() {
            let name = unsafe { CFString::wrap_under_create_rule(name_ref as _).to_string() };
            println!("{id}: {name}");
        }
    }
}
