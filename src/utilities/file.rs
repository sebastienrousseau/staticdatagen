// Copyright © 2025-2026 Static Data Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

use crate::models::data::FileData;
use log::warn;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Maximum file size in bytes (10 MiB).
const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024;

/// Reads all files in a directory (recursively) and returns a vector of FileData.
///
/// Each file is represented as a `FileData` struct containing the
/// directory-relative path (e.g. `fr/article.md` for a per-locale
/// `_posts/<lang>/` tree) as `name`, and the raw + entity-escaped
/// content. Subdirectories are walked transparently, which is what
/// makes the multilingual `_posts/<lang>/<slug>.md` pattern build
/// without per-locale shims. Issue #70.
///
/// Files named `.DS_Store` and files exceeding `MAX_FILE_SIZE` (10 MiB)
/// are skipped at any depth. Non-UTF-8 files are skipped with a
/// warning. The walk follows symlinks; relying on cycles is undefined.
///
/// # Arguments
///
/// * `path` - A `Path` representing the root directory containing the
///   files (and optional subdirectories) to be read.
///
/// # Returns
///
/// A `Result` containing a vector of `FileData` structs for every
/// reachable file, or an `io::Error` if the directory cannot be opened.
pub fn add(path: &Path) -> io::Result<Vec<FileData>> {
    // Probe the root once so a missing-dir surfaces as io::Error
    // (matches the pre-#70 contract that downstream tests rely on).
    let _ = fs::read_dir(path)?;

    let mut out = Vec::new();
    // Sorted by file name so the returned order is the same on every
    // platform. `WalkDir` yields directory entries in whatever order the
    // filesystem hands back -- APFS and ext4 differ -- and this Vec is
    // what every downstream generator lists from, so an unsorted walk
    // makes the *generated site* differ between machines from identical
    // input.
    //
    // Found from static-site-generator: a golden-file suite seeded on
    // macOS failed on Linux, and the difference was the order of pages
    // under each tag on `/tags/index.html`. The tag keys were already
    // sorted; the pages within a tag inherited this walk.
    //
    // Depth-first traversal with siblings sorted by file name so the
    // returned order is identical across APFS, ext4, and NTFS.
    let mut paths = Vec::new();
    collect_sorted_files(path, &mut paths);
    for abs in &paths {
        let rel = abs.strip_prefix(path).unwrap_or(abs.as_path());
        // Use forward slashes regardless of platform — these names
        // become URL path components downstream.
        let file_name = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");

        // Skip `.DS_Store` whether at root or nested.
        if rel.file_name().map(|f| f == ".DS_Store").unwrap_or(false) {
            continue;
        }

        // Reject files exceeding MAX_FILE_SIZE so the process can't
        // be OOM'd by a stray binary in the content tree.
        if let Ok(metadata) = fs::metadata(abs) {
            if metadata.len() > MAX_FILE_SIZE {
                warn!(
                    "Skipping oversized file {:?} ({} bytes, limit {})",
                    abs,
                    metadata.len(),
                    MAX_FILE_SIZE
                );
                continue;
            }
        }

        let content = match fs::read_to_string(abs) {
            Ok(c) => c,
            Err(e) => {
                warn!("Error reading file {:?}: {}", abs, e);
                continue;
            }
        };

        let escaped = escape_xml_text(&content);
        out.push(FileData {
            cname: escaped.clone(),
            keyword: escaped.clone(),
            manifest: escaped.clone(),
            rss: escaped.clone(),
            sitemap: escaped.clone(),
            sitemap_news: escaped,
            human: content.clone(),
            security: content.clone(),
            txt: content.clone(),
            name: file_name,
            content,
        });
    }
    Ok(out)
}

pub(crate) fn collect_sorted_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(read_dir) = fs::read_dir(dir) {
        let mut entries: Vec<fs::DirEntry> =
            read_dir.filter_map(Result::ok).collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let p = entry.path();
            if let Ok(meta) = fs::metadata(&p) {
                if meta.is_dir() {
                    collect_sorted_files(&p, out);
                } else if meta.is_file() {
                    out.push(p);
                }
            }
        }
    }
}

