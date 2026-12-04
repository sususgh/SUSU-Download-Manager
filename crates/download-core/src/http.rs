//! Concurrent HTTP downloader with bounded retries and progress reporting.
use crate::plan_segments;
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT_ENCODING, ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

const SEGMENT_ATTEMPTS: usize = 3;
const BUFFER_SIZE: usize = 64 * 1024;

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

/// Compatibility entry point for callers that do not need progress updates.
pub fn download_http(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
) -> Result<(), DownloadError> {
    download_http_with_progress(url, destination, connections, |_, _| {})
}

/// Downloads HTTP(S), using byte ranges only after the origin proves support.
/// Progress callback receives (downloaded_bytes, total_bytes); total is zero
/// when the server does not expose a reliable content length.
pub fn download_http_with_progress<F>(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
    progress: F,
) -> Result<(), DownloadError>
where
    F: Fn(u64, u64) + Send + Sync + 'static,
{
    let progress = Arc::new(progress);
    let client = Client::builder()
        .user_agent("SUSU-Download-Manager/0.1")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .pool_idle_timeout(Duration::from_secs(90))
        .build()?;

    let head = match client
        .head(url)
        .header(ACCEPT_ENCODING, "identity")
        .send()
    {
        Ok(response) if response.status().is_success() => response,
        _ => return sequential(&client, url, destination.as_ref(), &progress),
    };
    let len = head
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    let ranges = head
        .headers()
        .get(ACCEPT_RANGES)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("bytes"))
        .unwrap_or(false);
    let Some(total) = len else {
        return sequential(&client, url, destination.as_ref(), &progress);
    };
    if !ranges || connections <= 1 || total == 0 {
        return sequential(&client, url, destination.as_ref(), &progress);
    }

    let segments = plan_segments(total, connections);
    let destination = destination.as_ref().to_path_buf();
    let file = File::create(&destination)?;
    file.set_len(total)?;
    drop(file);

    let counters = Arc::new(
        (0..segments.len())
            .map(|_| AtomicU64::new(0))
            .collect::<Vec<_>>(),
    );
    let mut workers = Vec::new();
    for segment in segments {
        let client = client.clone();
        let url = url.to_owned();
        let destination = destination.clone();
        let counters = Arc::clone(&counters);
        let progress = Arc::clone(&progress);
        workers.push(thread::spawn(move || -> Result<(), DownloadError> {
            let start = *segment.bytes.start();
            let end = *segment.bytes.end();
            let expected_len = end - start + 1;
            let index = segment.index;
            let mut last_error = DownloadError::InvalidRange;

            for attempt in 0..SEGMENT_ATTEMPTS {
                counters[index].store(0, Ordering::Relaxed);
                report_progress(&counters, total, &progress);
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
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("");
                    if actual_range != expected_range {
                        return Err(DownloadError::InvalidRange);
                    }

                    // Every worker writes only its assigned byte interval.
                    let mut output = std::fs::OpenOptions::new()
                        .write(true)
                        .open(&destination)?;
                    output.seek(SeekFrom::Start(start))?;
                    let mut written = 0_u64;
                    let mut buffer = [0_u8; BUFFER_SIZE];
                    while written < expected_len {
                        let limit = (expected_len - written).min(buffer.len() as u64) as usize;
                        let count = response.read(&mut buffer[..limit])?;
                        if count == 0 {
                            return Err(DownloadError::InvalidRange);
                        }
                        output.write_all(&buffer[..count])?;
                        written += count as u64;
                        counters[index].store(written, Ordering::Relaxed);
                        report_progress(&counters, total, &progress);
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
                    thread::sleep(Duration::from_millis(200 * (1_u64 << attempt)));
                }
            }
            Err(last_error)
        }));
    }

    let mut segmented_ok = true;
    for worker in workers {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(_)) | Err(_) => segmented_ok = false,
        }
    }
    if segmented_ok {
        progress(total, total);
        Ok(())
    } else {
        // Reset progress before the clean sequential replacement.
        for counter in counters.iter() {
            counter.store(0, Ordering::Relaxed);
        }
        progress(0, total);
        sequential(&client, url, &destination, &progress)
    }
}

fn report_progress<F>(counters: &[AtomicU64], total: u64, progress: &Arc<F>)
where
    F: Fn(u64, u64) + Send + Sync + 'static,
{
    let downloaded = counters.iter().map(|c| c.load(Ordering::Relaxed)).sum();
    progress(downloaded.min(total), total);
}

fn sequential<F>(
    client: &Client,
    url: &str,
    path: &Path,
    progress: &Arc<F>,
) -> Result<(), DownloadError>
where
    F: Fn(u64, u64) + Send + Sync + 'static,
{
    let mut response = client
        .get(url)
        .header(ACCEPT_ENCODING, "identity")
        .send()?
        .error_for_status()?;
    let total = response.content_length().unwrap_or(0);
    let mut file = File::create(path)?;
    let mut downloaded = 0_u64;
    let mut buffer = [0_u8; BUFFER_SIZE];
    loop {
        let count = response.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        file.write_all(&buffer[..count])?;
        downloaded += count as u64;
        progress(downloaded, total);
    }
    file.flush()?;
    progress(downloaded, total);
    Ok(())
}
