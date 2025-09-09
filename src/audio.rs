use anyhow::{Context, Result, anyhow};
use com_policy_config::{IPolicyConfig, PolicyConfigClient};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCommunications,
    eMultimedia, eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Com::COINIT_MULTITHREADED;
use windows::Win32::System::Com::CoCreateInstance;
use windows::Win32::System::Com::CoInitializeEx;
use windows::Win32::System::Com::STGM_READ;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;

pub fn set_audio_device(display_name: &str) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;

        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;

        let device_collection = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;

        for idx in 0..device_collection.GetCount()? {
            if let Ok(device) = device_collection.Item(idx)
                && let Ok(device_display_name) = device_display_name(&device)
                && device_display_name == display_name
            {
                let device_id = device.GetId()?;
                let policy_config: IPolicyConfig =
                    CoCreateInstance(&PolicyConfigClient, None, CLSCTX_ALL)?;
                policy_config.SetDefaultEndpoint(device_id, eCommunications)?;
                policy_config.SetDefaultEndpoint(device_id, eMultimedia)?;
                return Ok(());
            }
        }
    }
    Err(anyhow!("No Audio Device Found"))
}

pub fn default_device_name() -> Result<String> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;

        let enumr: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;

        // eRender = 0, eMultimedia = 1
        let device = enumr
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .context("GetDefaultAudioEndpoint")?;

        device_display_name(&device)
    }
}

unsafe fn device_display_name(device: &IMMDevice) -> Result<String> {
    unsafe {
        let store: IPropertyStore = device.OpenPropertyStore(STGM_READ)?;
        let pv = store
            .GetValue(&PKEY_Device_FriendlyName)
            .context("GetValue(PKEY_Device_FriendlyName)")?;

        Ok(pv.to_string())
    }
}
