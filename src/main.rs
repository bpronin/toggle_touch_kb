#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_HANDLER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance,
    CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetDesktopWindow, SW_SHOWNORMAL};
use windows::core::Error;
use windows::core::Result;
use windows_core::{HSTRING, IUnknown, interface, w};

struct Com;

impl Com {
    fn new() -> Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

const CLSID_UI_HOST_NO_LAUNCH: windows::core::GUID =
    windows::core::GUID::from_u128(0x4CE576FA_83DC_4F88_951C_9D0782B4E376);

#[interface("37C994E7-432B-4834-A2F7-DCE1F13B834B")]
unsafe trait ITipInvocation: IUnknown {
    fn toggle(&self, hwnd: HWND) -> Result<()>;
}

fn toggle_window_visible() -> Result<()> {
    let _com = Com::new()?;

    unsafe {
        let tip: ITipInvocation = CoCreateInstance(
            &CLSID_UI_HOST_NO_LAUNCH,
            None,
            CLSCTX_INPROC_HANDLER | CLSCTX_LOCAL_SERVER,
        )?;

        tip.toggle(GetDesktopWindow())?;
    }

    Ok(())
}

fn is_process_running() -> bool {
    if let Ok(hwnd) = unsafe { FindWindowW(w!("IPTip_Main_Window"), None) } {
        return !hwnd.is_invalid();
    }
    false
}

fn launch_process() -> Result<()> {
    let programs_path = env::var("CommonProgramW6432")
        .or_else(|_| env::var("CommonProgramFiles"))
        .map_err(|_| Error::from_thread())?;
    let executable = format!(r"{}\microsoft shared\ink\TabTip.exe", programs_path);

    unsafe {
        let hinstance = ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(executable),
            None,
            None,
            SW_SHOWNORMAL,
        );
        if hinstance.is_invalid() {
            return Err(Error::from_thread());
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    if is_process_running() {
        toggle_window_visible()?;
    } else {
        launch_process()?;
    }

    Ok(())
}
