//! Capture sources for this platform (SPEC 6.1), shared by the app and the CLI so both record
//! the same way: Me is the default microphone (PipeWire on Linux, cpal elsewhere), Others is
//! system audio (PipeWire sink monitor on Linux, Core Audio process tap on macOS).

use tyst_core::transcript::Channel;

use crate::meeting::SourceFactory;

/// The microphone source, where this build has one.
pub fn microphone() -> Option<SourceFactory> {
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    return Some(Box::new(|| Ok(Box::new(tyst_platform::pipewire::PipeWireSource::microphone()) as _)));
    #[cfg(all(not(all(target_os = "linux", feature = "pipewire")), feature = "mic"))]
    return Some(Box::new(|| Ok(Box::new(tyst_platform::mic::MicSource::new()) as _)));
    #[allow(unreachable_code)]
    None
}

/// The system-audio source, where this build has one.
pub fn system_audio() -> Option<SourceFactory> {
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    return Some(Box::new(|| Ok(Box::new(tyst_platform::pipewire::PipeWireSource::system_audio()) as _)));
    #[cfg(all(target_os = "macos", feature = "macos-tap"))]
    return Some(Box::new(|| Ok(Box::new(tyst_platform::macos_tap::SystemAudioTap::new()) as _)));
    #[allow(unreachable_code)]
    None
}

/// System audio from the apps in `apps` only (SPEC 15 q7), where this build can filter by app
/// (PipeWire links on Linux, the process tap on macOS); elsewhere every app, like [`system_audio`].
pub fn meeting_apps_audio(apps: Vec<String>) -> Option<SourceFactory> {
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    return Some(Box::new(move || Ok(Box::new(tyst_platform::pipewire::PipeWireSource::only_apps(apps)) as _)));
    #[cfg(all(target_os = "macos", feature = "macos-tap"))]
    return Some(Box::new(move || Ok(Box::new(tyst_platform::macos_tap::SystemAudioTap::only_apps(apps)) as _)));
    #[allow(unreachable_code)]
    {
        let _ = apps;
        system_audio()
    }
}

/// Whether [`meeting_apps_audio`] really filters on this build.
pub const FILTERS_APPS: bool =
    cfg!(any(all(target_os = "linux", feature = "pipewire"), all(target_os = "macos", feature = "macos-tap")));

/// The echo reference to use while Others records only meeting apps: everything the computer
/// plays, so music from the speakers is still taken out of the microphone. Linux only for now;
/// on macOS the filtered tap stays the reference.
pub fn meeting_apps_echo_reference() -> Option<SourceFactory> {
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    return system_audio();
    #[allow(unreachable_code)]
    None
}

pub fn source(channel: Channel) -> Option<SourceFactory> {
    match channel {
        Channel::Me => microphone(),
        Channel::Others => system_audio(),
    }
}
