//! Concurrent HTTP downloader. Uses byte ranges only after the origin proves support.
use crate::plan_segments;
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use std::{
    fs::File,
    io::{self, Seek, SeekFrom, Write},
    path::Path,
    thread,
    time::Duration,
};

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
/// only when HEAD advertises byte ranges and every ranged GET returns HTTP 206.
/// Otherwise it safely falls back to one sequential GET.
pub fn download_http(
    url: &str,
    destination: impl AsRef<Path>,
    connections: usize,
) -> Result<(), DownloadError> {
    let client = Client::builder()
        .user_agent("SUSU-Download-Manager/0.1")
        .timeout(Duration::from_secs(60))
        .build()?;
    // Some legitimate download hosts reject HEAD or omit range metadata.
    // Treat that as a reason to use the conservative GET path, not as a fatal error.
    let head = match client.head(url).send() {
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
            let mut response = client
                .get(&url)
                .header(RANGE, format!("bytes={start}-{end}"))
                .send()?;
            if response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                return Err(DownloadError::InvalidRange);
            }
            let expected = format!("bytes {start}-{end}/{total}");
            let actual = response
                .headers()
                .get(CONTENT_RANGE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("");
            if actual != expected {
                return Err(DownloadError::InvalidRange);
            }

            let mut output = std::fs::OpenOptions::new().write(true).open(&destination)?;
            output.seek(SeekFrom::Start(start))?;
            let copied = io::copy(&mut response, &mut output)?;
            if copied != end - start + 1 {
                return Err(DownloadError::InvalidRange);
            }
            output.flush()?;
            Ok(())
        }));
    }

    // A server can advertise byte ranges but still mishandle an individual
    // ranged request (CDNs and signed URLs sometimes do this). Join every worker
    // before falling back so no background thread can keep writing to the file.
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
        // Sequential GET truncates and replaces the incomplete segmented file.
        sequential(&client, url, &destination)
    }
}

fn sequential(client: &Client, url: &str, path: &Path) -> Result<(), DownloadError> {
    let mut response = client.get(url).send()?.error_for_status()?;
    let mut file = File::create(path)?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    Ok(())
}
