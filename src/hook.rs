//! Opt-in QA hook. Off unless `TWENTY48_TEST_HOOK` is a directory the current
//! user owns with no group or world access. Use `$XDG_RUNTIME_DIR/twenty48-hook`.
//! On Windows the hook stays off.
//!
//! Moves and new game write the real `save.json`. Set `XDG_DATA_HOME` to an
//! isolated directory before launching, or the hook changes the user's save.
//!
//! Lines on `$DIR/in` (a regular file) and the unix socket `$DIR/sock`: `left`,
//! `right`, `up`, `down`, `new game`, `dump`, `frame`. `dump` and each move write
//! `$DIR/state.json`. `frame` asks Bevy for `$DIR/frame.png`. The game has no undo.

use crate::logic::{Direction, Game};
use bevy::prelude::Resource;
#[cfg(unix)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::io::{Read, Seek, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

// Linux open(2). O_NOFOLLOW rejects a symlink `in`. O_NONBLOCK keeps a FIFO
// from stalling the game thread if one is swapped in after the type check.
#[cfg(unix)]
const O_NOFOLLOW: i32 = 0x20000;
#[cfg(unix)]
const O_NONBLOCK: i32 = 0x800;

/// Windows has no unix-socket hook. `TWENTY48_TEST_HOOK` is ignored.
#[cfg(windows)]
#[derive(Resource)]
pub struct TestHook {
    _private: (),
}

#[cfg(windows)]
impl TestHook {
    pub fn from_env() -> Option<Self> {
        match std::env::var_os("TWENTY48_TEST_HOOK") {
            Some(dir) if !dir.is_empty() => {
                eprintln!("twenty48: test hook off (unix only)");
                None
            }
            _ => None,
        }
    }

    pub fn poll(&mut self) -> Vec<HookAction> {
        Vec::new()
    }

    pub fn write_state(&self, _game: &Game, _best: u32) {}

    pub fn prepare_frame(&self) -> std::io::Result<PathBuf> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "test hook is unix-only",
        ))
    }
}

#[cfg_attr(windows, allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookAction {
    Move(Direction),
    NewGame,
    Dump,
    Frame,
}

#[cfg_attr(windows, allow(dead_code))]
pub fn parse_command(line: &str) -> Option<HookAction> {
    match line.trim().to_ascii_lowercase().as_str() {
        "left" => Some(HookAction::Move(Direction::Left)),
        "right" => Some(HookAction::Move(Direction::Right)),
        "up" => Some(HookAction::Move(Direction::Up)),
        "down" => Some(HookAction::Move(Direction::Down)),
        "new" | "new game" => Some(HookAction::NewGame),
        "dump" => Some(HookAction::Dump),
        "frame" => Some(HookAction::Frame),
        _ => None,
    }
}

#[cfg(unix)]
struct Client {
    stream: UnixStream,
    buf: String,
}

#[cfg(unix)]
#[derive(Resource)]
pub struct TestHook {
    dir: PathBuf,
    file_pos: u64,
    pending: String,
    listener: UnixListener,
    clients: Vec<Client>,
}

