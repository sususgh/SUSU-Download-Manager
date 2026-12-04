//! Concurrent HTTP downloader. Uses byte ranges only after the origin proves support.
use crate::plan_segments;
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT_ENCODING, ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    thread,
    time::Duration,
};

const SEGMENT_ATTEMPTS: usize = 3;

#[derive(Debug)]
pub enum DownloadError {
    Http(reqwest::Error),
    Io(io::Error),
    RangeNotSupported,
    InvalidRange,
    WorkerPanicked,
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

/// Downloads a directly accessible HTTP(S) resource. Multi-connection mode is used
/// only when the origin advertises byte ranges and every ranged GET returns an
/// exact HTTP 206 response. Failed segments are retried before safe sequential fallback.
pub fn download_http(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
) -> Result<(), DownloadError> {
    let client = Client::builder()
        .user_agent("SUSU-Download-Manager/0.1")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .pool_idle_timeout(Duration::from_secs(90))
        .build()?;

    // Some legitimate hosts reject HEAD or omit range metadata. Fall back to GET.
    let head = match client.head(url).header(ACCEPT_ENCODING, "identity").send() {
        Ok(response) if response.status().is_success() => response,
        _ => return sequential(&client, url, destination.as_ref()),
    };
    let len = head
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    let ranges = head
        .headers()
        .get(ACCEPT_RANGES)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.eq_ignore_ascii_case("bytes"))
        .unwrap_or(false);
    let Some(total) = len else {
        return sequential(&client, url, destination.as_ref());
    };
    if !ranges || connections <= 1 || total == 0 {
        return sequential(&client, url, destination.as_ref());
    }

    let segments = plan_segments(total, connections);
    let destination = destination.as_ref().to_path_buf();
    let file = File::create(&destination)?;
    file.set_len(total)?;
    drop(file);

    let mut workers = Vec::new();
    for segment in segments {
        let client = client.clone();
        let url = url.to_owned();
        let destination = destination.clone();
        workers.push(thread::spawn(move || -> Result<(), DownloadError> {
            let start = *segment.bytes.start();
            let end = *segment.bytes.end();
            let expected_len = end - start + 1;
            let mut last_error = DownloadError::InvalidRange;

            for attempt in 0..SEGMENT_ATTEMPTS {
                let result = (|| -> Result<(), DownloadError> {
                    let mut response = client
                        .get(&url)
                        .header(ACCEPT_ENCODING, "identity")
                        .header(RANGE, format!("bytes={start}-{end}"))
                        .send()?;
                    if response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                        return Err(DownloadError::InvalidRange);
                    }
                    let expected_range = format!("bytes {start}-{end}/{total}");
                    let actual_range = response
                        .headers()
                        .get(CONTENT_RANGE)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("");
                    if actual_range != expected_range {
                        return Err(DownloadError::InvalidRange);
                    }

                    // Each worker writes only its own byte interval. Limit the copy
                    // to that interval so a malformed oversized response cannot
                    // overwrite the next worker's segment.
                    let mut output = std::fs::OpenOptions::new()
                        .write(true)
                        .open(&destination)?;
                    output.seek(SeekFrom::Start(start))?;
                    let copied = io::copy(&mut response.by_ref().take(expected_len), &mut output)?;
                    if copied != expected_len {
                        return Err(DownloadError::InvalidRange);
                    }
                    let mut extra = [0_u8; 1];
                    if response.read(&mut extra)? != 0 {
                        return Err(DownloadError::InvalidRange);
                    }
                    output.flush()?;
                    Ok(())
                })();

                match result {
                    Ok(()) => return Ok(()),
                    Err(error) => last_error = error,
                }
                if attempt + 1 < SEGMENT_ATTEMPTS {
                    // Short exponential backoff helps transient CDN/network failures
                    // without making a broken range endpoint stall the whole task.
                    thread::sleep(Duration::from_millis(200 * (1_u64 << attempt)));
                }
            }
            Err(last_error)
        }));
    }

    // Join every worker before fallback; no background thread may keep writing.
    let mut segmented_ok = true;
    for worker in workers {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(_)) | Err(_) => segmented_ok = false,
        }
    }
    if segmented_ok {
        Ok(())
    } else {
        // Sequential GET truncates and replaces any incomplete segmented file.
        sequential(&client, url, &destination)
    }
}

fn sequential(client: &Client, url: &str, path: &Path) -> Result<(), DownloadError> {
    let mut response = client
        .get(url)
        .header(ACCEPT_ENCODING, "identity")
        .send()?
        .error_for_status()?;
    let mut file = File::create(path)?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    Ok(())
}
