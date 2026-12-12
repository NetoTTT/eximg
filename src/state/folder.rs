//! The list of images next to the current one (its folder, or a set of
//! files dropped together), for Left/Right navigation.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// Extensions the enabled `image` crate features can decode.
const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "ico"];

pub(crate) fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

#[derive(Default)]
pub(crate) struct FolderList {
    files: Vec<PathBuf>,
    index: usize,
}

impl FolderList {
    pub(crate) fn from_files(paths: Vec<PathBuf>) -> Self {
        let mut files: Vec<PathBuf> = paths.into_iter().filter(|p| is_supported(p)).collect();
        files.dedup();
        Self { files, index: 0 }
    }

    pub(crate) fn current(&self) -> Option<&PathBuf> {
        self.files.get(self.index)
    }

    /// Makes `path` current. If it isn't in the list, the list becomes its
    /// folder (scanned once, natural order).
    pub(crate) fn select(&mut self, path: &Path) {
        if let Some(i) = self.files.iter().position(|p| p == path) {
            self.index = i;
            return;
        }
        let mut files: Vec<PathBuf> = path
            .parent()
            .and_then(|dir| std::fs::read_dir(dir).ok())
            .map(|rd| {
                rd.filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.is_file() && is_supported(p))
                    .collect()
            })
            .unwrap_or_default();
        files.sort_by(|a, b| natural_cmp(&file_key(a), &file_key(b)));
        let index = files.iter().position(|p| p == path);
        match index {
            Some(i) => {
                self.files = files;
                self.index = i;
            }
            None => {
                self.files = vec![path.to_path_buf()];
                self.index = 0;
            }
        }
    }

    /// Moves `step` entries (wrapping) and returns the new current path,
    /// or `None` if there is nothing else to go to.
    pub(crate) fn step(&mut self, step: i32) -> Option<PathBuf> {
        let n = self.files.len() as i32;
        if n < 2 {
            return None;
        }
        self.index = (self.index as i32 + step).rem_euclid(n) as usize;
        self.current().cloned()
    }

    /// "3/12" for the toolbar, when there is more than one file.
    pub(crate) fn position_label(&self) -> Option<String> {
        (self.files.len() > 1).then(|| format!("{}/{}", self.index + 1, self.files.len()))
    }
}

fn file_key(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Compares names so "img2" sorts before "img10".
pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        match (a.first(), b.first()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let da = a.iter().take_while(|c| c.is_ascii_digit()).count();
                let db = b.iter().take_while(|c| c.is_ascii_digit()).count();
                let na = trim_zeros(&a[..da]);
                let nb = trim_zeros(&b[..db]);
                let ord = na.len().cmp(&nb.len()).then_with(|| na.cmp(nb));
                if ord != Ordering::Equal {
                    return ord;
                }
                a = &a[da..];
                b = &b[db..];
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(y);
                }
                a = &a[1..];
                b = &b[1..];
            }
        }
    }
}

fn trim_zeros(d: &[u8]) -> &[u8] {
    let z = d.iter().take_while(|c| **c == b'0').count();
    &d[z..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order() {
        let mut v = vec!["img10.png", "img2.png", "img1.png", "a.png"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["a.png", "img1.png", "img2.png", "img10.png"]);
    }

    #[test]
    fn step_wraps_and_filters() {
        let mut f = FolderList::from_files(vec!["a.png".into(), "b.txt".into(), "c.JPG".into()]);
        assert_eq!(f.step(1), Some(PathBuf::from("c.JPG")));
        assert_eq!(f.step(1), Some(PathBuf::from("a.png")));
        assert_eq!(f.step(-1), Some(PathBuf::from("c.JPG")));
        assert_eq!(f.position_label().as_deref(), Some("2/2"));
    }
}
