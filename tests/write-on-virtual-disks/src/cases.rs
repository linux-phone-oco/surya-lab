//! The cases, each with what must be seen, as data in one place. The judging of each is `judge`; how its disk, its
//! declaration and its set are made to differ is `disk` and `tool`.

use crate::states::Moment;

/// How the virtual disk differs from the phone's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskAs {
    AsThePhone,
    /// `userdata` is 1 MiB smaller than declared
    UserdataShort,
    /// no partition is named `userdata`
    UserdataAbsent,
    /// a second partition named `userdata`, on the other LUN
    UserdataTwice,
    /// the disk answers one write inside `userdata` with an error
    UserdataRefusesAWrite,
    /// `boot`'s first block never takes a write: what a cut inside the one write of the clearing may leave
    BootRefusesItsFirstBlock,
    /// the same for `userdata`, which holds a whole root of ours already (a second install)
    UserdataRootRefusesItsFirstBlock,
    /// `userdata` holds a whole root of ours already
    UserdataHoldsOurRoot,
}

impl DiskAs {
    /// Whether what `userdata` holds before anything is a whole root of ours.
    pub fn userdata_holds_a_root(self) -> bool {
        matches!(
            self,
            DiskAs::UserdataRootRefusesItsFirstBlock | DiskAs::UserdataHoldsOurRoot
        )
    }
}

/// What the harness does beside watching.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meddle {
    Nothing,
    /// flip a byte of `boot`'s body once its new first block is there: a disk that reads back something else
    FlipsBootAfterItsHeader,
    /// the same flip, and the machine killed the moment `boot`'s first block is zeroed again
    FlipsBootThenCutsAtTheZeroing,
    /// the machine killed once the last run's partition has its first block zeroed and the next one not yet
    CutsBetweenTheClearings,
    /// the answer to the first look at how many bytes arrived comes this many seconds late
    CountAnswerLate(u64),
    /// the first write of the lease never reaches the writer
    FirstLeaseWriteLost,
    /// the writer's `dd` does not take `iflag=fullblock`
    DdLacksFullblock,
}

/// How what the tool is given differs from the right one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanAs {
    Right,
    /// `userdata` declared by its node, as `/dev/sda2`
    NodeName,
    /// `userdata`'s image declared for a partition that is not on the allow-list
    NotAllowed,
    /// a third partition declared beside the two, not on the allow-list
    ThirdPartition,
    /// a way back file is declared and is not there
    NoWayBack,
    /// the set gives the writer's own image as `boot`
    WriterAsBoot,
    /// the set's root filesystem has another label
    OtherLabel,
    /// the set's `boot` is an empty file
    EmptyBoot,
    /// the set's `boot` does not begin as an Android boot image
    NotAndroidBoot,
}

/// Which partitions are asked for, in order, one run of the tool each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runs {
    /// no tool runs
    Nothing,
    Boot,
    BootThenUserdata,
    /// `userdata` on a disk whose `boot` was not written
    UserdataAlone,
    /// the third partition by its name
    Third,
}

impl Runs {
    pub fn partitions(self) -> &'static [&'static str] {
        match self {
            Runs::Nothing => &[],
            Runs::Boot => &["boot"],
            Runs::BootThenUserdata => &["boot", "userdata"],
            Runs::UserdataAlone => &["userdata"],
            Runs::Third => &["dtbo"],
        }
    }
}

/// What is expected of the last run; those before it must succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// the machine is killed at the moment (moment 0: no tool runs; 2: after the run that wrote `boot`; 5: after
    /// the tool said it wrote all)
    At(Moment),
    /// the tool refuses and nothing is written by that run
    Refused,
    /// a write fails: the tool says so, and no half image passes for whole
    WriteFails,
    /// the cable is pulled while `userdata` is written: the writer restarts itself at the lease's lapse
    LeaseLapses,
    /// the machine stands still at the moment for longer than the tool waits, then goes on: the answers come late
    LateAnswer(Moment),
    /// a fault: the tool ends with a failure, and no partition is left with a good header or our label over
    /// anything but a whole image
    WholeOrNone,
    /// a slow answer is no fault: the write is made and the tool says so
    Written,
}

