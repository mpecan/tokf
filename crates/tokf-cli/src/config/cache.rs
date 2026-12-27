use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use anyhow::Context;
use rkyv::{Archive, Deserialize, Serialize, rancor};

use super::types::FilterConfig;
use super::{ResolvedFilter, discover_all_filters};
use crate::runner::shell_escape;
use crate::runtime::Runtime;

const CACHE_VERSION: u32 = 11;

/// A single filter serialized for the binary cache.
///
/// `FilterConfig` uses `#[serde(untagged)]` on `CommandPattern`, which most
/// binary serializers cannot handle directly. We therefore serialize the
/// config as a JSON string and embed it in the binary blob.
#[derive(Debug, Clone, Archive, Serialize, Deserialize)]
pub struct CachedFilter {
    /// `FilterConfig` serialized as a JSON string.
    pub config_json: String,
    /// Canonical SHA-256 hash of the filter config (matches `tokf publish` hash).
    pub hash: String,
    /// `source_path` stored as a UTF-8 string via `to_string_lossy()`. Non-UTF-8 path bytes
    /// are replaced with U+FFFD — filters still work correctly; only the displayed path is affected.
    pub source_path: String,
    pub relative_path: String,
    pub priority: u8,
}

/// The on-disk binary manifest: version guard, mtime fingerprints, and the filter list.
#[derive(Debug, Archive, Serialize, Deserialize)]
pub struct ResolvedManifest {
    pub version: u32,
    /// `(dir_path_string, mtime_nanos_since_epoch)` for each search dir plus `"<binary>"`.
    pub dir_mtimes: Vec<(String, u64)>,
    pub filters: Vec<CachedFilter>,
}

fn filter_to_cached(rf: &ResolvedFilter) -> anyhow::Result<CachedFilter> {
    Ok(CachedFilter {
        config_json: serde_json::to_string(&rf.config).context("serialize FilterConfig")?,
        hash: rf.hash.clone(),
        source_path: rf.source_path.to_string_lossy().into_owned(),
        relative_path: rf.relative_path.to_string_lossy().into_owned(),
        priority: rf.priority,
    })
}

fn cached_to_filter(cf: CachedFilter) -> anyhow::Result<ResolvedFilter> {
    Ok(ResolvedFilter {
        config: serde_json::from_str::<FilterConfig>(&cf.config_json)
            .context("deserialize FilterConfig")?,
        hash: cf.hash,
        source_path: PathBuf::from(cf.source_path),
        relative_path: PathBuf::from(cf.relative_path),
        priority: cf.priority,
    })
}

/// Determine where to write the cache manifest.
///
/// - If `search_dirs[0]`'s parent (`.tokf/`) exists on disk → use `.tokf/cache/manifest.bin`
/// - Otherwise → use `<user_cache_dir>/tokf/manifest.bin`
/// - Returns `None` if no cache location can be determined.
pub fn cache_path(rt: &Runtime, search_dirs: &[PathBuf]) -> Option<PathBuf> {
    if let Some(first_dir) = search_dirs.first()
        && let Some(tokf_dir) = first_dir.parent()
        && tokf_dir.exists()
    {
        return Some(tokf_dir.join("cache/manifest.bin"));
    }
    rt.user_cache_dir().map(|d| d.join("manifest.bin"))
}

/// Return the mtime of `path` as nanoseconds since the Unix epoch, or 0 on error.
///
/// Nanosecond precision ensures that sub-second file writes are detected on
/// high-resolution filesystems (APFS, ext4 with `noatime`).
fn dir_mtime(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |d| {
            d.as_secs()
                .saturating_mul(1_000_000_000)
                .saturating_add(u64::from(d.subsec_nanos()))
        })
}

fn binary_mtime() -> u64 {
    static CACHE: OnceLock<u64> = OnceLock::new();
    *CACHE.get_or_init(|| std::env::current_exe().ok().as_deref().map_or(0, dir_mtime))
}

