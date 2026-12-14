//! The login agent in the app bundle.

use std::io;

use objc2_foundation::NSString;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use crate::AppId;

/// The agent plist in the bundle's `Library/LaunchAgents`.
const AGENT: &str = "ely.zacharyzhang.office.mail.login.plist";

pub(super) fn set(app: AppId, on: bool) -> io::Result<()> {
    if app != AppId::Mail {
        return Err(io::Error::from(io::ErrorKind::Unsupported));
    }
    // SAFETY: the bundled plist names ASCII only.
    let service = unsafe { SMAppService::agentServiceWithPlistName(&NSString::from_str(AGENT)) };
    let status = unsafe { service.status() };
    if on {
        if status == SMAppServiceStatus::Enabled || status == SMAppServiceStatus::RequiresApproval {
            return Ok(());
        }
        // SAFETY: the service was made above.
        unsafe { service.registerAndReturnError() }
            .map_err(|error| io::Error::other(error.localizedDescription().to_string()))
    } else {
        if status == SMAppServiceStatus::NotRegistered || status == SMAppServiceStatus::NotFound {
            return Ok(());
        }
        // SAFETY: as above.
        unsafe { service.unregisterAndReturnError() }
            .map_err(|error| io::Error::other(error.localizedDescription().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::AGENT;

    #[test]
    fn the_bundle_ships_the_login_agent() {
        let plist =
            include_str!("../../../../packaging/macos/ely.zacharyzhang.office.mail.login.plist");
        assert!(plist.contains("<string>--autostart</string>"), "{plist}");
        assert!(
            plist.contains("<string>Contents/MacOS/ely-mail</string>"),
            "{plist}"
        );
        assert!(plist.contains("<key>BundleProgram</key>"), "{plist}");
        assert!(AGENT.ends_with(".plist"));
        let bundle = include_str!("../../../../packaging/macos/bundle.sh");
        assert!(bundle.contains(AGENT), "the bundle copies {AGENT}");
    }
}
