//! How a run of the Debian root from memory ends (procedures/first-root-from-memory.md): its own letters. A letter the
//! start from memory also has means the same here (ending.rs); what a root adds are j to p.
//!
//! Also what the run of image-install ended on: image-install has no result as data, only its own words, so the step
//! it says it failed at is read from them (its release 0.1.0, image-install/src/install.rs).

use crate::ending;

/// Declared in the order in which they are decided: of all that fit one run, the first here is its outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Letter {
    F,
    H,
    D,
    G,
    B,
    E,
    C,
    J,
    K,
    L,
    M,
    O,
    P,
    I,
    N,
    A,
}

impl Letter {
    pub const ALL: [Letter; 16] = [
        Letter::F,
        Letter::H,
        Letter::D,
        Letter::G,
        Letter::B,
        Letter::E,
        Letter::C,
        Letter::J,
        Letter::K,
        Letter::L,
        Letter::M,
        Letter::O,
        Letter::P,
        Letter::I,
        Letter::N,
        Letter::A,
    ];

    pub fn letter(self) -> char {
        "fhdgbecjklmopina".chars().nth(self as usize).unwrap_or('?')
    }

    /// What was seen.
    pub fn words(self) -> &'static str {
        match self {
            Letter::A => "the Debian root started from memory as it should be and was left as the run says: surya in fastboot by the word, or, in the stages that let the lease lapse or restart plainly, on its kept Debian",
            Letter::B => "surya did not come to its bootloader from its kept Debian, by restart2 or by the word to D: no start was made",
            Letter::C => "started, but the petter says UNGUARDED: no lease holds the image",
            Letter::D => "refused, with the bootloader's words",
            Letter::E => "it left fastboot and the image was not seen",
            Letter::F => "nothing answers within all bounds",
            Letter::G => "a condition not met: the start was not made",
            Letter::H => "the image or the root outlives its window or its lapsed lease",
            Letter::I => "a start was made and did not go as planned: the run was cut short or ended another way than the letters here",
            Letter::J => "the root was not put into the phone's memory: the push failed, its sum was wrong or it was not unpacked",
            Letter::K => "no hand-over: the ramdisk did not give its place to the root's init",
            Letter::L => "handed over, but Debian does not answer over ssh",
            Letter::M => "the root from memory answered, then ended sooner than the run ended it: its lease lapsed, or it restarted",
            Letter::N => "Debian is up but not as it should be: a failed unit, something of the storage mounted or swapped on, or a line of debian/first-start.md not met",
            Letter::O => "restart2 was run with the word bootloader and surya started its kept Debian: the word was not heeded",
            Letter::P => "the word was not given: the root was not restarted by restart2, and surya is not left in fastboot",
        }
    }

    /// What to read, and what follows.
    pub fn next(self) -> &'static str {
        match self {
            Letter::A => "read root.txt against debian/first-start.md and health.txt into its record; a root's three starts are judged by procedures/compare-starts.rs",
            Letter::B => "read to-fastboot*.txt as after the start from memory; no second try",
            Letter::C => "read kernel-stream.txt for the petter's why; no root is started again until it says GUARDED",
            Letter::D => "read boot.txt; nothing is written on this, the lane coordinator decides",
            Letter::E => "read kernel-stream.txt and usb.txt; no words are kept over a restart; no second try",
            Letter::F => "stop, send nothing more, tell the lane coordinator: the author holds volume down and power until the screen says FASTBOOT, with the phone on the cable",
            Letter::G => "put right what the run says was not met first",
            Letter::H => "the petter's fault; it was told to restart; no other start",
            Letter::I => "read the run's folder; no other start",
            Letter::J => "read install.txt and install.log for the step's words; the image ran and nothing was entered; the cable or the ramdisk's memory is the question",
            Letter::K => "read install.txt for switch_root's words and kernel-stream.txt: the ramdisk's hand-over (lab-tools) is the question",
            Letter::L => "read kernel-stream.txt: the last words of the kernel and of systemd; then usb.txt: whether the cable's device stayed",
            Letter::M => "read kernel-stream.txt for the petter's words (a lapse says so) and the lease in root.txt; a renewal that was refused or lost, or a root that restarted",
            Letter::N => "read root.txt: the unit, the mount or the line; the part that brought it is changed and the root packed again",
            Letter::O => "surya is on its kept Debian: the keeper reads the run's folder; no other start until why the word was not heeded is known",
            Letter::P => "the root is left to its lease, which lapses (outcome.txt says where surya goes then, or is): the keeper reads why there and, where it answers, takes it to fastboot again; no other start before that is put right",
        }
    }
}

