//! Your sync key: a secret only your own machines hold, so the memories you export on one of
//! them arrive active on another, while everyone else's still wait for review.
//!
//! The key lives next to your user config (`sync.key`), never in a repository: a `.memoryrc`
//! can't name it, set it or turn it off. Export signs each entry with HMAC-SHA256 over its
//! metadata; import accepts an entry without asking only when the signature checks out with
//! your key and the text is the text that was signed.
use anyhow::{bail, ensure, Context, Result};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

type HmacSha256 = Hmac<Sha256>;

/// What the signature covers is versioned, so a later format can't be confused with this one.
const DOMAIN: &str = "memctrl-sync-v1\n";
const KEY_BYTES: usize = 32;

#[derive(Clone, PartialEq, Eq)]
pub struct SyncKey {
    bytes: [u8; KEY_BYTES],
}

impl std::fmt::Debug for SyncKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SyncKey({})", self.id())
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

impl SyncKey {
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; KEY_BYTES];
        getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no randomness for a key: {e}"))?;
        Ok(Self { bytes })
    }

    /// From 64 hex digits (spaces around it ignored).
    pub fn parse(text: &str) -> Result<Self> {
        let text = text.trim().to_ascii_lowercase();
        let bytes = unhex(&text)
            .filter(|b| b.len() == KEY_BYTES)
            .context("a sync key is 64 hex digits (0-9, a-f)")?;
        let mut key = [0u8; KEY_BYTES];
        key.copy_from_slice(&bytes);
        Ok(Self { bytes: key })
    }

    pub fn to_hex(&self) -> String {
        hex(&self.bytes)
    }

    /// The key's name in exports: 8 hex digits of its SHA-256. Says which key, reveals nothing.
    pub fn id(&self) -> String {
        hex(&Sha256::digest(self.bytes)[..4])
    }

    fn mac(&self, message: &str) -> HmacSha256 {
        let mut mac = HmacSha256::new_from_slice(&self.bytes).expect("HMAC takes any key length");
        mac.update(DOMAIN.as_bytes());
        mac.update(message.as_bytes());
        mac
    }

    /// Hex HMAC-SHA256 of `message`.
    pub fn sign(&self, message: &str) -> String {
        hex(&self.mac(message).finalize().into_bytes())
    }

    /// Whether `signature` (hex) is this key's signature of `message`, compared in constant time.
    pub fn verify(&self, message: &str, signature: &str) -> bool {
        match unhex(signature) {
            Some(bytes) => self.mac(message).verify_slice(&bytes).is_ok(),
            None => false,
        }
    }
}

/// `sync.key` beside your user config, or `None` when no config folder can be found.
pub fn default_path() -> Option<PathBuf> {
    crate::rules::UserConfig::default_path()
        .and_then(|config| config.parent().map(|dir| dir.join("sync.key")))
}

/// The key at `path`, `None` when there is no file. A file that isn't a key is an error, so a
/// broken key is never silently ignored.
pub fn load_from(path: &Path) -> Result<Option<SyncKey>> {
    match std::fs::read_to_string(path) {
        Ok(text) => SyncKey::parse(&text)
            .map(Some)
            .with_context(|| format!("{} is not a sync key", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

/// Your key, if you made or set one.
pub fn load() -> Result<Option<SyncKey>> {
    match default_path() {
        Some(path) => load_from(&path),
        None => Ok(None),
    }
}

/// Writes `key` to `path`, readable by you only. Refuses to replace a different key unless
/// `replace`.
pub fn store_at(path: &Path, key: &SyncKey, replace: bool) -> Result<()> {
    if let Some(existing) = load_from(path)? {
        if existing == *key {
            return Ok(());
        }
        ensure!(
            replace,
            "{} already holds another key ({}); entries signed with it would stop arriving active",
            path.display(),
            existing.id()
        );
    }
    let dir = path.parent().context("the key lives in a folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let tmp = dir.join(format!(".sync.key.{}", std::process::id()));
    {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(&tmp) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                std::fs::remove_file(&tmp)?;
                options.open(&tmp)?
            }
            Err(error) => {
                return Err(error).with_context(|| format!("cannot write {}", tmp.display()))
            }
        };
        use std::io::Write;
        file.write_all(format!("{}\n", key.to_hex()).as_bytes())?;
        file.sync_all()?;
    }
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        bail!("cannot write {}: {error}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_round_trip_and_id() {
        let key = SyncKey::generate().unwrap();
        assert_eq!(SyncKey::parse(&key.to_hex()).unwrap(), key);
        assert_eq!(
            SyncKey::parse(&format!("  {}\n", key.to_hex().to_uppercase())).unwrap(),
            key
        );
        assert_eq!(key.id().len(), 8);
        assert!(!format!("{key:?}").contains(&key.to_hex()));
        assert!(SyncKey::parse("abc").is_err());
        assert!(SyncKey::parse(&"g".repeat(64)).is_err());
    }

    #[test]
    fn sign_and_verify() {
        let key = SyncKey::parse(&"11".repeat(32)).unwrap();
        let other = SyncKey::parse(&"22".repeat(32)).unwrap();
        let sig = key.sign("hello");
        assert_eq!(sig.len(), 64);
        assert!(key.verify("hello", &sig));
        assert!(!key.verify("hello!", &sig));
        assert!(!other.verify("hello", &sig));
        assert!(!key.verify("hello", "zz"));
        assert!(!key.verify("hello", &sig[..62]));
    }

    #[test]
    fn hmac_matches_rfc_4231_case_2() {
        // The crate's HMAC, checked once against the RFC vector (without the domain prefix).
        let mut mac = HmacSha256::new_from_slice(b"Jefe").unwrap();
        mac.update(b"what do ya want for nothing?");
        assert_eq!(
            hex(&mac.finalize().into_bytes()),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn store_refuses_to_replace_and_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("memctrl").join("sync.key");
        let key = SyncKey::generate().unwrap();
        store_at(&path, &key, false).unwrap();
        assert_eq!(load_from(&path).unwrap(), Some(key.clone()));
        store_at(&path, &key, false).unwrap();
        let other = SyncKey::generate().unwrap();
        assert!(store_at(&path, &other, false).is_err());
        store_at(&path, &other, true).unwrap();
        assert_eq!(load_from(&path).unwrap(), Some(other));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::write(&path, "not a key").unwrap();
        assert!(load_from(&path).is_err());
        assert_eq!(load_from(&dir.path().join("none")).unwrap(), None);
    }
}
