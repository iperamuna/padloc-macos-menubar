use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Runtime};

pub static BIOMETRIC_PROMPT_ACTIVE: AtomicBool = AtomicBool::new(false);

pub struct NativePlugin<R: Runtime> {
    pub _app: AppHandle<R>,
}

type Response = Result<serde_json::Value, serde_json::Value>;

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::ffi::CString;
    use std::os::raw::c_char;
    use std::process::Command;

    const SERVICE: &str = "io.siyalude.vault.menubar.biometric";

    extern "C" {
        fn macos_touchid_available() -> i32;
        fn macos_touchid_authenticate(reason: *const c_char) -> i32;
    }

    struct PromptGuard;
    impl PromptGuard {
        fn new() -> Self {
            BIOMETRIC_PROMPT_ACTIVE.store(true, Ordering::SeqCst);
            Self
        }
    }
    impl Drop for PromptGuard {
        fn drop(&mut self) {
            BIOMETRIC_PROMPT_ACTIVE.store(false, Ordering::SeqCst);
        }
    }

    pub fn is_available() -> bool {
        unsafe { macos_touchid_available() == 1 }
    }

    pub async fn authenticate(reason: &'static str) -> bool {
        tokio::task::spawn_blocking(move || {
            let _guard = PromptGuard::new();
            let c_reason = CString::new(reason).unwrap_or_else(|_| CString::new("Authenticate with Touch ID").unwrap());
            unsafe { macos_touchid_authenticate(c_reason.as_ptr()) == 1 }
        })
        .await
        .unwrap_or(false)
    }

    pub fn keychain_store(id: &str, key: &str) -> Result<(), String> {
        let output = Command::new("/usr/bin/security")
            .args([
                "add-generic-password",
                "-U",
                "-s",
                SERVICE,
                "-a",
                id,
                "-w",
                key,
            ])
            .output()
            .map_err(|e| format!("Failed to invoke security CLI: {e}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(())
    }

    pub fn keychain_get(id: &str) -> Result<Option<String>, String> {
        let output = Command::new("/usr/bin/security")
            .args(["find-generic-password", "-s", SERVICE, "-a", id, "-w"])
            .output()
            .map_err(|e| format!("Failed to invoke security CLI: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("could not be found") || output.status.code() == Some(44) {
                return Ok(None);
            }
            return Err(stderr.trim().to_string());
        }
        Ok(Some(String::from_utf8_lossy(&output.stdout).trim().to_string()))
    }
}

#[cfg(not(target_os = "macos"))]
fn unsupported() -> serde_json::Value {
    serde_json::json!({"code": "not_supported", "message": "Protected biometric storage is not implemented on this platform."})
}

impl<R: Runtime> NativePlugin<R> {
    pub async fn biometric_status(&self) -> Response {
        #[cfg(target_os = "macos")]
        {
            if macos::is_available() {
                return Ok(serde_json::json!({"available": true, "kind": "touchId"}));
            }
            return Ok(serde_json::json!({"available": false, "kind": "none"}));
        }
        #[cfg(not(target_os = "macos"))]
        {
            Ok(serde_json::json!({"available": false, "kind": "none"}))
        }
    }

    pub async fn biometric_store(&self, id: String, key: String) -> Response {
        #[cfg(target_os = "macos")]
        {
            if !macos::is_available() {
                return Err(serde_json::json!({"code": "not_supported", "message": "Touch ID is not available on this Mac."}));
            }
            if !id.starts_with("offline_") {
                if !macos::authenticate("Enable Touch ID unlock for Siyalude Vault").await {
                    return Err(serde_json::json!({"code": "authentication_failed", "message": "Touch ID authentication cancelled or failed."}));
                }
            }
            macos::keychain_store(&id, &key).map_err(|m| {
                serde_json::json!({"code": "authentication_failed", "message": m})
            })?;
            return Ok(serde_json::json!({}));
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (id, key);
            Err(unsupported())
        }
    }

    pub async fn biometric_get(&self, id: String) -> Response {
        #[cfg(target_os = "macos")]
        {
            if !macos::is_available() {
                return Err(serde_json::json!({"code": "not_supported", "message": "Touch ID is not available on this Mac."}));
            }
            let existing = macos::keychain_get(&id).map_err(|m| {
                serde_json::json!({"code": "authentication_failed", "message": m})
            })?;
            let Some(key) = existing else {
                return Err(serde_json::json!({"code": "not_found", "message": "No biometric key found."}));
            };
            if !macos::authenticate("Unlock Siyalude Vault with Touch ID").await {
                return Err(serde_json::json!({"code": "authentication_failed", "message": "Touch ID authentication cancelled or failed."}));
            }
            return Ok(serde_json::json!({"key": key}));
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = id;
            Err(unsupported())
        }
    }
}