#[derive(Debug)]
pub struct Case {
    pub name: &'static str,
    pub disk: DiskAs,
    pub plan: PlanAs,
    pub runs: Runs,
    pub expect: Expect,
    pub meddle: Meddle,
    /// where the tool must refuse: words its refusal holds, so that a refusal for another reason is not taken for
    /// this one (compared without case)
    pub refusal: &'static str,
    pub must_see: &'static str,
    /// what this virtual machine cannot show of the case
    pub not_shown: &'static str,
}

impl Case {
    pub fn needs_the_tool(&self) -> bool {
        self.runs != Runs::Nothing
    }

    /// Whether D is started on the disk afterwards. A refusal leaves the disk as it was: moment 0 has seen it.
    pub fn starts_d(&self) -> bool {
        self.expect != Expect::Refused
    }
}

/// The cases after which the writer is also asked the day's own questions (procedures/write-day.rs): a cut read-back,
/// a cut before the write was said done, a finished write, a read-back that differs.
pub const DAY_CASES: &[&str] = &[
    "moment-3",
    "moment-4",
    DAY_NEIGHBOUR,
    "read-back-mismatch-boot",
];
/// The day case in which a neighbour's byte is then changed, to be named.
pub const DAY_NEIGHBOUR: &str = "moment-5";

const BOOTLOADER: &str =
    "D is a start from memory: what the bootloader does with what `boot` holds is not shown";
const REFUSED: &str = "the tool ends with a failure; that run writes and discards no sector; both partitions and every other byte as before it";
const ITSELF: &str = "nothing of the refusal itself";

const fn refused(
    name: &'static str,
    disk: DiskAs,
    plan: PlanAs,
    runs: Runs,
    refusal: &'static str,
    not_shown: &'static str,
) -> Case {
    Case {
        name,
        disk,
        plan,
        runs,
        expect: Expect::Refused,
        meddle: Meddle::Nothing,
        refusal,
        must_see: REFUSED,
        not_shown,
    }
}

const fn on_the_phones_disk(
    name: &'static str,
    runs: Runs,
    expect: Expect,
    must_see: &'static str,
    not_shown: &'static str,
) -> Case {
    Case {
        name,
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs,
        expect,
        meddle: Meddle::Nothing,
        refusal: "",
        must_see,
        not_shown,
    }
}

const fn cut(
    name: &'static str,
    at: Moment,
    runs: Runs,
    must_see: &'static str,
    not_shown: &'static str,
) -> Case {
    on_the_phones_disk(name, runs, Expect::At(at), must_see, not_shown)
}

const fn count_late(name: &'static str, seconds: u64) -> Case {
    Case {
        name,
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::Written,
        meddle: Meddle::CountAnswerLate(seconds),
        refusal: "",
        must_see: "the answer to the look at how many bytes arrived comes late, the send being whole: the tool writes `boot` and says so",
        not_shown: "a phone that is slow: here a relay holds that one answer back",
    }
}

