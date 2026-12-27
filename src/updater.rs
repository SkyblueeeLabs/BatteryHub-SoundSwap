//! On-demand manual version checker over WinHTTP (honors Windows system proxy automatically).
//! Reads `version.txt` from this repository ONLY when the user explicitly clicks
//! "Check for updates". Never modifies add-on files (respects BatteryHub's SHA-256 `pin.txt`
//! trust model). Through a slow or flaky proxy a request can time out, so the check tries the
//! raw host (no github.com redirect hop) and the github.com path, with a short retry round.
use std::ffi::c_void;
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, w};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const RAW_HOST: PCWSTR = w!("raw.githubusercontent.com");
const RAW_PATH: PCWSTR = w!("/SkyblueeeLabs/BatteryHub-SoundSwap/main/version.txt");
const GITHUB_HOST: PCWSTR = w!("github.com");
const GITHUB_PATH: PCWSTR = w!("/SkyblueeeLabs/BatteryHub-SoundSwap/raw/HEAD/version.txt");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    UpdateAvailable(String),
    Failed,
}

/// Parses a `major.minor.patch` string (tolerates leading `v` and trailing whitespace).
pub fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").split(['-', '+']).next()?.parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    match (parse_semver(remote), parse_semver(local)) {
        (Some(r), Some(l)) => r > l,
        _ => false,
    }
}

/// Performs the synchronous HTTPS GET for `version.txt` (call on a background thread).
/// Tries both GitHub endpoints and retries once on transient proxy/DNS failures.
pub fn check_now() -> UpdateState {
    let started = std::time::Instant::now();
    for (host, path) in [(RAW_HOST, RAW_PATH), (GITHUB_HOST, GITHUB_PATH), (RAW_HOST, RAW_PATH)] {
        if started.elapsed() > std::time::Duration::from_secs(30) {
            break;
        }
        if let Ok(remote) = fetch_remote_version(host, path) {
            let clean = remote.trim().trim_start_matches(['v', 'V']).to_owned();
            if parse_semver(&clean).is_some() {
                return if is_newer(&clean, CURRENT_VERSION) {
                    UpdateState::UpdateAvailable(clean)
                } else {
                    UpdateState::UpToDate
                };
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    UpdateState::Failed
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn fetch_remote_version(host: PCWSTR, path: PCWSTR) -> Result<String, ()> {
    unsafe {
        let agent = HSTRING::from(format!("BatteryHub-SoundSwap/{CURRENT_VERSION}"));
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err(());
        }
        let _session = Handle(session);
        // Generous phase timeouts: a system proxy (Clash & co.) routinely needs several seconds.
        let _ = WinHttpSetTimeouts(session, 5000, 10000, 10000, 15000);

        let conn = WinHttpConnect(session, host, 443, 0);
        if conn.is_null() {
            return Err(());
        }
        let _conn = Handle(conn);

        let req = WinHttpOpenRequest(
            conn,
            w!("GET"),
            path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            return Err(());
        }
        let _req = Handle(req);

        if WinHttpSendRequest(req, None, None, 0, 0, 0).is_err() {
            return Err(());
        }
        if WinHttpReceiveResponse(req, std::ptr::null_mut()).is_err() {
            return Err(());
        }

        let mut status: u32 = 0;
        let mut status_len = size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut status_len,
            std::ptr::null_mut(),
        )
        .is_err()
            || status != 200
        {
            return Err(());
        }

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            let chunk = (avail as usize).min(256);
            let mut buf = vec![0u8; chunk];
            let mut read: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr().cast(), chunk as u32, &mut read).is_err() || read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() >= 128 {
                break;
            }
        }

        if body.is_empty() {
            return Err(());
        }
        String::from_utf8(body).map_err(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert_eq!(parse_semver("0.6.0\n"), Some((0, 6, 0)));
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert!(is_newer("0.7.0", "0.6.0"));
        assert!(is_newer("0.6.1", "0.6.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.6.0", "0.6.0"));
        assert!(!is_newer("0.5.9", "0.6.0"));
    }
}
