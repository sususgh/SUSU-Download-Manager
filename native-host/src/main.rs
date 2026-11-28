use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_MESSAGE: usize = 1024 * 1024;

#[derive(Debug, Deserialize)]
struct Incoming {
    #[serde(rename = "type")]
    kind: String,
    item: Item,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    url: String,
    #[serde(default)]
    page_url: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    kind: String,
}

#[derive(Serialize)]
struct Reply {
    ok: bool,
    queued: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn read_message() -> io::Result<Option<Vec<u8>>> {
    let mut stdin = io::stdin().lock();
    let mut header = [0_u8; 4];
    match stdin.read_exact(&mut header) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let size = u32::from_le_bytes(header) as usize;
    if size == 0 || size > MAX_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid message size",
        ));
    }
    let mut body = vec![0; size];
    stdin.read_exact(&mut body)?;
    Ok(Some(body))
}

fn write_reply(reply: Reply) -> io::Result<()> {
    let body =
        serde_json::to_vec(&reply).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let size = u32::try_from(body.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "reply too large"))?;
    let mut stdout = io::stdout().lock();
    stdout.write_all(&size.to_le_bytes())?;
    stdout.write_all(&body)?;
    stdout.flush()
}

fn data_dir() -> io::Result<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "APPDATA is not set"))?;
    #[cfg(not(target_os = "windows"))]
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no user data directory"))?;
    Ok(base.join("SUSU-Download-Manager").join("inbox"))
}

fn enqueue(item: Item) -> Result<(), String> {
    if !(item.url.starts_with("http://") || item.url.starts_with("https://")) {
        return Err("only HTTP and HTTPS URLs are accepted".into());
    }
    if item.url.len() > 16_384 || item.title.len() > 4_096 || item.page_url.len() > 16_384 {
        return Err("task field exceeds size limit".into());
    }
    let dir = data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let name = format!("browser-{stamp}-{}.json", std::process::id());
    let path = dir.join(name);
    let temp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(&item).map_err(|e| e.to_string())?;
    fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    fs::rename(&temp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() -> io::Result<()> {
    while let Some(bytes) = read_message()? {
        let result = serde_json::from_slice::<Incoming>(&bytes)
            .map_err(|e| e.to_string())
            .and_then(|msg| {
                if msg.kind != "enqueue" {
                    return Err("unsupported message type".into());
                }
                enqueue(msg.item)
            });
        let reply = match result {
            Ok(()) => Reply {
                ok: true,
                queued: true,
                error: None,
            },
            Err(error) => Reply {
                ok: false,
                queued: false,
                error: Some(error),
            },
        };
        write_reply(reply)?;
    }
    Ok(())
}
