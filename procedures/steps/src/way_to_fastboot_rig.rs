//! The real rig of `procedures/show-the-way-to-fastboot.rs` and its steps: the bench of the start from memory, told
//! the other image, and the finder's port. What is decided with what they say is in way_to_fastboot.rs.

use crate::ending::Tale;
use crate::from_memory::Rig;
use crate::from_memory_rig::{image_connection, lab_machine_is_ready, Bench};
use crate::keep::sha256_hex;
use crate::ramdisk::DEFAULT_BOOT;
use crate::reach::declared_path;
use crate::way_to_fastboot::{brought_to_fastboot, closed, starts, Cable, Letter, Stop, Way};
use lpoco_attended::dev;
use std::cell::{Cell, RefCell};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// Seconds to connect to the port, and to wait for its line.
const CONNECT_S: u64 = 3;
const LINE_S: u64 = 10;

/// The finder's port on the image's address.
pub struct Port {
    address: String,
}

impl Port {
    /// `address` as `HOST:PORT`.
    pub fn at(address: String) -> Port {
        Port { address }
    }
}

impl Cable for Port {
    fn exchange(&self, word: Option<&str>) -> Result<String, String> {
        let address = self
            .address
            .to_socket_addrs()
            .map_err(|e| format!("{}: {e}", self.address))?
            .next()
            .ok_or_else(|| format!("{} is no address", self.address))?;
        let why = |e: std::io::Error| format!("{address}: {e}");
        let mut stream =
            TcpStream::connect_timeout(&address, Duration::from_secs(CONNECT_S)).map_err(why)?;
        stream
            .set_read_timeout(Some(Duration::from_secs(LINE_S)))
            .map_err(why)?;
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line).map_err(why)?;
        if let Some(word) = word {
            writeln!(stream, "{word}").map_err(why)?;
        }
        // a line cut off before its end is no line: asked again
        line.ends_with('\n')
            .then_some(line)
            .ok_or_else(|| format!("{address} closed without a whole line"))
    }
}

/// Which image a run starts. What the finder looks for, the word and the waits are one for both
/// (`[procedures.surya-way-to-fastboot]`): D looks where that image looks, and is judged by the same verdict.
#[derive(Debug, Clone, Copy)]
struct Shown {
    /// the `[procedures.TABLE]` that declares its `image` and `image_sha256`
    table: &'static str,
    /// where the run keeps what it reads, under the lab machine's folder of this phone
    folder: &'static str,
    /// the command that packs it
    packed_by: &'static str,
}

const THE_WAY: Shown = Shown {
    table: "surya-way-to-fastboot",
    folder: "way-to-fastboot",
    packed_by: "procedures/pack-small-image.rs",
};

const THE_DEFAULT: Shown = Shown {
    table: DEFAULT_BOOT,
    folder: "default-boot-way-to-fastboot",
    packed_by: "procedures/pack-small-image.rs --stage default",
};

/// Seconds past D's window in which it is in fastboot, if it ever is by itself.
const WINDOW_MARGIN_S: u64 = 60;

struct Run {
    bench: Bench,
    port: Port,
    way: Way,
    shown: Shown,
}

impl Run {
    fn from_device(shown: Shown) -> Run {
        let way = |key: &str| dev(&format!("procedures.surya-way-to-fastboot.{key}"));
        let secs = |key: &str| {
            u64::try_from(way(key).int()).unwrap_or_else(|_| panic!("{key} is negative"))
        };
        let own = |key: &str| dev(&format!("procedures.{}.{key}", shown.table)).text();
        let mut bench = Bench::from_device(shown.folder);
        let image = own("image");
        let sha256 = own("image_sha256");
        bench.facts.image = declared_path(&image).unwrap_or_else(|_| PathBuf::from(&image));
        bench.facts.image_sha256 = (sha256 != "none").then_some(sha256);
        let net = dev("procedures.surya-pack-small-image.net").int();
        let port = u16::try_from(secs("port")).unwrap_or_else(|_| panic!("port is no port"));
        let address = format!("{}:{port}", image_connection(net, port, 0).address);
        // D has no shell and ends itself only at its window: a shorter wait would call it lost and ask for a hand
        let outlived = match shown.table {
            DEFAULT_BOOT => {
                u64::try_from(dev(&format!("procedures.{DEFAULT_BOOT}.window")).int())
                    .unwrap_or_default()
                    + WINDOW_MARGIN_S
            }
            _ => 0,
        };
        bench.facts.back_wait = bench.facts.back_wait.max(outlived);
        Run {
            bench,
            port: Port { address },
            way: Way {
                partition: way("partition").text(),
                word: way("word").text(),
                starts: u32::try_from(secs("starts")).unwrap_or(u32::MAX),
                line_wait: secs("line_wait"),
                fastboot_wait: secs("fastboot_wait").max(outlived),
                // D's starts go fastboot to fastboot: its old system is not started before or after them
                stays_in_fastboot: shown.table == DEFAULT_BOOT,
            },
            shown,
        }
    }

