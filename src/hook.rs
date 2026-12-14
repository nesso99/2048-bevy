//! Opt-in QA hook. Off unless `TWENTY48_TEST_HOOK` is a directory.
//!
//! Lines on `$DIR/in` and the unix socket `$DIR/sock`: `left`, `right`, `up`,
//! `down`, `new game`, `dump`, `frame`. `dump` and each move write
//! `$DIR/state.json`. `frame` asks Bevy for `$DIR/frame.png`. The game has no undo.

use crate::logic::{Direction, Game};
use bevy::prelude::Resource;
use std::io::{Read, Seek};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookAction {
    Move(Direction),
    NewGame,
    Dump,
    Frame,
}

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

struct Client {
    stream: UnixStream,
    buf: String,
}

#[derive(Resource)]
pub struct TestHook {
    dir: PathBuf,
    file_pos: u64,
    pending: String,
    listener: UnixListener,
    clients: Vec<Client>,
}

impl TestHook {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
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
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, self.dir.join("state.json"));
        }
    }

    pub fn frame_path(&self) -> PathBuf {
        self.dir.join("frame.png")
    }

    fn poll_file(&mut self, out: &mut Vec<HookAction>) {
        let mut file = match std::fs::File::open(self.dir.join("in")) {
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
        let mut buf = String::new();
        if file.read_to_string(&mut buf).is_err() {
            return;
        }
        self.file_pos += buf.len() as u64;
        push_text(&mut self.pending, &buf, out);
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

fn push_text(buf: &mut String, text: &str, out: &mut Vec<HookAction>) {
    buf.push_str(text);
    while let Some(i) = buf.find('\n') {
        let line: String = buf.drain(..=i).collect();
        if let Some(action) = parse_command(&line) {
            out.push(action);
        }
    }
}

#[cfg(test)]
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
}