#[cfg(unix)]
impl TestHook {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        ensure_private_dir(dir)?;
        let sock = dir.join("sock");
        match std::fs::remove_file(&sock) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        let listener = UnixListener::bind(&sock)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            dir: dir.to_path_buf(),
            file_pos: 0,
            pending: String::new(),
            listener,
            clients: Vec::new(),
        })
    }

    /// None when the variable is unset or empty, which is the shipped default.
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var_os("TWENTY48_TEST_HOOK")?;
        if dir.is_empty() {
            return None;
        }
        match Self::open(Path::new(&dir)) {
            Ok(hook) => Some(hook),
            Err(err) => {
                eprintln!("twenty48: test hook off ({err})");
                None
            }
        }
    }

    pub fn poll(&mut self) -> Vec<HookAction> {
        let mut out = Vec::new();
        self.poll_file(&mut out);
        self.accept_clients();
        self.read_clients(&mut out);
        out
    }

    pub fn write_state(&self, game: &Game, best: u32) {
        let body = serde_json::json!({
            "grid": game.cells(),
            "score": game.score,
            "best": best,
        })
        .to_string();
        let tmp = self.dir.join("state.json.tmp");
        if write_exclusive(&tmp, body.as_bytes()).is_ok() {
            let _ = std::fs::rename(&tmp, self.dir.join("state.json"));
        }
    }

    /// Path Bevy should write, after a planted symlink or fifo is rejected.
    ///
    /// shortcut: Bevy opens this path later, so a symlink planted after this
    /// still wins; upgrade when the screenshot can be written here.
    pub fn prepare_frame(&self) -> std::io::Result<PathBuf> {
        let path = self.dir.join("frame.png");
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                std::fs::remove_file(&path)?;
                Ok(path)
            }
            Ok(meta) if meta.file_type().is_file() => Ok(path),
            Ok(_) => Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "frame.png is not a regular file",
            )),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(path),
            Err(err) => Err(err),
        }
    }

    fn poll_file(&mut self, out: &mut Vec<HookAction>) {
        let mut file = match open_regular(&self.dir.join("in")) {
            Ok(file) => file,
            Err(_) => return,
        };
        let len = file
            .metadata()
            .map(|meta| meta.len())
            .unwrap_or(self.file_pos);
        if len < self.file_pos {
            self.file_pos = 0;
            self.pending.clear();
        }
        if file.seek(std::io::SeekFrom::Start(self.file_pos)).is_err() {
            return;
        }
        let mut bytes = Vec::new();
        if file.read_to_end(&mut bytes).is_err() {
            return;
        }
        self.file_pos += bytes.len() as u64;
        let text = String::from_utf8_lossy(&bytes);
        push_text(&mut self.pending, &text, out);
    }

    fn accept_clients(&mut self) {
        loop {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if stream.set_nonblocking(true).is_ok() {
                        self.clients.push(Client {
                            stream,
                            buf: String::new(),
                        });
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    }

    fn read_clients(&mut self, out: &mut Vec<HookAction>) {
        self.clients.retain_mut(|client| {
            let mut bytes = [0u8; 256];
            loop {
                match client.stream.read(&mut bytes) {
                    Ok(0) => {
                        if let Some(action) = parse_command(&client.buf) {
                            out.push(action);
                        }
                        return false;
                    }
                    Ok(n) => {
                        let text = String::from_utf8_lossy(&bytes[..n]);
                        push_text(&mut client.buf, &text, out);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => return true,
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => return false,
                }
            }
        });
    }
}

#[cfg(unix)]
fn ensure_private_dir(dir: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(dir) {
        Ok(_) => require_private_dir(dir),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)?;
            require_private_dir(dir)
        }
        Err(err) => Err(err),
    }
}

#[cfg(unix)]
fn require_private_dir(dir: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(dir)?;
    let uid = std::fs::metadata("/proc/self")?.uid();
    if meta.file_type().is_dir() && meta.uid() == uid && meta.mode() & 0o077 == 0 {
        return Ok(());
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "hook dir must be a real directory owned by the current user with no group or world access",
    ))
}

#[cfg(unix)]
fn open_regular(path: &Path) -> std::io::Result<std::fs::File> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "hook input must be a regular file",
        ));
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(path)?;
    if file.metadata()?.file_type().is_file() {
        Ok(file)
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "hook input must be a regular file",
        ))
    }
}

/// Replace `path` with a new file. `remove_file` on a symlink unlinks the
/// link, and `create_new` (O_EXCL) will not follow one planted in the gap.
#[cfg(unix)]
fn write_exclusive(path: &Path, body: &[u8]) -> std::io::Result<()> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_file() || meta.file_type().is_symlink() {
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(err),
            }
        } else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "hook output path is not a file",
            ));
        }
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(body)?;
    Ok(())
}

