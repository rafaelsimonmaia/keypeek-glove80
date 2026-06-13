//! macOS login item registration via `SMAppService` (macOS 13+).

#[cfg(target_os = "macos")]
pub fn is_registered() -> bool {
    use smappservice_rs::{AppService, ServiceStatus, ServiceType};

    let service = AppService::new(ServiceType::MainApp);
    matches!(
        service.status(),
        ServiceStatus::Enabled | ServiceStatus::RequiresApproval
    )
}

#[cfg(not(target_os = "macos"))]
pub fn is_registered() -> bool {
    false
}

#[cfg(target_os = "macos")]
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    use smappservice_rs::{AppService, ServiceStatus, ServiceType};

    let service = AppService::new(ServiceType::MainApp);
    if enabled {
        service.register().map_err(|e| e.to_string())?;
        if service.status() == ServiceStatus::RequiresApproval {
            AppService::open_system_settings_login_items();
            return Err(
                "KeyPeek was added to Login Items but needs approval in System Settings.".into(),
            );
        }
    } else {
        match service.unregister() {
            Ok(()) => {}
            Err(e) => {
                let msg = e.to_string();
                if !msg.contains("JobNotFound") && !msg.contains("not registered") {
                    return Err(msg);
                }
            }
        }
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Err("Launch at login is only supported on macOS.".into())
}