fn escape_xml_text(content: &str) -> String {
    let mut doc = oxml::Document::empty();
    if let Ok(elem) = doc.append_element(doc.root(), None, "t") {
        let _ = doc.append_text(elem, content);
    }
    let xml = doc.to_xml();
    xml.strip_prefix("<t>")
        .and_then(|s| s.strip_suffix("</t>"))
        .unwrap_or(&xml)
        .to_string()
}

#[cfg(test)]
mod tests {
    /// `add` returns files in a deterministic, platform-independent order.
    ///
    /// The walk feeds every downstream generator, so its order decides the
    /// order pages appear in generated listings — the tag index most
    /// visibly. `WalkDir` without `sort_by_file_name` yields whatever the
    /// filesystem hands back, and APFS and ext4 disagree, so identical
    /// content produced different sites on macOS and Linux.
    ///
    /// Creating the files in deliberately non-alphabetical order is what
    /// gives this test teeth: on a filesystem that happens to return
    /// creation order, an unsorted walk returns them unsorted and this
    /// fails.
    #[test]
    fn add_returns_files_in_sorted_order() -> io::Result<()> {
        let dir = tempdir()?;
        let root = dir.path();

        for name in ["zebra.md", "apple.md", "mango.md", "banana.md"] {
            fs::write(root.join(name), "---\ntitle: x\n---\n")?;
        }
        fs::create_dir_all(root.join("nested"))?;
        for name in ["yak.md", "ant.md"] {
            fs::write(
                root.join("nested").join(name),
                "---\ntitle: x\n---\n",
            )?;
        }

        let names: Vec<String> =
            add(root)?.into_iter().map(|f| f.name).collect();

        let mut expected = names.clone();
        expected.sort();
        assert_eq!(
            names, expected,
            "add() must return a sorted order; got {names:?}"
        );

        // And the order is stable across calls on the same tree.
        let again: Vec<String> =
            add(root)?.into_iter().map(|f| f.name).collect();
        assert_eq!(names, again, "add() must be stable across calls");

        Ok(())
    }

    use super::add;
    use std::fs::{self, File};
    use std::io::{self, Write};
    use std::path::Path;
    use tempfile::tempdir;

