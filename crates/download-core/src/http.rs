//! Resilient concurrent HTTP(S) downloader.
//!
//! Range mode is enabled only after a real GET range probe succeeds. Servers that
//! ignore Range or return inconsistent metadata use the sequential path. Data is
//! written to a unique sibling temporary file and published only after completion.

use crate::plan_segments;
use reqwest::blocking::{Client, Response};
use reqwest::header::{ACCEPT_ENCODING, CONTENT_RANGE, RANGE};
use reqwest::StatusCode;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};

const MAX_ATTEMPTS: usize = 3;
static PART_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum DownloadError {
    Http(reqwest::Error),
    Io(io::Error),
    InvalidRange,
    WorkerPanicked,
    InvalidChecksum,
    ChecksumMismatch { expected: String, actual: String },
}

impl From<reqwest::Error> for DownloadError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error)
    }
}

impl From<io::Error> for DownloadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Downloads a directly accessible HTTP(S) resource.
pub fn download_http(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
) -> Result<(), DownloadError> {
    download_http_impl(url, destination.as_ref(), connections, None)
}

/// Downloads a resource and verifies its SHA-256 digest before publishing it.
/// The expected digest must be exactly 64 hexadecimal characters.
pub fn download_http_verified(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
    expected_sha256: &str,
) -> Result<(), DownloadError> {
    if expected_sha256.len() != 64 || !expected_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(DownloadError::InvalidChecksum);
    }
    download_http_impl(
        url,
        destination.as_ref(),
        connections,
        Some(expected_sha256),
    )
}

fn download_http_impl(
    url: &str,
    destination: &Path,
    connections: usize,
    expected_sha256: Option<&str>,
) -> Result<(), DownloadError> {
    let part_path = part_path(destination);
    let client = Client::builder()
        .user_agent("SUSU-Download-Manager/0.3")
        .connect_timeout(Duration::from_secs(15))
        // The blocking reqwest client has no per-read idle-timeout builder method.
        // Disable its default total timeout so large downloads are not cut off;
        // connection establishment remains bounded by connect_timeout above.
        .timeout(None)
        .pool_idle_timeout(Duration::from_secs(90))
        .build()?;

    let probe = client
        .get(url)
        .header(ACCEPT_ENCODING, "identity")
        .header(RANGE, "bytes=0-0")
        .send()?;

    if probe.status() != StatusCode::PARTIAL_CONTENT {
        return sequential_response(probe, &part_path, destination, expected_sha256);
    }

    let total = match parse_content_range_total(&probe) {
        Some(total) if total > 0 => total,
        _ => return sequential(&client, url, &part_path, destination, expected_sha256),
    };
    let expected_probe = format!("bytes 0-0/{total}");
    let actual_probe = probe
        .headers()
        .get(CONTENT_RANGE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if actual_probe != expected_probe {
        return sequential(&client, url, &part_path, destination, expected_sha256);
    }
    drop(probe);

    let segments = plan_segments(total, connections);
    if segments.len() <= 1 {
        return sequential(&client, url, &part_path, destination, expected_sha256);
    }

    let file = File::create(&part_path)?;
    file.set_len(total)?;
    drop(file);

    let mut workers = Vec::with_capacity(segments.len());
    for segment in segments {
        let client = client.clone();
        let url = url.to_owned();
        let path = part_path.clone();
        workers.push(thread::spawn(move || {
            fetch_segment(
                &client,
                &url,
                &path,
                *segment.bytes.start(),
                *segment.bytes.end(),
                total,
            )
        }));
    }

    let mut first_error = None;
    for worker in workers {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(error)) if first_error.is_none() => first_error = Some(error),
            Err(_) if first_error.is_none() => first_error = Some(DownloadError::WorkerPanicked),
            _ => {}
        }
    }

    if let Some(error) = first_error {
        let _ = fs::remove_file(&part_path);
        return Err(error);
    }

    promote_part_file(&part_path, destination, expected_sha256)
}

fn fetch_segment(
    client: &Client,
    url: &str,
    path: &Path,
    start: u64,
    end: u64,
    total: u64,
) -> Result<(), DownloadError> {
    let expected_len = end - start + 1;
    let expected_range = format!("bytes {start}-{end}/{total}");
    let mut last_error = None;

    for attempt in 0..MAX_ATTEMPTS {
        let result = (|| {
            let mut response = client
                .get(url)
                .header(ACCEPT_ENCODING, "identity")
                .header(RANGE, format!("bytes={start}-{end}"))
                .send()?;

            if response.status() != StatusCode::PARTIAL_CONTENT {
                return Err(DownloadError::InvalidRange);
            }
            let actual = response
                .headers()
                .get(CONTENT_RANGE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("");
            if actual != expected_range {
                return Err(DownloadError::InvalidRange);
            }

            let mut output = OpenOptions::new().write(true).open(path)?;
            output.seek(SeekFrom::Start(start))?;
            let copied = io::copy(&mut response, &mut output)?;
            if copied != expected_len {
                return Err(DownloadError::InvalidRange);
            }
            output.flush()?;
            Ok(())
        })();

        match result {
            Ok(()) => return Ok(()),
            Err(error) => last_error = Some(error),
        }
        if attempt + 1 < MAX_ATTEMPTS {
            thread::sleep(Duration::from_millis(250_u64 << attempt));
        }
    }

    Err(last_error.unwrap_or(DownloadError::InvalidRange))
}

fn parse_content_range_total(response: &Response) -> Option<u64> {
    let value = response.headers().get(CONTENT_RANGE)?.to_str().ok()?;
    let (_, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    if total == "*" {
        return None;
    }
    total.parse().ok()
}

fn sequential(
    client: &Client,
    url: &str,
    part_path: &Path,
    destination: &Path,
    expected_sha256: Option<&str>,
) -> Result<(), DownloadError> {
    let response = client.get(url).header(ACCEPT_ENCODING, "identity").send()?;
    sequential_response(response, part_path, destination, expected_sha256)
}

fn sequential_response(
    response: Response,
    part_path: &Path,
    destination: &Path,
    expected_sha256: Option<&str>,
) -> Result<(), DownloadError> {
    let mut response = response.error_for_status()?;
    let mut file = File::create(part_path)?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    drop(file);
    promote_part_file(part_path, destination, expected_sha256)
}

fn part_path(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_os_string();
    let nonce = PART_COUNTER.fetch_add(1, Ordering::Relaxed);
    name.push(format!(".{}.{}.susu-part", std::process::id(), nonce));
    PathBuf::from(name)
}

fn promote_part_file(
    part_path: &Path,
    destination: &Path,
    expected_sha256: Option<&str>,
) -> Result<(), DownloadError> {
    if let Some(expected) = expected_sha256 {
        let actual = sha256_file(part_path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(part_path);
            return Err(DownloadError::ChecksumMismatch {
                expected: expected.to_ascii_lowercase(),
                actual,
            });
        }
    }

    // Keep existing destination data until the new download has fully completed
    // and passed its optional checksum. Replacement semantics are platform-specific.
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(part_path, destination)?;
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, DownloadError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        env, fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn sha256_file_matches_known_digest() {
        let path = env::temp_dir().join(format!(
            "susu-sha256-{}-{}.tmp",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn part_paths_are_unique_for_same_destination() {
        let destination = Path::new("download.bin");
        assert_ne!(part_path(destination), part_path(destination));
    }

    #[test]
    fn verified_download_rejects_malformed_digest_before_network_access() {
        let result = download_http_verified("http://127.0.0.1:1/file", "unused.bin", 4, "bad");
        assert!(matches!(result, Err(DownloadError::InvalidChecksum)));
    }
}
