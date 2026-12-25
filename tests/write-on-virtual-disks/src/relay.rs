//! A relay between the tool and the writer that meddles with one shell line: an answer held back, a line lost on the
//! way, or a word of it changed. Everything else passes as it is. It serves only the virtual machine, in the case's
//! own network.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The address the tool is told in place of the writer's.
pub const ADDRESS: &str = "127.0.0.1";

#[derive(Clone, Copy)]
pub enum Meddling {
    /// everything passes as it is
    Nothing,
    /// what the writer says after the first line that asks `marked` comes late by `by`, and whatever follows on that
    /// connection behind it, as TCP keeps it
    Hold { marked: &'static str, by: Duration },
    /// the first line that holds `marked` never reaches the writer
    Lose { marked: &'static str },
    /// every `from` the tool says reaches the writer as `to`
    Rewrite {
        from: &'static str,
        to: &'static str,
    },
}

/// Listen on `listen` and pass each connection on to `to`; the port listened on.
pub fn start(listen: &str, to: String, meddling: Meddling) -> Result<u16, String> {
    let failed = |e: std::io::Error| format!("the relay on {listen}: {e}");
    let listener = TcpListener::bind(listen).map_err(failed)?;
    let port = listener.local_addr().map_err(failed)?.port();
    // held or lost once: whichever connection says the line first has it
    let done = Arc::new(AtomicBool::new(false));
    std::thread::spawn(move || {
        for from in listener.incoming().map_while(Result::ok) {
            // a port nothing listens on yet: the connection is closed, as it would be refused
            if let Ok(onward) = TcpStream::connect(&to) {
                pass(from, onward, meddling, done.clone());
            }
        }
    });
    Ok(port)
}

fn holds(piece: &[u8], word: &[u8]) -> bool {
    piece.windows(word.len()).any(|w| w == word)
}

fn replaced(piece: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(piece.len());
    let mut at = 0;
    while at < piece.len() {
        if piece[at..].starts_with(from) {
            out.extend_from_slice(to);
            at += from.len();
        } else {
            out.push(piece[at]);
            at += 1;
        }
    }
    out
}

fn pass(from: TcpStream, onward: TcpStream, meddling: Meddling, done: Arc<AtomicBool>) {
    let (Ok(back_to), Ok(back_from)) = (from.try_clone(), onward.try_clone()) else {
        return;
    };
    let hold: Arc<Mutex<Option<Instant>>> = Arc::default();
    let set = hold.clone();
    // the tool's shell writes a line at once, so each is looked at whole as it comes
    std::thread::spawn(move || {
        copy(from, onward, |piece| {
            let first = |marked: &str| {
                holds(piece, marked.as_bytes()) && !done.swap(true, Ordering::SeqCst)
            };
            match meddling {
                Meddling::Hold { marked, by } if first(marked) => {
                    if let Ok(mut until) = set.lock() {
                        *until = Some(Instant::now() + by);
                    }
                    Some(piece.to_vec())
                }
                Meddling::Lose { marked } if first(marked) => None,
                Meddling::Rewrite { from, to } => {
                    Some(replaced(piece, from.as_bytes(), to.as_bytes()))
                }
                _ => Some(piece.to_vec()),
            }
        });
    });
    std::thread::spawn(move || {
        copy(back_from, back_to, |piece| {
            let until = hold.lock().ok().and_then(|mut until| until.take());
            if let Some(left) = until.and_then(|u| u.checked_duration_since(Instant::now())) {
                std::thread::sleep(left);
            }
            Some(piece.to_vec())
        });
    });
}

/// Copy until one side ends, `each` saying what of every piece is passed on.
fn copy(mut from: TcpStream, mut to: TcpStream, mut each: impl FnMut(&[u8]) -> Option<Vec<u8>>) {
    let mut piece = [0u8; 64 << 10];
    loop {
        match from.read(&mut piece) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if let Some(onward) = each(&piece[..n]) {
                    if to.write_all(&onward).is_err() {
                        break;
                    }
                }
            }
        }
    }
    let _ = to.shutdown(Shutdown::Write);
}