fn compute_mtimes(search_dirs: &[PathBuf]) -> Vec<(String, u64)> {
    let mut mtimes: Vec<(String, u64)> = search_dirs
        .iter()
        .map(|d| (d.to_string_lossy().into_owned(), dir_mtime(d)))
        .collect();
    mtimes.push(("<binary>".to_string(), binary_mtime()));
    mtimes
}

/// Returns true iff the cached manifest is still valid for the given search dirs.
pub fn is_cache_valid(manifest: &ResolvedManifest, search_dirs: &[PathBuf]) -> bool {
    if manifest.version != CACHE_VERSION {
        return false;
    }
    manifest.dir_mtimes == compute_mtimes(search_dirs)
}

/// Load a previously written manifest from disk.
///
/// # Errors
///
/// Returns an error if the file cannot be read or the binary data is malformed.
pub fn load_manifest(path: &Path) -> anyhow::Result<ResolvedManifest> {
    let data = std::fs::read(path).context("read cache file")?;
    rkyv::from_bytes::<ResolvedManifest, rancor::Error>(&data)
        .map_err(|e| anyhow::anyhow!("deserialize cache: {e}"))
}

fn write_manifest(
    path: &Path,
    filters: &[ResolvedFilter],
    search_dirs: &[PathBuf],
) -> anyhow::Result<()> {
    let cached: anyhow::Result<Vec<CachedFilter>> = filters.iter().map(filter_to_cached).collect();
    let manifest = ResolvedManifest {
        version: CACHE_VERSION,
        dir_mtimes: compute_mtimes(search_dirs),
        filters: cached?,
    };
    let data = rkyv::to_bytes::<rancor::Error>(&manifest)
        .map_err(|e| anyhow::anyhow!("serialize cache: {e}"))?;
    write_manifest_bytes(path, &data)
}

fn write_manifest_bytes(path: &Path, data: &[u8]) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("cache path has no parent"))?;
    std::fs::create_dir_all(parent).context("create cache dir")?;
    let mut tmp = tempfile::Builder::new()
        .prefix(".manifest-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .context("create cache tmp")?;
    tmp.write_all(data).context("write cache tmp")?;
    tmp.flush().context("flush cache tmp")?;
    persist_with_retry(tmp, path).context("rename cache tmp to final")
}

/// Move a finished temp file over `path`.
///
/// On Windows, replacing a file fails with "Access is denied" while another
/// writer is replacing the same destination, which is what concurrent tokf
/// runs refreshing the cache do. That window is short, so retry a few times
/// with a small backoff there. Other platforms try once, as before (#455).
fn persist_with_retry(mut tmp: tempfile::NamedTempFile, path: &Path) -> std::io::Result<()> {
    const ATTEMPTS: u64 = if cfg!(windows) { 10 } else { 1 };
    let mut attempt = 1;
    loop {
        match tmp.persist(path) {
            Ok(_) => return Ok(()),
            Err(err)
                if attempt < ATTEMPTS
                    && err.error.kind() == std::io::ErrorKind::PermissionDenied =>
            {
                tmp = err.file;
                std::thread::sleep(std::time::Duration::from_millis(5 * attempt));
                attempt += 1;
            }
            Err(err) => return Err(err.error),
        }
    }
}

