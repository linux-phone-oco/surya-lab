//! How a run of the start from memory ends: every ending has its letter, in the words of the go (the note of docs
//! item surya-small-image-started), so that a keeper needs no judgement.

/// The letters, declared in the order in which they are decided: of all that fit one run, the first here is its
/// outcome. This list is the one place that says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Letter {
    F,
    H,
    D,
    G,
    E,
    I,
    C,
    B,
    A,
}

impl Letter {
    pub fn letter(self) -> char {
        match self {
            Letter::A => 'a',
            Letter::B => 'b',
            Letter::C => 'c',
            Letter::D => 'd',
            Letter::E => 'e',
            Letter::F => 'f',
            Letter::G => 'g',
            Letter::H => 'h',
            Letter::I => 'i',
        }
    }

    /// What happened, in the go's words.
    pub fn words(self) -> &'static str {
        match self {
            Letter::A => "started from memory, the lease held past the window and let go, the image restarted itself, the old system back",
            Letter::B => "surya's old system did not bring it to its bootloader by restart2: no start was made",
            Letter::C => "started, but the petter says UNGUARDED: the lease was not tried",
            Letter::D => "refused, with the bootloader's words",
            Letter::E => "it left fastboot and the image was not seen",
            Letter::F => "nothing answers within all bounds",
            Letter::G => "a condition not met: the start it was for was not made",
            Letter::H => "the image outlives its window or its lapsed lease",
            Letter::I => "a start was made and did not go as planned: the image ended sooner than it should, or the run was cut short",
        }
    }

    /// What follows, in the go's words.
    pub fn next(self) -> &'static str {
        match self {
            Letter::A => "with the first start's earlier pass the proof is met: the way is open for the Debian root from memory",
            Letter::B => "read what was kept of the way (to-fastboot.txt and after: boot ids, 0x88f, restart2's words, the seconds to the next kernel); where they fit the word not heeded, next is the kernel that also writes the IMEM word (research surya-word-misses-abl); where they fit a freeze the fuse ended, nothing is shown of the word",
            Letter::C => "next is the watchdog's name or module, from the driver it saw",
            Letter::D => "only `boot` is written next, on the author's go",
            Letter::E => "read the run's folder; no words are kept over this restart (seen empty on 2026-12-23); no second try",
            Letter::F => "stop, touch nothing, tell the lane coordinator: the author is asked for one key press",
            Letter::G => "put right what the run says was not met, then the run may be made",
            Letter::H => "the petter's fault; it was told to restart; no other start",
            Letter::I => "read the run's folder (the image's log as taken over the shell; no words are kept over this restart, seen empty on 2026-12-23); no other start",
        }
    }
}

/// One thing a run ended on: its letter and what was seen.
#[derive(Debug, Clone, PartialEq)]
pub struct Ending {
    pub letter: Letter,
    pub why: String,
}

impl Ending {
    pub fn new(letter: Letter, why: impl Into<String>) -> Ending {
        Ending {
            letter,
            why: why.into(),
        }
    }

    /// Of all that fit, the outcome: the first letter in the order of [`Letter`], with everything that was said.
    pub fn first(found: &[Ending]) -> Option<Ending> {
        let letter = found.iter().map(|e| e.letter).min()?;
        let why: Vec<&str> = found.iter().map(|e| e.why.as_str()).collect();
        Some(Ending::new(letter, why.join("\n")))
    }

    pub fn text(&self) -> String {
        let letter = self.letter.letter();
        format!(
            "{}\nOUTCOME ({letter}): {}\nNEXT ({letter}): {}",
            self.why,
            self.letter.words(),
            self.letter.next()
        )
    }
}

/// What one run has done and seen so far.
#[derive(Debug, Default)]
pub struct Tale {
    /// everything the run ended on: the outcome is the first of them
    pub found: Vec<Ending>,
    /// the lab machine's clock when the last start was sent: none, nothing was started
    pub started_at: Option<u64>,
    /// restart2 was sent to the old system in this run
    pub sent_by_restart2: bool,
    /// the lab machine's clock when it was sent
    pub restart2_at: Option<u64>,
    /// the file for a start's kept words that could not be read yet: the phone was at its fastboot screen
    pub unread: Option<&'static str>,
    /// what was read before a start that the report says again
    pub notes: Vec<String>,
    /// what was last seen of the phone, and when
    pub saw: Option<String>,
}
