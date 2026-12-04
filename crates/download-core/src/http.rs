//! Resilient concurrent HTTP(S) downloader.
//!
//! Range mode is enabled only after a real GET range probe succeeds. Servers that
//! ignore Range, omit a usable Content-Range, or do not expose a known length use
//! the sequential path instead. Partial data is written to a sibling .susu-part
//! file and is promoted to the destination only after every segment succeeds.

use crate::plan_segments;
use reqwest::blocking::{Client, Response};
use reqwest::header::{ACCEPT_ENCODING, CONTENT_RANGE, RANGE};
use sha2::{Digest, Sha256};
use reqwest::StatusCode;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    thread,
    sync::atomic::{AtomicU64, Ordering},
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
    fn from(error: reqwest::Error) -> Self { Self::Http(error) }
}
impl From<io::Error> for DownloadError {
    fn from(error: io::Error) -> Self { Self::Io(error) }
}

/// Downloads a directly accessible HTTP(S) resource. Connections are clamped by
/// the shared planner to 1..=128. Range support is verified with GET bytes=0-0;
/// each worker independently validates HTTP 206 and its exact Content-Range.
pub fn download_http(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
) -> Result<(), DownloadError> {
    let destination = destination.as_ref();
    let part_path = part_path(destination);
    let client = Client::builder()
        .user_agent("SUSU-Download-Manager/0.2")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .pool_idle_timeout(Duration::from_secs(90))
        .build()?;

    let probe = client.get(url).header(ACCEPT_ENCODING, "identity").header(RANGE, "bytes=0-0").send()?;
    if probe.status() != StatusCode::PARTIAL_CONTENT {
        return sequential_response(probe, &part_path, destination, expected_sha256);
    }
    let total = match parse_content_range_total(&probe) {
        Some(total) if total > 0 => total,
        _ => return sequential(&client, url, &part_path, destination),
    };
    let expected_probe = format!("bytes 0-0/{total}");
    let actual_probe = probe.headers().get(CONTENT_RANGE)
        .and_then(|v| v.to_str().ok()).unwrap_or("");
    if actual_probe != expected_probe {
        return sequential(&client, url, &part_path, destination, expected_sha256);
    }
    drop(probe);

    let segments = plan_segments(total, connections);
    if segments.len() <= 1 {
        return sequential(&client, url, &part_path, destination);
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
            fetch_segment(&client, &url, &path, *segment.bytes.start(), *segment.bytes.end(), total)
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

    promote_part_file(&part_path, destination, expected_sha256)?;
    Ok(())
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
            let mut response = client.get(url)
                .header(ACCEPT_ENCODING, "identity")\n                .header(RANGE, format!("bytes={start}-{end}"))
                .send()?;
            if response.status() != StatusCode::PARTIAL_CONTENT {
                return Err(DownloadError::InvalidRange);
            }
            let actual = response.headers().get(CONTENT_RANGE)
                .and_then(|v| v.to_str().ok()).unwrap_or("");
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
    if total == "*" { return None; }
    total.parse().ok()
}

fn sequential(
    client: &Client,
    url: &str,
    part_path: &Path,
    destination: &Path,
) -> Result<(), DownloadError> {
    let response = client.get(url).send()?;
    sequential_response(response, part_path, destination)
}

fn sequential_response(
    response: Response,
    part_path: &Path,
    destination: &Path,
) -> Result<(), DownloadError> {
    let mut response = response.error_for_status()?;
    let mut file = File::create(part_path)?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    drop(file);
    promote_part_file(part_path, destination)
}

fn part_path(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_os_string();
    name.push(".susu-part");
    PathBuf::from(name)
}

fn promote_part_file(part_path: &Path, destination: &Path) -> Result<(), DownloadError> {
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
        if read == 0 { break; }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn sha256_file_matches_known_digest() {
        let path = env::temp_dir().join(format!(
            "susu-sha256-{}-{}.tmp",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::write(&path, b"abc").unwrap();
        assert_eq!(sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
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