/// Generate shim scripts for all filter command basenames.
///
/// Each shim is a small shell script that redirects through `tokf -c`,
/// allowing sub-processes (e.g. git hooks) to benefit from filtering.
/// The shims directory is wiped and recreated on every call (clean slate).
///
/// **Note:** `ShimsConfig` is loaded with `project_root = None` (global config only).
/// This is intentional — `generate_shims` runs during cache rebuild, which happens
/// at filter discovery time (any `tokf run`). Scanning the filesystem for
/// `.tokf/config.toml` would add latency. Users who need to disable shims can
/// set `shims.enabled = false` in their global config.
pub fn generate_shims(rt: &Runtime, filters: &[ResolvedFilter]) {
    let shims_config = crate::history::ShimsConfig::load(rt, None);
    if !shims_config.enabled {
        // Clean up existing shims if disabled
        if let Some(dir) = rt.shims_dir() {
            let _ = std::fs::remove_dir_all(dir);
        }
        return;
    }
    let Some(shims_dir) = rt.shims_dir() else {
        return;
    };
    // Prefer the bare name "tokf" so shims aren't tied to a version-specific
    // path (e.g. Homebrew Cellar).  Fall back to the full path only when
    // current_exe doesn't look like a plain "tokf" binary.
    let tokf_cmd = std::env::current_exe()
        .ok()
        .and_then(|p| {
            let name = p.file_name()?.to_str()?;
            if name == "tokf" {
                Some("tokf".to_string())
            } else {
                Some(p.to_string_lossy().into_owned())
            }
        })
        .unwrap_or_else(|| "tokf".to_string());

    // Collect unique first-word basenames from all filter patterns
    let mut basenames = std::collections::BTreeSet::new();
    for filter in filters {
        for pattern in filter.config.command.patterns() {
            if let Some(first_word) = pattern.split_whitespace().next() {
                let basename = std::path::Path::new(first_word)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(first_word);
                basenames.insert(basename.to_string());
            }
        }
    }

    // Exclude tokf itself to prevent recursion
    basenames.remove("tokf");

    // Clean slate
    let _ = std::fs::remove_dir_all(&shims_dir);
    if std::fs::create_dir_all(&shims_dir).is_err() {
        return;
    }

    let tokf_escaped = shell_escape(&tokf_cmd);
    for cmd in &basenames {
        let shim_path = shims_dir.join(cmd);
        let cmd_escaped = shell_escape(cmd);
        let content = format!("#!/bin/sh\nexec {tokf_escaped} -c {cmd_escaped} \"$@\"\n");
        if std::fs::write(&shim_path, &content).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ =
                    std::fs::set_permissions(&shim_path, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
}

/// Discover all filters using the binary cache when possible.
///
/// Flow:
/// 1. Determine cache path; if none, fall through to `discover_all_filters`.
/// 2. Try to load and validate the cached manifest; on hit, return immediately.
/// 3. On miss: call `discover_all_filters`, attempt to persist the result, then return.
///
/// Cache write failures are logged to stderr but never propagated.
///
/// # Errors
///
/// Returns `Err` only if `discover_all_filters` itself fails (unexpected I/O error).
pub fn discover_with_cache(
    rt: &Runtime,
    search_dirs: &[PathBuf],
) -> anyhow::Result<Vec<ResolvedFilter>> {
    let Some(path) = cache_path(rt, search_dirs) else {
        return discover_all_filters(search_dirs);
    };

    if let Ok(manifest) = load_manifest(&path)
        && is_cache_valid(&manifest, search_dirs)
    {
        let result: anyhow::Result<Vec<ResolvedFilter>> =
            manifest.filters.into_iter().map(cached_to_filter).collect();
        if let Ok(filters) = result {
            // Regenerate shims if the directory was manually deleted
            if rt.shims_dir().is_some_and(|d| !d.exists()) {
                generate_shims(rt, &filters);
            }
            return Ok(filters);
        }
        // JSON deserialization failed — fall through to a full rebuild
    }

    let filters = discover_all_filters(search_dirs)?;
    generate_shims(rt, &filters);
    if let Err(e) = write_manifest(&path, &filters, search_dirs) {
        eprintln!("[tokf] cache write failed ({}): {e:#}", path.display());
        eprintln!(
            "[tokf] hint: check permissions on {}; use --no-cache to skip, \
             or set TOKF_HOME to relocate all tokf data",
            path.parent().unwrap_or(&path).display()
        );
    }
    Ok(filters)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    fn make_resolved_filter(command: &str, priority: u8) -> ResolvedFilter {
        let config: FilterConfig = toml::from_str(&format!("command = \"{command}\"")).unwrap();
        let hash = tokf_common::hash::canonical_hash(&config).unwrap_or_default();
        ResolvedFilter {
            config,
            hash,
            source_path: PathBuf::from(format!("/fake/{command}.toml")),
            relative_path: PathBuf::from(format!("{command}.toml")),
            priority,
        }
    }

    #[test]
    fn roundtrip_serialize_deserialize() {
        let rf = make_resolved_filter("echo test", 0);
        let cached = filter_to_cached(&rf).unwrap();
        let manifest = ResolvedManifest {
            version: CACHE_VERSION,
            dir_mtimes: vec![("<binary>".to_string(), 42)],
            filters: vec![cached],
        };
        let data = rkyv::to_bytes::<rancor::Error>(&manifest).unwrap();
        let manifest2 = rkyv::from_bytes::<ResolvedManifest, rancor::Error>(&data).unwrap();

        assert_eq!(manifest2.version, CACHE_VERSION);
        assert_eq!(manifest2.filters.len(), 1);
        assert_eq!(manifest2.dir_mtimes, vec![("<binary>".to_string(), 42u64)]);

        let rf2 = cached_to_filter(manifest2.filters.into_iter().next().unwrap()).unwrap();
        assert_eq!(rf2.config.command.first(), "echo test");
    }

    #[test]
    fn stale_on_version_mismatch() {
        let manifest = ResolvedManifest {
            version: 0, // wrong version
            dir_mtimes: compute_mtimes(&[]),
            filters: vec![],
        };
        assert!(!is_cache_valid(&manifest, &[]));
    }

    #[test]
    fn stale_on_dir_mtime_change() {
        let tmp = TempDir::new().unwrap();
        let filters_dir = tmp.path().join("filters");
        fs::create_dir_all(&filters_dir).unwrap();
        let search_dirs = vec![filters_dir.clone()];

        let manifest = ResolvedManifest {
            version: CACHE_VERSION,
            dir_mtimes: compute_mtimes(&search_dirs),
            filters: vec![],
        };
        assert!(is_cache_valid(&manifest, &search_dirs));

        // Brief pause then write a file to update the directory mtime
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(filters_dir.join("new.toml"), "command = \"new\"").unwrap();

        assert!(!is_cache_valid(&manifest, &search_dirs));
    }

    #[test]
    fn cache_path_project_local() {
        let tmp = TempDir::new().unwrap();
        let tokf_dir = tmp.path().join(".tokf");
        fs::create_dir_all(&tokf_dir).unwrap();
        let search_dirs = vec![tokf_dir.join("filters")];

        let rt = Runtime::isolated();
        let path = cache_path(&rt, &search_dirs).unwrap();
        assert!(path.starts_with(&tokf_dir));
        assert!(path.ends_with("cache/manifest.bin"));
    }

    #[test]
    fn cache_path_user_fallback() {
        // A parent path that definitely doesn't exist on disk.
        let rt = Runtime::isolated();
        let search_dirs = vec![PathBuf::from("/tokf_test_nonexistent_dir/.tokf/filters")];
        let path = cache_path(&rt, &search_dirs);

        assert_eq!(
            path,
            Some(rt.user_cache_dir().unwrap().join("manifest.bin"))
        );
    }

    #[test]
    fn cache_path_respects_tokf_home() {
        let rt = Runtime::builder().home("/custom/tokf_home").build();
        let search_dirs = vec![PathBuf::from("/tokf_test_nonexistent_dir/.tokf/filters")];
        let path = cache_path(&rt, &search_dirs);

        assert_eq!(
            path,
            Some(PathBuf::from("/custom/tokf_home/manifest.bin")),
            "cache path should be under TOKF_HOME when set"
        );
    }

    #[test]
    fn write_failure_does_not_propagate() {
        let tmp = TempDir::new().unwrap();
        let tokf_dir = tmp.path().join(".tokf");
        fs::create_dir_all(&tokf_dir).unwrap();
        // Block cache dir creation by placing a regular file at that path
        fs::write(tokf_dir.join("cache"), b"not a directory").unwrap();

        let search_dirs = vec![tokf_dir.join("filters")];
        let rt = Runtime::isolated();
        let result = discover_with_cache(&rt, &search_dirs);
        assert!(result.is_ok());
    }

    fn write_payloads_in_parallel(path: &Path, payloads: &[Vec<u8>]) {
        std::thread::scope(|scope| {
            let handles = payloads
                .iter()
                .map(|payload| {
                    let path = &path;
                    scope.spawn(move || write_manifest_bytes(path, payload))
                })
                .collect::<Vec<_>>();

            for handle in handles {
                handle.join().unwrap().unwrap();
            }
        });
    }

    fn leftover_paths(dir: &Path, final_path: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|entry_path| entry_path != final_path)
            .collect()
    }

    #[test]
    fn manifest_write_allows_parallel_writers() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("manifest.bin");
        let payloads = (0..32).map(|i| vec![i; 128 * 1024]).collect::<Vec<_>>();

        write_payloads_in_parallel(&path, &payloads);

        let data = fs::read(&path).unwrap();
        assert!(
            payloads.iter().any(|payload| payload.as_slice() == data),
            "final manifest should be one complete writer payload"
        );

        let leftovers = leftover_paths(tmp.path(), &path);
        assert!(
            leftovers.is_empty(),
            "temporary files should be cleaned up: {leftovers:?}"
        );
    }

    #[test]
    fn cached_filter_roundtrip() {
        let config: FilterConfig = toml::from_str("command = \"git push\"").unwrap();
        let hash = tokf_common::hash::canonical_hash(&config).unwrap_or_default();
        let rf = ResolvedFilter {
            config,
            hash: hash.clone(),
            source_path: PathBuf::from("/some/path/push.toml"),
            relative_path: PathBuf::from("git/push.toml"),
            priority: 1,
        };
        let cached = filter_to_cached(&rf).unwrap();
        let rf2 = cached_to_filter(cached).unwrap();

        assert_eq!(rf2.config.command.first(), "git push");
        assert_eq!(rf2.source_path, PathBuf::from("/some/path/push.toml"));
        assert_eq!(rf2.relative_path, PathBuf::from("git/push.toml"));
        assert_eq!(rf2.priority, 1);
        assert_eq!(rf2.hash, hash);
    }

    #[test]
    fn hash_survives_cache_roundtrip() {
        let config: FilterConfig = toml::from_str("command = \"cargo test\"").unwrap();
        let expected_hash = tokf_common::hash::canonical_hash(&config).unwrap();
        let rf = ResolvedFilter {
            config,
            hash: expected_hash.clone(),
            source_path: PathBuf::from("/fake/cargo/test.toml"),
            relative_path: PathBuf::from("cargo/test.toml"),
            priority: 0,
        };

        let cached = filter_to_cached(&rf).unwrap();
        assert_eq!(
            cached.hash, expected_hash,
            "hash must survive filter_to_cached"
        );

        let rf2 = cached_to_filter(cached).unwrap();
        assert_eq!(
            rf2.hash, expected_hash,
            "hash must survive cached_to_filter"
        );
    }

    #[test]
    fn binary_sentinel_in_mtimes() {
        let mtimes = compute_mtimes(&[]);
        assert!(mtimes.iter().any(|(k, _)| k == "<binary>"));
    }

    #[test]
    fn generate_shims_creates_scripts() {
        let tmp = TempDir::new().unwrap();
        let rt = Runtime::builder().home(tmp.path()).build();

        let filters = vec![
            make_resolved_filter("git push", 0),
            make_resolved_filter("cargo test", 0),
            make_resolved_filter("git commit", 0), // git should be deduped
        ];
        generate_shims(&rt, &filters);

        let shims = rt.shims_dir().unwrap();
        assert!(shims.exists());

        // git and cargo should have shims
        let git_shim = shims.join("git");
        let cargo_shim = shims.join("cargo");
        assert!(git_shim.exists(), "git shim should exist");
        assert!(cargo_shim.exists(), "cargo shim should exist");

        // tokf should NOT have a shim
        assert!(!shims.join("tokf").exists(), "tokf shim must not exist");

        // Check content
        let content = fs::read_to_string(&git_shim).unwrap();
        assert!(content.starts_with("#!/bin/sh\n"));
        assert!(
            content.contains("-c 'git'"),
            "shim should use shell mode with escaped command: {content}"
        );
        assert!(content.contains("\"$@\""));

        // Check permissions on unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&git_shim).unwrap().permissions().mode();
            assert_eq!(mode & 0o755, 0o755, "shim should be executable");
        }
    }

    #[test]
    fn generate_shims_clean_slate() {
        let tmp = TempDir::new().unwrap();
        let rt = Runtime::builder().home(tmp.path()).build();

        // Create a stale shim
        let shims = rt.shims_dir().unwrap();
        fs::create_dir_all(&shims).unwrap();
        fs::write(shims.join("stale_cmd"), "old").unwrap();

        let filters = vec![make_resolved_filter("git push", 0)];
        generate_shims(&rt, &filters);

        // Stale shim should be gone
        assert!(!shims.join("stale_cmd").exists());
        assert!(shims.join("git").exists());
    }

    #[test]
    fn generate_shims_includes_make_and_just() {
        let tmp = TempDir::new().unwrap();
        let rt = Runtime::builder().home(tmp.path()).build();

        let filters = vec![
            make_resolved_filter("make build", 0),
            make_resolved_filter("just test", 0),
        ];
        generate_shims(&rt, &filters);

        let shims = rt.shims_dir().unwrap();
        assert!(shims.join("make").exists(), "make shim should exist");
        assert!(shims.join("just").exists(), "just shim should exist");
    }

    #[test]
    fn generate_shims_extracts_basename() {
        let tmp = TempDir::new().unwrap();
        let rt = Runtime::builder().home(tmp.path()).build();

        let filters = vec![make_resolved_filter("/usr/bin/git push", 0)];
        generate_shims(&rt, &filters);

        let shims = rt.shims_dir().unwrap();
        assert!(shims.join("git").exists(), "basename should be extracted");
        // Only the basename "git" should exist, not "usr" or any other directory
        let entries: Vec<_> = fs::read_dir(&shims)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["git"], "only basename shim should exist");
    }

    #[test]
    fn generate_shims_cleans_up_when_disabled() {
        let tmp = TempDir::new().unwrap();
        let rt = Runtime::builder().home(tmp.path()).build();

        // Create shims directory with existing shim scripts
        let shims = rt.shims_dir().unwrap();
        fs::create_dir_all(&shims).unwrap();
        fs::write(shims.join("git"), "#!/bin/sh\nold shim").unwrap();
        fs::write(shims.join("cargo"), "#!/bin/sh\nold shim").unwrap();
        assert!(shims.exists());

        // Write global config disabling shims
        let config_path = rt.user_dir().unwrap().join("config.toml");
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(&config_path, "[shims]\nenabled = false\n").unwrap();

        let filters = vec![make_resolved_filter("git push", 0)];
        generate_shims(&rt, &filters);

        // Shims directory should be removed
        assert!(
            !shims.exists(),
            "shims directory should be removed when disabled"
        );
    }

    #[test]
    fn stale_cache_triggers_rebuild() {
        let tmp = TempDir::new().unwrap();
        let tokf_dir = tmp.path().join(".tokf");
        let filters_dir = tokf_dir.join("filters");
        fs::create_dir_all(&filters_dir).unwrap();

        fs::write(filters_dir.join("first.toml"), "command = \"first cmd\"").unwrap();
        let search_dirs = vec![filters_dir.clone()];
        let rt = Runtime::isolated();

        // First run: populates cache
        let filters1 = discover_with_cache(&rt, &search_dirs).unwrap();
        let count1 = filters1
            .iter()
            .filter(|f| f.priority < crate::config::STDLIB_PRIORITY)
            .count();
        assert_eq!(count1, 1);

        // Brief pause then add a new filter (updates dir mtime)
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(filters_dir.join("second.toml"), "command = \"second cmd\"").unwrap();

        // Second run: cache is stale, rebuilds with both filters
        let filters2 = discover_with_cache(&rt, &search_dirs).unwrap();
        let count2 = filters2
            .iter()
            .filter(|f| f.priority < crate::config::STDLIB_PRIORITY)
            .count();
        assert_eq!(count2, 2);
    }
}
