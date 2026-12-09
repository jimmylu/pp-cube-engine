//! The built front end, served from a directory at the root of the origin.
//!
//! A path that names a file is that file; any other path is `index.html`, so
//! the front end routes on the client. A path that leaves the directory is
//! nothing, before the file system is asked.

use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{header, Response, StatusCode};

/// The content type of a file a build of the front end produces.
fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "webmanifest" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The file `path` names under `root`, if the path stays under it: segments
/// are non-empty, are not `.` or `..`, and hold no control character or
/// backslash.
fn resolve(root: &Path, path: &str) -> Option<PathBuf> {
    let mut file = root.to_path_buf();
    for segment in path.trim_start_matches('/').split('/') {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.bytes().any(|b| b < 0x20 || b == b'\\' || b == 0x7f)
        {
            return None;
        }
        file.push(segment);
    }
    Some(file)
}

fn answer(status: StatusCode, body: Vec<u8>, content_type: &str, cache: &str) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, cache)
        .body(Body::from(body))
        .expect("a static answer builds")
}

fn not_found() -> Response<Body> {
    answer(
        StatusCode::NOT_FOUND,
        Vec::new(),
        "text/plain; charset=utf-8",
        "no-store",
    )
}

/// What `path` is under `root`: a file, the page, or nothing.
pub async fn serve(root: &Path, path: &str) -> Response<Body> {
    let index = root.join("index.html");
    let is_file = path
        .rsplit('/')
        .next()
        .is_some_and(|last| last.contains('.'));
    let (file, cache) = if path == "/" || !is_file {
        (index, "no-store")
    } else {
        let Some(file) = resolve(root, path) else {
            return not_found();
        };
        // A build names its assets by content, so they can be kept.
        let cache = if path.starts_with("/assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        (file, cache)
    };
    match tokio::fs::read(&file).await {
        Ok(bytes) => answer(StatusCode::OK, bytes, content_type(&file), cache),
        Err(_) => not_found(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_under_the_root() {
        let root = Path::new("/srv/web");
        assert_eq!(
            resolve(root, "/assets/app.js"),
            Some(PathBuf::from("/srv/web/assets/app.js"))
        );
        assert_eq!(resolve(root, "/../etc/passwd"), None);
        assert_eq!(resolve(root, "/a//b"), None);
        assert_eq!(resolve(root, "/a/./b"), None);
        assert_eq!(resolve(root, "/a\\b"), None);
        assert_eq!(content_type(Path::new("x.css")), "text/css; charset=utf-8");
        assert_eq!(content_type(Path::new("x.bin")), "application/octet-stream");
    }
}
