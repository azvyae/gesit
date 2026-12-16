//! Things a request can bring along: files and a camera frame.

use std::path::Path;
#[cfg(target_os = "linux")]
use std::process::Stdio;
use std::sync::Arc;
#[cfg(target_os = "linux")]
use std::time::Duration;

use anyhow::{Context, Result, bail};

#[cfg(target_os = "linux")]
use crate::frames::last_jpeg;
use crate::providers::Part;

/// Largest text file passed to the model whole. Larger files are refused
/// instead of being cut short without the user knowing.
pub const MAX_TEXT_BYTES: usize = 200 * 1024;
pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

fn image_type(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

/// Turns file contents into conversation parts: images as images, text as
/// text with its name. Anything else is an error that says why.
pub fn file_parts(path: &Path, bytes: Vec<u8>) -> Result<Vec<Part>> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    if let Some(media_type) = image_type(path) {
        if bytes.len() > MAX_IMAGE_BYTES {
            bail!("{name} is larger than {} MB", MAX_IMAGE_BYTES / 1024 / 1024);
        }
        return Ok(vec![
            Part::Text(format!("Attached image \"{name}\":")),
            Part::Image {
                media_type,
                data: Arc::new(bytes),
            },
        ]);
    }
    if bytes.len() > MAX_TEXT_BYTES {
        bail!(
            "{name} is {} KB; text files up to {} KB can be attached",
            bytes.len() / 1024,
            MAX_TEXT_BYTES / 1024
        );
    }
    match String::from_utf8(bytes) {
        Ok(text) => Ok(vec![Part::Text(format!(
            "Attached file \"{name}\":\n<file>\n{text}\n</file>"
        ))]),
        Err(_) => bail!("{name} is neither text nor a supported image (png, jpg, webp, gif)"),
    }
}

pub async fn read_file(path: &Path) -> Result<Vec<Part>> {
    let bytes = tokio::fs::read(path)
        .await
        .with_context(|| format!("could not read {}", path.display()))?;
    file_parts(path, bytes)
}

/// One frame from the webcam, as JPEG. A few frames are captured and the
/// last one kept, because the first frames of a camera are often dark.
#[cfg(target_os = "linux")]
pub async fn camera_frame(device: &str) -> Result<Vec<Part>> {
    let capture = tokio::process::Command::new("gst-launch-1.0")
        .arg("-q")
        .args([
            "v4l2src",
            &format!("device={device}"),
            "num-buffers=12",
            "!",
        ])
        .args(["videoconvert", "!", "jpegenc", "quality=85", "!"])
        .args(["fdsink", "fd=1"])
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(Duration::from_secs(10), capture)
        .await
        .context("the camera did not answer")?
        .context("could not start gst-launch-1.0")?;
    let Some(jpeg) = last_jpeg(&output.stdout) else {
        let errors = String::from_utf8_lossy(&output.stderr);
        bail!(
            "no picture from {device}: {}",
            crate::actions::shorten(errors.trim(), 300)
        );
    };
    Ok(vec![
        Part::Text("Picture from the user's camera, taken just now:".into()),
        Part::Image {
            media_type: "image/jpeg",
            data: Arc::new(jpeg.to_vec()),
        },
    ])
}

/// The camera is read through GStreamer, which only Linux desktops carry.
#[cfg(not(target_os = "linux"))]
pub async fn camera_frame(_device: &str) -> Result<Vec<Part>> {
    bail!("the camera is not supported on this system yet; attach a picture file instead")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_files_are_wrapped_with_their_name() {
        let parts = file_parts(Path::new("/tmp/notes.md"), b"# Title".to_vec()).unwrap();
        match &parts[..] {
            [Part::Text(text)] => {
                assert!(text.contains("\"notes.md\""));
                assert!(text.contains("<file>\n# Title\n</file>"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn images_are_recognised_by_extension() {
        let parts = file_parts(Path::new("shot.PNG"), vec![1, 2, 3]).unwrap();
        assert!(matches!(
            &parts[1],
            Part::Image {
                media_type: "image/png",
                ..
            }
        ));
    }

    #[test]
    fn oversized_text_is_refused_not_truncated() {
        let error = file_parts(Path::new("big.log"), vec![b'a'; MAX_TEXT_BYTES + 1]).unwrap_err();
        assert!(error.to_string().contains("big.log"));
    }

    #[test]
    fn binary_files_are_refused() {
        let error = file_parts(Path::new("data.bin"), vec![0xff, 0xfe, 0x00]).unwrap_err();
        assert!(error.to_string().contains("neither text"));
    }
}