/// The start from memory's letters, where a step shared with it ends the run.
impl From<ending::Letter> for Letter {
    fn from(shared: ending::Letter) -> Letter {
        match shared {
            ending::Letter::A => Letter::A,
            ending::Letter::B => Letter::B,
            ending::Letter::C => Letter::C,
            ending::Letter::D => Letter::D,
            ending::Letter::E => Letter::E,
            ending::Letter::F => Letter::F,
            ending::Letter::G => Letter::G,
            ending::Letter::H => Letter::H,
            ending::Letter::I => Letter::I,
        }
    }
}

/// The step image-install says it failed at, as a letter: `output` is what its run printed. None: it says no step
/// failed. A boot that failed is an image not seen only where image-install says it waited for its shell: after any
/// other failure it sends `fastboot reboot` itself, so a phone gone from fastboot says nothing.
pub fn of_install(output: &str) -> Option<Letter> {
    // the error may run over several lines (fastboot's whole text is in it): from its first line to the end
    let at = output
        .split_inclusive('\n')
        .scan(0, |from, line| {
            let here = (*from, line);
            *from += line.len();
            Some(here)
        })
        .filter(|(_, line)| line.contains(") failed: "))
        .last()?
        .0;
    let failed = &output[at..];
    let named = failed.lines().next().unwrap_or_default();
    let step = |name: &str| named.contains(&format!("({name} ")) && named.contains("step ");
    Some(if step("boot") {
        if failed.contains("(remote:") {
            Letter::D
        } else if failed.contains("no connection to ") {
            Letter::E
        } else {
            Letter::G
        }
    } else if step("push") {
        Letter::J
    } else if step("enter") {
        if failed.contains("did not answer after the handover") {
            Letter::L
        } else if failed.contains("the check `") {
            Letter::N
        } else if failed.contains("`switch_root ") {
            Letter::K
        } else {
            // a line of the entry before the hand-over: the folder, the mount, the unpack
            Letter::J
        }
    } else if failed.contains("before step 1") {
        Letter::G
    } else {
        Letter::I
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_of_the_letters_is_the_one_the_page_gives() {
        assert!(Letter::ALL.windows(2).all(|p| p[0] < p[1]));
        let said: String = Letter::ALL.iter().map(|l| l.letter()).collect();
        assert_eq!(said, "fhdgbecjklmopina");
    }

    #[test]
    fn a_shared_steps_letter_means_the_same_here() {
        use ending::Letter as S;
        for shared in [S::A, S::B, S::C, S::D, S::E, S::F, S::G, S::H, S::I] {
            assert_eq!(Letter::from(shared).letter(), shared.letter());
        }
    }

    // NOT CAPTURED: these lines are written after image-install 0.1.0's own format strings (install.rs `run`,
    // `Started::run`); the rehearsal in a virtual machine replaces them with what it prints.
    #[test]
    fn the_step_image_install_failed_at_is_the_letter() {
        let failed =
            |step: &str, why: &str| format!("step 1\n{step} failed: {why}; the way back was run");
        let cases = [
            (
                "step 1 (boot boot)",
                "fastboot boot ended with exit 1: FAILED (remote: 'x')",
                Letter::D,
            ),
            (
                "step 1 (boot boot)",
                "no connection to 172.16.44.1:23: timed out",
                Letter::E,
            ),
            (
                "step 2 (push root)",
                "sha256 on the device is 0, the packed image's is 1",
                Letter::J,
            ),
            (
                "step 3 (enter root)",
                "`switch_root /mm /sbin/init` ended with status 1: x",
                Letter::K,
            ),
            (
                "step 3 (enter root)",
                "the root's sshd at root@172.16.44.1:22 did not answer after the handover: x",
                Letter::L,
            ),
            (
                "step 3 (enter root)",
                "the check `true` did not hold within 180 s of the start",
                Letter::N,
            ),
            (
                "step 3 (enter root)",
                "`gzip -dc /tmp/root.tar.gz | tar -x -C /mm` ended with status 1: x",
                Letter::J,
            ),
        ];
        for (step, why, letter) in cases {
            assert_eq!(of_install(&failed(step, why)), Some(letter), "{why}");
        }
        // fastboot says it over several lines, and the phone stays where it was
        let refused = failed(
            "step 1 (boot boot)",
            "fastboot boot ended with exit 1: Sending 'boot.img' OKAY\nBooting FAILED (remote: 'x')\nfastboot: error: Command failed",
        );
        assert_eq!(of_install(&refused), Some(Letter::D));
        let cut = failed(
            "step 1 (boot boot)",
            "fastboot boot did not end within 60 s",
        );
        assert_eq!(of_install(&cut), Some(Letter::G));
        // a battery floor not passed: image-install 0.9.0 install.rs BATTERY_HELD, the start was not made
        let held = failed(
            "before step 1 (the battery floor)",
            "the battery is under the floor: the bootloader says 3600 mV",
        );
        assert_eq!(of_install(&held), Some(Letter::G));
        assert_eq!(of_install("step 1 (boot boot)\nthe run is done"), None);
    }
}