pub const CASES: &[Case] = &[
    cut(
        "moment-0",
        Moment::M0,
        Runs::Nothing,
        "D on the untouched disk says no-root (no ext filesystem), writes nothing and restarts by the word; every byte as before",
        "the old system itself: userdata holds a made-up content with the old image's first 2 KiB",
    ),
    cut(
        "moment-1",
        Moment::M1,
        Runs::Boot,
        "cut while `boot` is written: `boot` has no good header (or still the old image whole), `userdata` as before; D says no-root",
        BOOTLOADER,
    ),
    cut(
        "moment-2",
        Moment::M2,
        Runs::Boot,
        "cut once the run of `boot` has ended well: `boot` whole, `userdata` as before; D says no-root and restarts by the word",
        BOOTLOADER,
    ),
    cut(
        "moment-3",
        Moment::M3,
        Runs::BootThenUserdata,
        "cut while `userdata` is cleared or written: no label on it, `boot` whole; D says no-root and restarts by the word",
        "a UFS that loses its write cache at a power cut: a killed virtual machine keeps what it was given",
    ),
    cut(
        "moment-4",
        Moment::M4,
        Runs::BootThenUserdata,
        "cut once `userdata` is written and before the tool said so: the root is whole; D says root",
        "D entering the root and the petter's end when it does not come up: today's D only says what it finds",
    ),
    cut(
        "moment-5",
        Moment::M5,
        Runs::BootThenUserdata,
        "both written and read back equal; `userdata` discarded whole first; blkid says ext4 `debian` and nothing else; the read-back read from the disk, past the page cache; no byte outside the two changed; D says root",
        "D entering the root; UFS itself: the disk is USB (UAS) with 4096-byte sectors",
    ),
    refused(
        "node-name",
        DiskAs::AsThePhone,
        PlanAs::NodeName,
        Runs::Boot,
        "never by a path",
        "the sdX letters moving between starts",
    ),
    refused(
        "name-not-allowed",
        DiskAs::AsThePhone,
        PlanAs::NotAllowed,
        Runs::Boot,
        "is not on the list `allow`",
        ITSELF,
    ),
    refused(
        "third-partition",
        DiskAs::AsThePhone,
        PlanAs::ThirdPartition,
        Runs::Third,
        "is not on the list `allow`",
        ITSELF,
    ),
    refused(
        "userdata-before-boot",
        DiskAs::AsThePhone,
        PlanAs::Right,
        Runs::UserdataAlone,
        "does not hold the plan's image",
        ITSELF,
    ),
    refused(
        "wrong-size",
        DiskAs::UserdataShort,
        PlanAs::Right,
        Runs::BootThenUserdata,
        "the plan says",
        "a phone whose table differs in another way than one partition's size",
    ),
    refused(
        "no-label",
        DiskAs::UserdataAbsent,
        PlanAs::Right,
        Runs::BootThenUserdata,
        "no partition is named",
        ITSELF,
    ),
    refused(
        "two-of-one-name",
        DiskAs::UserdataTwice,
        PlanAs::Right,
        Runs::BootThenUserdata,
        "partitions are named",
        ITSELF,
    ),
    refused(
        "no-way-back",
        DiskAs::AsThePhone,
        PlanAs::NoWayBack,
        Runs::Boot,
        "the way back's file",
        "that the way back's files do bring the phone back (item surya-way-back-rehearsed)",
    ),
    refused(
        "writer-as-boot",
        DiskAs::AsThePhone,
        PlanAs::WriterAsBoot,
        Runs::Boot,
        "the writer's own image",
        ITSELF,
    ),
    refused(
        "other-label",
        DiskAs::AsThePhone,
        PlanAs::OtherLabel,
        Runs::Boot,
        "labelled",
        ITSELF,
    ),
    refused(
        "empty-boot",
        DiskAs::AsThePhone,
        PlanAs::EmptyBoot,
        Runs::Boot,
        "4 kib or less",
        ITSELF,
    ),
    refused(
        "not-android-boot",
        DiskAs::AsThePhone,
        PlanAs::NotAndroidBoot,
        Runs::Boot,
        "not an android boot image",
        ITSELF,
    ),
    Case {
        name: "dd-without-fullblock",
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::Refused,
        meddle: Meddle::DdLacksFullblock,
        refusal: "no dd with iflag=fullblock",
        must_see: "the writer's dd does not take `iflag=fullblock`: the tool says so before it clears anything, and nothing is written",
        not_shown: "another dd itself: the flag is renamed in the line on its way, which busybox refuses as it would an unknown one",
    },
    Case {
        name: "first-lease-write-lost",
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::Written,
        meddle: Meddle::FirstLeaseWriteLost,
        refusal: "",
        must_see: "the first write of the lease never reaches the writer: the run waits for the next one, writes `boot` and says so",
        not_shown: "a cable that drops bytes: here the whole line is left out",
    },
    Case {
        name: "write-refused-by-the-disk",
        disk: DiskAs::UserdataRefusesAWrite,
        plan: PlanAs::Right,
        runs: Runs::BootThenUserdata,
        expect: Expect::WriteFails,
        must_see: "the tool ends with a failure and never says nothing was written; `boot` whole; no label on `userdata`; D says no-root",
        not_shown: "how UFS fails a write; a short write that reports success is caught only by the read-back",
        meddle: Meddle::Nothing,
        refusal: "",
    },
    on_the_phones_disk(
        "lease-lapses",
        Runs::BootThenUserdata,
        Expect::LeaseLapses,
        "the cable pulled while `userdata` is written: the writer restarts itself at the lapse, the tool ends with a failure, no label on `userdata`, `boot` whole; D says no-root",
        "the real watchdog (a serial port stands in) and the real USB link; the write is slowed so that it outlasts the lapse",
    ),
    on_the_phones_disk(
        "late-answer-boot",
        Runs::Boot,
        Expect::LateAnswer(Moment::M1),
        "the machine stands still while `boot` is written, longer than the tool waits: the tool ends with a failure and never says nothing was written; no half image with a good header",
        "a phone that is slow and never stops: here the whole machine stands still",
    ),
    on_the_phones_disk(
        "late-answer-userdata",
        Runs::BootThenUserdata,
        Expect::LateAnswer(Moment::M3),
        "the same while `userdata` is written: a failure, never `nothing was written`; `boot` whole, no label on a half root",
        "a phone that is slow and never stops: here the whole machine stands still",
    ),
    Case {
        name: "cut-inside-clearing-boot",
        disk: DiskAs::BootRefusesItsFirstBlock,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::WholeOrNone,
        meddle: Meddle::Nothing,
        refusal: "",
        must_see: "`boot`'s first block never takes the clearing, the rest does: the tool ends with a failure and no good header lies over anything but a whole image",
        not_shown: "a power cut itself: the block that does not arrive is one the disk refuses",
    },
    Case {
        name: "cut-inside-clearing-userdata",
        disk: DiskAs::UserdataRootRefusesItsFirstBlock,
        plan: PlanAs::Right,
        runs: Runs::BootThenUserdata,
        expect: Expect::WholeOrNone,
        meddle: Meddle::Nothing,
        refusal: "",
        must_see: "a second install: `userdata`'s first block never takes the clearing, the rest does: the tool ends with a failure, our label stands over no broken root, and D says no-root",
        not_shown: "a power cut itself: the block that does not arrive is one the disk refuses",
    },
    Case {
        name: "read-back-mismatch-boot",
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::WholeOrNone,
        meddle: Meddle::FlipsBootAfterItsHeader,
        refusal: "",
        must_see: "a byte of `boot` reads back other than it was written: the tool ends with a failure and leaves no good header over it",
        not_shown: "how a UFS would flip it: the byte is changed in the disk's file",
    },
    count_late("count-answer-late-5s", 5),
    count_late("count-answer-late-15s", 15),
    count_late("count-answer-late-60s", 60),
    count_late("count-answer-late-14s", 14),
    count_late("count-answer-late-20s", 20),
    Case {
        name: "cut-after-block-0-boot",
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::WholeOrNone,
        meddle: Meddle::CutsBetweenTheClearings,
        refusal: "",
        must_see: "cut once `boot`'s first block is zeroed and the rest of its first MiB is not: no good header; D says no-root",
        not_shown: BOOTLOADER,
    },
    Case {
        name: "cut-after-block-0-userdata",
        disk: DiskAs::UserdataHoldsOurRoot,
        plan: PlanAs::Right,
        runs: Runs::BootThenUserdata,
        expect: Expect::WholeOrNone,
        meddle: Meddle::CutsBetweenTheClearings,
        refusal: "",
        must_see: "a second install cut once `userdata`'s first block is zeroed and the rest not: no label over the old root's remains; D says no-root",
        not_shown: "a power cut that loses a write the disk had taken",
    },
    Case {
        name: "cut-while-block-0-is-cleared-again",
        disk: DiskAs::AsThePhone,
        plan: PlanAs::Right,
        runs: Runs::Boot,
        expect: Expect::WholeOrNone,
        meddle: Meddle::FlipsBootThenCutsAtTheZeroing,
        refusal: "",
        must_see: "`boot` reads back other than written and the machine is cut as its first block is zeroed again: no good header over it",
        not_shown: "a cut before the zeroing reaches the disk leaves the new header over the wrong byte: the header has to be there to be read back",
    },
];