#[cfg(unix)]
fn push_text(buf: &mut String, text: &str, out: &mut Vec<HookAction>) {
    buf.push_str(text);
    while let Some(i) = buf.find('\n') {
        let line: String = buf.drain(..=i).collect();
        if let Some(action) = parse_command(&line) {
            out.push(action);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn command_names() {
        assert_eq!(
            parse_command("left"),
            Some(HookAction::Move(Direction::Left))
        );
        assert_eq!(
            parse_command(" Right "),
            Some(HookAction::Move(Direction::Right))
        );
        assert_eq!(parse_command("up"), Some(HookAction::Move(Direction::Up)));
        assert_eq!(
            parse_command("down"),
            Some(HookAction::Move(Direction::Down))
        );
        assert_eq!(parse_command("new"), Some(HookAction::NewGame));
        assert_eq!(parse_command("New Game"), Some(HookAction::NewGame));
        assert_eq!(parse_command("dump"), Some(HookAction::Dump));
        assert_eq!(parse_command("frame"), Some(HookAction::Frame));
        assert_eq!(parse_command("undo"), None);
        assert_eq!(parse_command(""), None);
    }

    #[test]
    fn private_dir_exclusive_write_and_regular_script() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = std::env::temp_dir().join(format!(
            "twenty48-hook-secure-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir(&tmp).unwrap();
        let _guard = scopeguard(&tmp);

        let shared = tmp.join("shared");
        std::fs::create_dir(&shared).unwrap();
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(
            TestHook::open(&shared).is_err(),
            "a group/world-accessible directory must turn the hook off"
        );
        {
            let _env = EnvVar::set("TWENTY48_TEST_HOOK", &shared);
            assert!(TestHook::from_env().is_none());
        }

        let link = tmp.join("link");
        std::os::unix::fs::symlink(&shared, &link).unwrap();
        assert!(TestHook::open(&link).is_err());

        let dir = tmp.join("hook");
        let mut hook = TestHook::open(&dir).unwrap();
        let meta = std::fs::symlink_metadata(&dir).unwrap();
        assert_eq!(meta.mode() & 0o077, 0, "created hook dir is mode 0700");
        assert_eq!(meta.uid(), std::fs::metadata("/proc/self").unwrap().uid());

        let victim = tmp.join("victim");
        std::fs::write(&victim, b"secret").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("state.json.tmp")).unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("frame.png")).unwrap();
        hook.write_state(&Game::new_empty(), 3);
        assert_eq!(std::fs::read(&victim).unwrap(), b"secret");
        let state_bytes = std::fs::read(dir.join("state.json")).unwrap();
        let state: serde_json::Value = serde_json::from_slice(&state_bytes).unwrap();
        assert_eq!(state["best"].as_u64(), Some(3));
        assert!(std::fs::symlink_metadata(dir.join("state.json"))
            .unwrap()
            .file_type()
            .is_file());
        assert_eq!(
            std::fs::symlink_metadata(dir.join("state.json"))
                .unwrap()
                .mode()
                & 0o077,
            0
        );

        assert!(hook.prepare_frame().is_ok());
        assert_eq!(std::fs::read(&victim).unwrap(), b"secret");
        assert!(std::fs::symlink_metadata(dir.join("frame.png")).is_err());

        std::fs::write(tmp.join("script"), b"dump\n").unwrap();
        std::os::unix::fs::symlink(tmp.join("script"), dir.join("in")).unwrap();
        assert!(hook.poll().is_empty(), "a symlink in-file is not a command");
        std::fs::remove_file(dir.join("in")).unwrap();

        assert!(std::process::Command::new("mkfifo")
            .arg(dir.join("in"))
            .status()
            .unwrap()
            .success());
        assert!(hook.poll().is_empty(), "a fifo must not be read");
        std::fs::remove_file(dir.join("in")).unwrap();

        std::fs::write(dir.join("in"), b"\xff\ndump\n").unwrap();
        assert_eq!(hook.poll(), vec![HookAction::Dump]);
        assert!(hook.poll().is_empty(), "the bad byte must not replay");
    }

    struct EnvVar;

    impl EnvVar {
        fn set(key: &str, value: &std::path::Path) -> Self {
            std::env::set_var(key, value);
            Self
        }
    }

    impl Drop for EnvVar {
        fn drop(&mut self) {
            std::env::remove_var("TWENTY48_TEST_HOOK");
        }
    }

    fn scopeguard(path: &std::path::Path) -> impl Drop {
        struct Guard(std::path::PathBuf);
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        Guard(path.to_path_buf())
    }
}