    /// The image to start is the declared one; restart2, sent to the old system, too.
    fn declared(&self) -> Result<(), String> {
        let facts = &self.bench.facts;
        facts.check()?;
        let Shown {
            table, packed_by, ..
        } = self.shown;
        let sum = facts.image_sha256.as_ref().ok_or_else(|| {
            format!("[procedures.{table}] image_sha256 is \"none\": {packed_by} packs it")
        })?;
        let path = facts.image.display();
        let bytes = self
            .bench
            .image()
            .ok_or_else(|| format!("{path} cannot be read: {packed_by} packs it"))?;
        if sha256_hex(&bytes) != *sum {
            return Err(format!("{path} has not the sha256 device.toml declares"));
        }
        facts
            .tool_is_declared(self.bench.tool().as_deref())
            .map(drop)
    }
}

/// The steps of the entry file, and what the run has done so far.
#[derive(Clone)]
pub struct Show {
    run: Rc<Run>,
    tale: Rc<RefCell<Tale>>,
    /// how the steps came out; none while the starts have neither passed nor stopped
    ran: Rc<RefCell<Option<Result<(), Stop>>>>,
    ended: Rc<Cell<bool>>,
}

impl Show {
    /// The image that only shows the way to fastboot.
    pub fn from_device() -> Show {
        Show::of(THE_WAY)
    }

    /// D, the default boot image: its starts from memory, the old `userdata` in place.
    pub fn of_the_default_boot() -> Show {
        Show::of(THE_DEFAULT)
    }

    fn of(shown: Shown) -> Show {
        Show {
            run: Rc::new(Run::from_device(shown)),
            tale: Rc::default(),
            ran: Rc::default(),
            ended: Rc::default(),
        }
    }

    pub fn the_image_and_the_tool_are_the_declared_ones(
        &self,
    ) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.noted(s.run.declared().map_err(not_met))
    }

    pub fn the_lab_machine_is_ready(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.noted(lab_machine_is_ready(s.run.bench.folder()).map_err(not_met))
    }

    pub fn surya_is_brought_to_fastboot(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || {
            let done = brought_to_fastboot(
                &s.run.bench,
                &s.run.bench.facts,
                &s.run.way,
                &mut s.tale.borrow_mut(),
            );
            s.noted(done)
        }
    }

    pub fn the_starts_in_a_row(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || {
            let done = starts(
                &s.run.bench,
                &s.run.port,
                &s.run.bench.facts,
                &s.run.way,
                &mut s.tale.borrow_mut(),
            );
            if done.is_ok() {
                *s.ran.borrow_mut() = Some(Ok(()));
            }
            s.noted(done)
        }
    }

    /// The last step of a run whose steps all passed, and the way back of one that stopped: once.
    pub fn surya_is_left_and_the_outcome_written(&self) -> impl FnOnce() -> Result<(), String> {
        let s = self.clone();
        move || s.end()
    }

    fn noted(&self, done: Result<(), Stop>) -> Result<(), String> {
        done.map_err(|stop| {
            let why = stop.why.clone();
            *self.ran.borrow_mut() = Some(Err(stop));
            why
        })
    }

    fn end(&self) -> Result<(), String> {
        if self.ended.replace(true) {
            return Ok(());
        }
        let bench = &self.run.bench;
        let (letter, text) = closed(
            bench,
            &bench.facts,
            &self.run.way,
            &mut self.tale.borrow_mut(),
            self.ran.borrow().as_ref(),
        );
        println!("{text}");
        bench.keep("outcome.txt", &text)?;
        if let Ok(folder) = bench.folder() {
            println!("all of it: {}", folder.path().display());
        }
        (letter == Letter::A)
            .then_some(())
            .ok_or_else(|| format!("the run ended with ({}), said above", letter.letter()))
    }
}

fn not_met(why: String) -> Stop {
    Stop {
        letter: Letter::G,
        why,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::manifest;

    /// Both runs start an image of their own, packed by its own command, and keep what they read apart.
    #[test]
    fn each_run_is_told_its_own_image() {
        let file = manifest();
        let image = |shown: Shown| {
            let own = &file["procedures"][shown.table];
            assert!(own["image_sha256"].as_str().is_some(), "{}", shown.table);
            own["image"].as_str().unwrap().to_string()
        };
        assert!(image(THE_WAY).ends_with("/boot-surya-word.img"));
        assert!(image(THE_DEFAULT).ends_with("/boot-surya-default.img"));
        assert_ne!(THE_WAY.folder, THE_DEFAULT.folder);
        assert!(THE_DEFAULT.packed_by.ends_with("--stage default"));
    }
}