    /// Tests that `add` reads all valid files in the directory and excludes invalid files.
    #[test]
    fn test_add_valid_files() -> io::Result<()> {
        let dir = tempdir()?;
        let file1_path = dir.path().join("test1.txt");
        let file2_path = dir.path().join("test2.txt");
        let ds_store_path = dir.path().join(".DS_Store");

        // Create test files with content
        File::create(&file1_path)?.write_all(b"Content for file 1")?;
        File::create(&file2_path)?.write_all(b"Content for file 2")?;
        let _ = File::create(&ds_store_path)?; // .DS_Store file should be ignored

        // Run the `add` function
        let files = add(dir.path())?;

        // Verify the correct files are read
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|file| file.name == "test1.txt"));
        assert!(files.iter().any(|file| file.name == "test2.txt"));

        Ok(())
    }

    /// Tests that `add` handles an empty directory correctly.
    #[test]
    fn test_add_empty_directory() -> io::Result<()> {
        let dir = tempdir()?;

        // Run the `add` function on an empty directory
        let files = add(dir.path())?;

        // Verify that no files are found
        assert!(files.is_empty());

        Ok(())
    }

    /// Tests that `add` returns an error when given a nonexistent directory.
    #[test]
    fn test_add_nonexistent_directory() {
        let nonexistent_dir = Path::new("nonexistent_directory");

        // Run the `add` function on a nonexistent directory
        let result = add(nonexistent_dir);

        // Verify that an error is returned
        assert!(result.is_err());
    }

    /// Tests that `add` correctly escapes special characters in file content.
    #[test]
    fn test_add_escapes_special_characters() -> io::Result<()> {
        let dir = tempdir()?;
        let special_chars_file_path =
            dir.path().join("special_chars.txt");

        // Create a file with special characters
        File::create(&special_chars_file_path)?
            .write_all(b"Content with < & > characters")?;

        // Run the `add` function
        let files = add(dir.path())?;

        // Verify that the content is properly escaped
        let file_data = files
            .iter()
            .find(|f| f.name == "special_chars.txt")
            .unwrap();
        assert_eq!(
            file_data.rss,
            "Content with &lt; &amp; &gt; characters"
        );

        Ok(())
    }

    /// Tests that `add` correctly serializes file content to JSON.
    #[test]
    fn test_add_serializes_to_json() -> io::Result<()> {
        let dir = tempdir()?;
        let json_file_path = dir.path().join("manifest_file.txt");

        // Create a file with simple text content
        File::create(&json_file_path)?
            .write_all(b"Manifest content test")?;

        // Run the `add` function
        let files = add(dir.path())?;

        // Verify that the content is correctly serialized to JSON
        let file_data = files
            .iter()
            .find(|f| f.name == "manifest_file.txt")
            .unwrap();
        assert_eq!(file_data.manifest, "Manifest content test");

        Ok(())
    }

    /// Tests that `add` skips files exceeding the size limit.
    #[test]
    fn test_add_skips_oversized_files() -> io::Result<()> {
        let dir = tempdir()?;
        let normal_path = dir.path().join("normal.txt");
        let oversized_path = dir.path().join("oversized.txt");

        File::create(&normal_path)?.write_all(b"Small content")?;
        // Create a file just over 10 MiB
        let oversized = vec![b'X'; (super::MAX_FILE_SIZE as usize) + 1];
        File::create(&oversized_path)?.write_all(&oversized)?;

        let files = add(dir.path())?;

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "normal.txt");

        Ok(())
    }

    /// Tests that `add` walks into subdirectories (issue #70).
    ///
    /// Pre-#70 this test asserted the opposite — that subdirectories
    /// were silently skipped, which broke every `_posts/<lang>/`
    /// multilingual tree. Post-#70 the recursive walk picks them up.
    #[test]
    fn test_add_walks_into_subdirectories() -> io::Result<()> {
        let dir = tempdir()?;
        let subdir_path = dir.path().join("subdir");
        let root_file = dir.path().join("root.txt");

        fs::create_dir(&subdir_path)?;
        File::create(&root_file)?.write_all(b"root content")?;
        File::create(subdir_path.join("nested.txt"))?
            .write_all(b"nested content")?;

        let files = add(dir.path())?;

        // Both root and nested files should be read.
        assert_eq!(files.len(), 2);
        let names: Vec<&str> =
            files.iter().map(|f| f.name.as_str()).collect();
        assert!(
            names.contains(&"root.txt"),
            "expected root.txt, got: {names:?}"
        );
        assert!(
            names.contains(&"subdir/nested.txt"),
            "expected subdir/nested.txt (with parent prefix), got: {names:?}"
        );

        Ok(())
    }

    /// Tests that `add` skips files with invalid UTF-8 content.
    #[test]
    fn test_add_skips_invalid_utf8() -> io::Result<()> {
        let dir = tempdir()?;
        let valid_path = dir.path().join("valid.txt");
        let binary_path = dir.path().join("binary.bin");

        File::create(&valid_path)?.write_all(b"Valid UTF-8")?;
        File::create(&binary_path)?
            .write_all(&[0xFF, 0xFE, 0x00, 0x01])?;

        let files = add(dir.path())?;

        // Only the valid file should be read
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "valid.txt");

        Ok(())
    }

    /// Tests that `add` populates all FileData fields.
    #[test]
    fn test_add_populates_all_fields() -> io::Result<()> {
        let dir = tempdir()?;
        let file_path = dir.path().join("test.txt");
        File::create(&file_path)?.write_all(b"Test content")?;

        let files = add(dir.path())?;

        assert_eq!(files.len(), 1);
        let f = &files[0];
        assert_eq!(f.name, "test.txt");
        assert_eq!(f.content, "Test content");
        assert_eq!(f.human, "Test content");
        assert_eq!(f.security, "Test content");
        assert_eq!(f.txt, "Test content");
        // Escaped fields should equal raw content (no special chars)
        assert_eq!(f.rss, "Test content");

        Ok(())
    }

    #[test]
    fn add_skips_oversized_files() -> io::Result<()> {
        // Arrange
        let dir = tempdir()?;
        let big_file = dir.path().join("big.txt");
        // Create a file larger than MAX_FILE_SIZE (10 MiB)
        let mut f = File::create(&big_file)?;
        // Write 11 MiB of zeros
        let chunk = vec![0u8; 1024 * 1024];
        for _ in 0..11 {
            f.write_all(&chunk)?;
        }
        drop(f);

        // Also create a small file to verify it's included
        let small_file = dir.path().join("small.txt");
        fs::write(&small_file, "hello")?;

        // Act
        let files = add(dir.path())?;

        // Assert
        assert_eq!(files.len(), 1, "Oversized file should be skipped");
        assert_eq!(files[0].name, "small.txt");
        Ok(())
    }

    /// Tests that `add` preserves the directory-relative path on
    /// every `FileData::name`, using forward slashes regardless of
    /// platform — the names round-trip into URL path components.
    #[test]
    fn test_add_preserves_locale_subdirectory_prefix() -> io::Result<()>
    {
        // Mirror the Jekyll `_posts/<lang>/<slug>.md` shape.
        let dir = tempdir()?;
        for locale in ["en", "fr", "de"] {
            let sub = dir.path().join(locale);
            fs::create_dir(&sub)?;
            File::create(sub.join("hello.md"))?
                .write_all(format!("hello-{locale}").as_bytes())?;
        }

        let files = add(dir.path())?;

        assert_eq!(files.len(), 3);
        let names: Vec<&str> =
            files.iter().map(|f| f.name.as_str()).collect();
        for locale in ["en", "fr", "de"] {
            let expected = format!("{locale}/hello.md");
            assert!(
                names.contains(&expected.as_str()),
                "expected name {expected:?} in {names:?}"
            );
        }
        Ok(())
    }

    /// Tests that `.DS_Store` is filtered out at ANY depth, not just
    /// at the root.
    #[test]
    fn test_add_skips_ds_store_recursively() -> io::Result<()> {
        let dir = tempdir()?;
        let nested = dir.path().join("fr");
        fs::create_dir(&nested)?;
        File::create(dir.path().join(".DS_Store"))?
            .write_all(b"junk")?; // root-level junk
        File::create(nested.join(".DS_Store"))?.write_all(b"junk")?; // nested junk
        File::create(nested.join("article.md"))?
            .write_all(b"keep me")?;

        let files = add(dir.path())?;

        assert_eq!(files.len(), 1, "only article.md should remain");
        assert_eq!(files[0].name, "fr/article.md");
        Ok(())
    }

    /// Tests deep nesting (3+ levels) so the recursion can't be
    /// silently capped at a single level.
    #[test]
    fn test_add_handles_deep_nesting() -> io::Result<()> {
        let dir = tempdir()?;
        let deep = dir.path().join("a").join("b").join("c");
        fs::create_dir_all(&deep)?;
        File::create(deep.join("buried.md"))?.write_all(b"deep")?;

        let files = add(dir.path())?;

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "a/b/c/buried.md");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn test_add_skips_dangling_symlinks_and_missing_dirs(
    ) -> io::Result<()> {
        let dir = tempdir()?;
        let valid = dir.path().join("valid.md");
        File::create(&valid)?.write_all(b"ok")?;
        std::os::unix::fs::symlink(
            dir.path().join("missing-target.md"),
            dir.path().join("dangling.md"),
        )?;
        let mut none = Vec::new();
        super::collect_sorted_files(
            &dir.path().join("no-such-subdir"),
            &mut none,
        );
        assert!(none.is_empty());

        let files = add(dir.path())?;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "valid.md");
        Ok(())
    }
}
