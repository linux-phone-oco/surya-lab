//! The run that starts surya's Debian root from memory (procedures/first-root-from-memory.md): what is checked
//! before anything is sent, what image-install's run came to, what the root is asked and how the answers are judged,
//! and the letter the run ends on. What is reached is behind [`RootRig`], so every ending is rehearsed without a
//! phone. Nothing here flashes, erases or writes.

use crate::ending::{self, Tale};
use crate::from_memory::Reached;
use crate::petter::{last_word, Word};
use crate::proof::DECLARED;
use crate::reach::Said;
use crate::root_ending::{of_install, Letter};
use crate::speaks::{self, SetSums};

/// The part of the root that carries the health check. A root without it is a trial, and no phone is given one.
pub const HEALTH_PART: &str = "lab/health";

/// Seconds one question to the root may take on the lab machine. Short of the lease's reach, so that the lease
/// written at its start outlives it.
pub const QUESTION_S: u64 = 60;

/// Seconds the root's own part of a question waits for systemd to be up: short of [`QUESTION_S`].
const SETTLE_S: u64 = 30;

/// What device.toml says of the run.
#[derive(Debug, Clone)]
pub struct RootFacts {
    /// the sha256 of the second image; none: not packed with the released hand-over yet
    pub image_sha256: Option<String>,
    /// the sha256 of the pushed root.tar.gz
    pub root_sha256: String,
    /// `[install.lease.surya-root]`: the file, how far ahead a write reaches and how long a wait goes without one
    pub lease_path: String,
    pub reach: u64,
    pub period: u64,
    /// the name of the pushed set's folder
    pub set: String,
    /// seconds the root is held in `--stage hour`
    pub hold: u64,
    /// the port the root's sender of the kernel log listens on
    pub log_port: u16,
    /// the started image's petter falls back to the bootloader (D's line): a root that ends leaves surya in fastboot
    pub falls_back: bool,
    /// the petter takes the lease the root writes itself (its part [`RENEWER`], under D's line alone: the second
    /// image's petter refuses one so far ahead), so far ahead: the run then writes none, for a run that wrote it would
    /// prove nothing about the part
    pub own_reach: Option<u64>,
    /// `[health] gaps`: the components whose failed tests are no ill health
    pub gaps: Vec<String>,
    /// the set of the Debian kept on the storage (device.toml [own_system])
    pub kept: SetSums,
}

/// What is read of the lab machine's files before anything is sent.
pub struct Held {
    /// the second image's bytes and its ramdisk's `/init`
    pub image: Result<Vec<u8>, String>,
    pub init: Result<String, String>,
    /// the pushed root's sha256 and its `/usr/share/osfact/composition`
    pub root_sha256: Result<String, String>,
    pub composition: Result<String, String>,
    /// its `/usr/share/osfact/packages`
    pub packages: Result<String, String>,
    /// image-install's plan as it was just made, and what its dry run lists
    pub plan: Result<String, String>,
    pub dry_run: Result<String, String>,
}

/// What the run of image-install came to.
pub struct Installed {
    pub ok: bool,
    pub output: String,
    /// the kernel log as it was read over the cable
    pub kernel_log: String,
}

/// What the run reaches.
pub trait RootRig {
    fn seconds(&self) -> u64;
    fn pause(&self, seconds: u64);
    /// The lab machine's time of day, seconds since 1970: the only clock a root in memory can be given.
    fn time_of_day(&self) -> u64;
    fn say(&self, line: &str);
    fn keep(&self, name: &str, text: &str);
    fn held(&self) -> Held;
    /// The shared way from the kept Debian to fastboot, and the shared conditions (from_memory.rs).
    fn to_fastboot(&self, tale: &mut Tale) -> Result<(), ending::Ending>;
    fn conditions(&self, tale: &mut Tale) -> Result<(), ending::Ending>;
    /// `image-install run now`, the kernel log followed from the image's first answer.
    fn install(&self) -> Installed;
    fn in_fastboot(&self) -> bool;
    /// A phone in fastboot is surya: its serial is listed and its bootloader names the product (from_memory.rs).
    fn phone_is_this(&self) -> Result<(), String>;
    /// lab-tools' released restart2, only where its sha256 is the declared one.
    fn restart2(&self) -> Result<Vec<u8>, String>;
    /// A root script in the root, over ssh, ended within [`QUESTION_S`].
    fn ask(&self, script: &str) -> Result<Said, String>;
    /// `text` at the end of the run's file `name`, which grows while the run goes on.
    fn add(&self, name: &str, text: &str);
    /// The phone's lease renewed by its keeper's name (`lpoco lab keeper renew`): refused means it is no longer ours.
    fn renew_keeper(&self) -> Result<(), String>;
    /// A password login as `user` over ssh, no key offered: whether it was let in, and what ssh said.
    fn password_login(&self, user: &str) -> Result<(bool, String), String>;
    fn await_base(&self, tale: &mut Tale) -> Reached;
    /// The kept Debian's uptime in seconds, once it answers.
    fn kept_uptime(&self) -> Result<u64, String>;
    /// Nothing answers: the start from memory's own ending of that.
    fn nothing_answers(&self, tale: &Tale) -> ending::Ending;
    /// Leave surya on its kept Debian: where it is left (from_memory.rs).
    fn leave(&self, tale: &mut Tale) -> String;
    /// The logs of the run into its folder: after every ending, one that sends the phone nothing too.
    fn keep_the_logs(&self);
    /// What a sender of the kernel log that the root's own shutdown hook started has sent: empty until it answers.
    fn hook_log(&self) -> String;
    /// The kernel log as far as it has come over the cable since the image first answered.
    fn kernel_log(&self) -> String;
    /// Whether anything still answers at the root's address: a refused connection is an answer.
    fn answers(&self) -> bool;
    /// The notes of the proven root's latest hour held to its end: its folder's name and held.txt.
    fn proven_hour(&self) -> Option<(String, String)>;
    /// The cable to the started phone as it is now, with the lab machine's journal of NetworkManager since the run
    /// began; an error where there is no way to the phone over USB, or no journal.
    fn cable(&self) -> Result<crate::cable::Cable, String>;
    /// `--stage hung-...`: the test module, only where its sha256 is the declared one, and the times of its guards.
    fn hung_module(&self) -> Result<crate::root_hung::Module, String>;
    /// The kept runs of this stage's folder: what each said of a hang, and its outcome.
    fn kept_runs(&self) -> Result<Vec<crate::root_hung::KeptRun>, String>;
    /// A script on the kept Debian, run only where it is the one that answers.
    fn ask_kept(&self, script: &str) -> Result<Said, String>;
}

/// What the run has found so far.
#[derive(Debug, Default)]
pub struct RootTale {
    pub shared: Tale,
    pub found: Vec<(Letter, String)>,
    /// the root was read and left as the run says
    pub passed: bool,
    /// the root's restart2 brought surya to fastboot, where it is left
    pub by_the_word: bool,
    /// the declared root's own composition, once it is read
    pub composition: String,
    /// the sums of the declared root's composition and package list: what the system that answers must be
    pub sums: SetSums,
    /// the cable as it was when the hold began
    pub cable_at_hold: Option<crate::cable::Start>,
    /// the boot id of the root this run started, once it has been shown to be that: nothing is sent to another
    pub boot: Option<String>,
}

impl RootTale {
    pub(crate) fn end_on(&mut self, letter: Letter, why: impl Into<String>) -> String {
        let why = why.into();
        self.found.push((letter, why.clone()));
        why
    }

    pub(crate) fn shared_end(&mut self, ending: ending::Ending) -> String {
        let why = ending.why.clone();
        self.shared.found.push(ending);
        why
    }
}

/// The plan as image-install made it, and its dry run: nothing is written, the images are the declared ones and the
/// root is left up to be read.
pub fn check_plan(facts: &RootFacts, image: &str, plan: &str, dry_run: &str) -> Result<(), String> {
    let plan: toml::Value =
        toml::from_str(plan).map_err(|e| format!("the plan does not read: {e}"))?;
    let install = plan
        .get("install")
        .ok_or("the plan has no [install]: nothing is started")?;
    if install.get("slot_step").is_some() || install.get("partition_root").is_some() {
        return Err("the plan has steps that write to the phone: nothing is started".into());
    }
    // image-install leaves the default out of the plan, and its default is "stay"
    if install
        .get("after")
        .is_some_and(|a| a.as_str() != Some("stay"))
    {
        return Err(
            "the plan takes the root away before it is read (after is not \"stay\")".into(),
        );
    }
    let text = |i: &toml::Value, key: &str| i.get(key).and_then(|v| v.as_str().map(String::from));
    let sum = |name: &str| {
        install
            .get("image")
            .and_then(|i| i.as_array())
            .into_iter()
            .flatten()
            .find(|i| text(i, "name").as_deref() == Some(name))
            .and_then(|i| text(i, "sha256"))
    };
    if sum("boot").as_deref() != Some(image) {
        return Err(
            "the plan's boot image is not the declared second image: pack the root again".into(),
        );
    }
    if sum("root").as_deref() != Some(facts.root_sha256.as_str()) {
        return Err("the plan's root.tar.gz is not the declared one".into());
    }
    // every fastboot call must name the phone by the variable the plan takes its serial from
    let env = text(install, "serial_env").ok_or("the plan names no variable for the serial")?;
    let mine = format!("fastboot -s ${env} ");
    for line in dry_run.lines() {
        let writes = [
            " flash",
            " erase",
            " format",
            "set_active",
            " oem ",
            " flashing",
        ];
        if writes.iter().any(|w| line.contains(w)) && line.contains("fastboot") {
            return Err(format!(
                "the dry run lists a write: {line}: nothing is started"
            ));
        }
        // every call a line names, not its first alone: image-install names the battery's two in one line. `getvar`
        // reads; nothing else but the start and the restart is allowed
        let ours = format!("${env} ");
        let allowed = line.split("fastboot -s ").skip(1).all(|call| {
            call.strip_prefix(&ours).is_some_and(|c| {
                ["boot ", "getvar ", "reboot "]
                    .iter()
                    .any(|w| c.starts_with(w))
                    || c == "reboot"
            })
        });
        if !allowed {
            return Err(format!(
                "the dry run lists a fastboot call that is not ours: {line}"
            ));
        }
    }
    if !dry_run.contains(&format!("{mine}boot ")) {
        return Err("the dry run lists no start from memory".into());
    }
    Ok(())
}

/// The boot image image-install will start: the bytes of the file its plan names, not of one beside it. It hashes
/// what it pushes and never what it boots (install.rs, boot-from-ram), so this is the only check of those bytes.
pub fn started_image(
    plan: &str,
    read: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<Vec<u8>, String> {
    let plan: toml::Value =
        toml::from_str(plan).map_err(|e| format!("the plan does not read: {e}"))?;
    let file = plan
        .get("install")
        .and_then(|i| i.get("image"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .find(|i| i.get("name").and_then(toml::Value::as_str) == Some("boot"))
        .and_then(|i| i.get("file"))
        .and_then(toml::Value::as_str)
        .ok_or("the plan names no boot file")?;
    read(file)
}

/// The lab machine's files are the declared ones and may be given to the phone. Anything else ends the run with
/// nothing sent.
pub fn files_may_be_started(facts: &RootFacts, held: Held) -> Result<(), String> {
    let image = facts.image_sha256.as_deref().ok_or(
        "the second image is not declared by its sum: it is not packed with the released hand-over yet",
    )?;
    if crate::keep::sha256_hex(&held.image?) != image {
        return Err("the second image has not the declared sha256".into());
    }
    let init = held.init?;
    if !init.contains("/run/handover") {
        return Err(
            "the image's init has no hand-over (lab-tools, [boot] hand_over): switch_root would be refused".into(),
        );
    }
    if !init.contains("--root /mm") {
        return Err("the image's petter is not told where the root is".into());
    }
    if held.root_sha256? != facts.root_sha256 {
        return Err("root.tar.gz has not the declared sha256".into());
    }
    let composition = held.composition?;
    // the set the system that answers is held to
    held.packages?;
    let has_health = composition
        .lines()
        .any(|l| l.split_whitespace().take(2).eq(["part", HEALTH_PART]));
    if !has_health {
        return Err(format!(
            "a trial root: it has no part {HEALTH_PART}, so it carries no health check, and no phone is given it"
        ));
    }
    check_plan(facts, image, &held.plan?, &held.dry_run?)
}

/// The lease written, then `script`: one question to the root, which the lease outlives. A root that writes its own
/// lease is asked `script` alone.
pub fn leased(facts: &RootFacts, script: &str) -> String {
    if facts.own_reach.is_some() {
        return script.to_string();
    }
    let folder = facts
        .lease_path
        .rsplit_once('/')
        .map_or("/run", |(folder, _)| folder);
    format!(
        "mkdir -p {folder} && echo $(( $(cut -d. -f1 /proc/uptime) + {} )) > {}\n{script}",
        facts.reach, facts.lease_path
    )
}

/// What the root is asked (debian/first-start.md, and the run's own lines). Each answer is one line; the last says
/// the question was whole.
pub fn questions() -> String {
    let written = written_question(BLOCK_CLASS);
    format!(
        "echo \"@state=$(timeout {SETTLE_S} systemctl is-system-running --wait)\"\n\
         echo \"@failed=$(systemctl --failed --no-legend --plain | cut -d' ' -f1 | tr '\\n' ' ')\"\n\
         echo \"@dev=$(findmnt -rno SOURCE | grep '^/dev/' | tr '\\n' ' ')\"\n\
         echo \"@swaps=$(tail -n +2 /proc/swaps | wc -l)\"\n\
         echo \"@cmdline=$(cat /proc/cmdline)\"\n\
         echo \"@panic=$(cat /proc/sys/kernel/panic) $(cat /proc/sys/kernel/panic_on_rcu_stall)\"\n\
         echo \"@keys=$(ls /etc/ssh/ssh_host_*_key | wc -l)\"\n\
         echo \"@passwords=$(cut -d: -f1,2 /etc/shadow | grep -v ':[*!]' | cut -d: -f1 | tr '\\n' ' ')\"\n\
         echo \"@petter=$(dmesg | grep 'lpoco-lease-petter: .*GUARDED: ' | tail -n 1)\"\n\
         echo \"@up=$(cut -d. -f1 /proc/uptime)\"\n\
         {written}\n\
         echo @whole\n"
    )
}

/// Asked of `class`, the root's /sys/class/block: the block devices that show a sector written or discarded since the
/// kernel began (/sys/block/*/stat, fields 7 and 14), each `NAME:written/discarded`, a partition's name its label (the
/// sdX letters are not the same from one start to the next); `unread` where there is no block device to read it from.
pub(crate) fn written_question(class: &str) -> String {
    format!(
        "echo \"@written=$(cd {class} || {{ echo unread; exit; }}; n=0; for b in *; do case $b in ram*|loop*|zram*|'*') continue;; esac; n=1; w= d=; read -r _ _ _ _ _ _ w _ _ _ _ _ _ d _ < $b/stat; [ \"$w.$d\" = 0.0 ] || {{ l=$(sed -n 's/^PARTNAME=//p' $b/uevent 2>/dev/null); printf '%s ' \"${{l:-$b}}:${{w:-?}}/${{d:-?}}\"; }}; done; [ $n = 1 ] || echo unread)\""
    )
}

pub(crate) const BLOCK_CLASS: &str = "/sys/class/block";

/// What the answer to [`written_question`] says against the run: a block device written to, or no answer.
pub(crate) fn written_wrong(said: &str) -> Option<String> {
    let value = said
        .lines()
        .find_map(|l| l.trim().strip_prefix("@written="))
        .map(str::trim);
    match value {
        Some("") => None,
        is => Some(format!(
            "block devices with sectors written or discarded (name:written/discarded): {}. No further run until it is explained",
            is.unwrap_or("not said")
        )),
    }
}

/// What is not as it should be in the root's answers: nothing, one line each. None: the answers are not whole.
pub fn judge(said: &str) -> Option<Vec<String>> {
    said.lines().any(|l| l.trim() == "@whole").then(|| {
        let value = |key: &str| {
            said.lines()
                .find_map(|l| l.trim().strip_prefix(key))
                .map(str::trim)
        };
        let mut wrong = Vec::new();
        let mut expect = |key: &str, want: &str, what: &str| {
            let is = value(key);
            if is != Some(want) {
                wrong.push(format!("{what}: {}", is.unwrap_or("not said")));
            }
        };
        expect("@state=", "running", "the system's state");
        expect("@failed=", "", "failed units");
        expect("@dev=", "", "mounted from a disk");
        expect("@swaps=", "0", "swaps");
        expect("@panic=", "5 1", "kernel.panic and panic_on_rcu_stall");
        expect("@keys=", "3", "ssh host keys");
        expect("@passwords=", "", "accounts with a password");
        wrong.extend(written_wrong(said));
        if value("@cmdline=").is_none_or(|c| c.contains("mobile.model=")) {
            wrong.push(
                "the command line is not said, or names the model to the boot partition's hook"
                    .into(),
            );
        }
        match value("@petter=").and_then(last_word) {
            Some(Ok(Word::Guarded { .. })) => {}
            _ => wrong.push("the petter's last word in the root is not GUARDED".into()),
        }
        wrong
    })
}

/// The part that makes a root write the petter's lease itself (parts/up.toml).
pub const RENEWER: &str = "up";

/// Whether a root's own composition names this part.
pub(crate) fn has_part(composition: &str, part: &str) -> bool {
    composition
        .lines()
        .any(|l| l.split_whitespace().take(2).eq(["part", part]))
}

/// Under D's petter line the run writes no lease only for a root that writes its own, and the pushed root says which
/// it is.
fn renewer_as_said(facts: &RootFacts, composition: &str) -> Result<(), String> {
    let has = has_part(composition, RENEWER);
    if !facts.falls_back || has == facts.own_reach.is_some() {
        return Ok(());
    }
    Err(format!(
        "device.toml's composition and the pushed root do not agree on the part {RENEWER}: the pushed root {}",
        if has { "has it" } else { "has none" }
    ))
}

/// The files are checked before anything is sent: between `restart2` and the start nothing slow is done.
pub fn files_are_declared(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    let held = rig.held();
    let composition = held.composition.clone();
    tale.composition = composition.clone().unwrap_or_default();
    let packages = held.packages.clone();
    tale.sums = SetSums::of(&tale.composition, packages.as_deref().unwrap_or_default());
    files_may_be_started(facts, held)
        .and_then(|()| renewer_as_said(facts, &tale.composition))
        // the way out of the root: checked before anything is sent, not found out at the end
        .and_then(|()| rig.restart2().map(drop))
        .and(composition)
        .map(|composition| rig.keep(DECLARED, &declared(facts, &composition)))
        .map_err(|why| tale.end_on(Letter::G, why))
}

/// What this run was given to start, as declared.txt keeps it: the sums of the image and the root, the set, and the
/// root's own composition, the kernel's line among it (procedures/compare-starts.rs holds three runs to it).
pub fn declared(facts: &RootFacts, composition: &str) -> String {
    format!(
        "image {}\nroot {}\nset {}\n{composition}",
        facts.image_sha256.as_deref().unwrap_or("none"),
        facts.root_sha256,
        facts.set
    )
}

pub fn brought_to_fastboot(rig: &dyn RootRig, tale: &mut RootTale) -> Result<(), String> {
    rig.to_fastboot(&mut tale.shared)
        .map_err(|e| tale.shared_end(e))
}

pub fn may_be_started(rig: &dyn RootRig, tale: &mut RootTale) -> Result<(), String> {
    rig.conditions(&mut tale.shared)
        .map_err(|e| tale.shared_end(e))
}

/// image-install starts the image, pushes the root and hands over to it.
pub fn started_and_entered(
    rig: &dyn RootRig,
    _facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), String> {
    let started_at = rig.seconds();
    tale.shared.started_at = Some(started_at);
    let done = rig.install();
    rig.keep("install.txt", &done.output);
    let guard = last_word(&done.kernel_log);
    if let Some(Ok(Word::Unguarded { why })) = &guard {
        tale.end_on(Letter::C, format!("the petter: UNGUARDED: {why}"));
    }
    if done.ok {
        return if guard.is_some_and(|w| matches!(w, Ok(Word::Unguarded { .. }))) {
            Err("no lease holds the image".into())
        } else {
            Ok(())
        };
    }
    let letter = of_install(&done.output).unwrap_or(Letter::I);
    let why = format!(
        "image-install's run did not go through: {}",
        done.output.trim()
    );
    Err(tale.end_on(letter, why))
}

/// Seconds the root's clock may differ from the lab machine's once it was given it: a question's bound, and as much
/// again.
const CLOCK_SLACK_S: u64 = 2 * QUESTION_S;

/// The root in memory has no clock of its own: the phone's RTC reads 1970, systemd starts it at its build's own date,
/// and there is nowhere to keep an offset (research surya-root-from-memory; item surya-root-clock). So it is given the
/// lab machine's, before anything is read or stamped, and says it back.
pub fn set_clock(time_of_day: u64) -> String {
    set_clock_marked(time_of_day, CLOCK_MARK)
}

/// [`set_clock`] with the mark's place said.
pub fn set_clock_marked(time_of_day: u64, mark: &str) -> String {
    // the mark is what the health check reads: without it a stamp rests on the floor alone. In /run: gone at restart
    format!(
        "echo \"@clockwas=$(date -u +%s)\"\n\
         date -u -s @{time_of_day} > /dev/null && echo \"set from the lab machine at $(date -u +%FT%TZ)\" > {mark}\n\
         echo \"@clock=$(date -u +%s)\"\n"
    )
}

/// Where whoever sets the clock says that it did, and when (the health check `clock-measured` reads it).
pub const CLOCK_MARK: &str = "/run/clock-measured";

/// The lab machine's time beside the root's own, as the run keeps it, and what the root's clock was moved by.
fn clock_record(said: &str, time_of_day: u64) -> Option<String> {
    let read = |key: &str| {
        let line = said.lines().find_map(|l| l.trim().strip_prefix(key))?;
        line.trim().parse::<u64>().ok()
    };
    let (was, is) = (read("@clockwas=")?, read("@clock=")?);
    // by what the root read before and after, so a clock that did not take says it did not move
    let moved = i128::from(is) - i128::from(was);
    Some(format!(
        "the root's clock was moved by {moved} s, from {was} to {is}: the lab machine's time was {time_of_day}"
    ))
}

/// What the answer to [`set_clock`] says against the run.
fn clock_wrong(said: &str, time_of_day: u64) -> Option<String> {
    let is = said.lines().find_map(|l| l.trim().strip_prefix("@clock="));
    match is.and_then(|s| s.trim().parse::<u64>().ok()) {
        Some(is) if is.abs_diff(time_of_day) <= CLOCK_SLACK_S => None,
        _ => Some(format!(
            "the root's clock was not set to the lab machine's {time_of_day}: {}",
            is.unwrap_or("not said")
        )),
    }
}

/// Which system answers, asked before anything else is: only the root this run started is read, given the time and
/// sent anything from here on. It is known by what [`crate::speaks`] says of it, and by its boot id afterwards.
pub(crate) fn identify(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &mut RootTale,
) -> Result<(), (Letter, String)> {
    let said = rig.ask(speaks::QUESTION).map_err(|why| {
        (
            Letter::M,
            format!("Debian answered and then did not: {why}"),
        )
    })?;
    rig.keep("speaks.txt", &said.out);
    let speaking = speaks::read(&said.out).map_err(|why| {
        (
            Letter::M,
            format!("which system answers is not known: {why}"),
        )
    })?;
    let Err(not_ours) = speaking.from_memory(&tale.sums) else {
        tale.shared.notes.push(format!(
            "the system that answers is the root this run started from memory: boot id {}, its set, nothing of \
             userdata mounted",
            speaking.boot
        ));
        tale.boot = Some(speaking.boot);
        return Ok(());
    };
    match speaking.kept_base(&facts.kept) {
        Ok(()) => Err((
            Letter::M,
            format!(
                "the root this run started is gone: surya's kept Debian answers (boot id {}), and nothing more is run \
                 on it",
                speaking.boot
            ),
        )),
        Err(_) => Err((
            Letter::I,
            format!(
                "another system answers than the root this run started and than the kept Debian (boot id {}): \
                 {not_ours}",
                speaking.boot
            ),
        )),
    }
}

/// One question to the root this run started: the lease written, then `script`, and neither where another system
/// answers by now.
pub(crate) fn ask(
    rig: &dyn RootRig,
    facts: &RootFacts,
    tale: &RootTale,
    script: &str,
) -> Result<Said, String> {
    let boot = tale
        .boot
        .as_deref()
        .ok_or("no system has been shown to be the root this run started: nothing is sent to it")?;
    let said = rig.ask(&format!("{}{}", speaks::guard(boot), leased(facts, script)))?;
    if !said.ok {
        return Err(said.err.trim().to_string());
    }
    Ok(said)
}

/// The root is given the time, then asked its lines over ssh, the lease renewed before the question.
pub fn read(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    identify(rig, facts, tale).map_err(|(letter, why)| tale.end_on(letter, why))?;
    let time_of_day = rig.time_of_day();
    let asked = format!("{}{}", set_clock(time_of_day), questions());
    let said = match ask(rig, facts, tale, &asked) {
        Ok(said) => said,
        Err(why) => {
            return Err(tale.end_on(
                Letter::M,
                format!("Debian answered and then did not: {why}"),
            ))
        }
    };
    let text = format!("{}{}", said.out, said.err);
    rig.keep("root.txt", &text);
    if let Some(record) = clock_record(&said.out, time_of_day) {
        rig.keep("clock.txt", &record);
        tale.shared.notes.push(record);
    }
    match judge(&said.out) {
        None => Err(tale.end_on(
            Letter::M,
            format!(
                "the root's answers were cut off: it ended while it was asked. {}",
                said.err.trim()
            ),
        )),
        Some(mut wrong) => {
            wrong.extend(clock_wrong(&said.out, time_of_day));
            if wrong.is_empty() {
                return Ok(());
            }
            tale.end_on(Letter::N, wrong.join("\n"));
            // the run goes on: the root is restarted as after a good one
            Ok(())
        }
    }
}

/// Seconds the health check is waited for, from when the root was read: it starts only at 120 s of uptime.
pub(crate) const HEALTH_S: u64 = 360;

/// The wait between two questions, the one beat of every stage that waits under the lease: each question writes it
/// anew, after the lease's `period`. TWO WRITERS of the one file remain: a root with the part [`RENEWER`] writes it
/// every 30 s too, and under the second image its write, refused by the petter, wipes out the run's where it comes
/// before the petter's next look (2 s). The period is far short of 30 s, so no wait lets the run's writes stay in step
/// with the root's, and the petter takes one far within the reach (research surya-lease-beat). The root fix is lab-tools': the petter says its reach and `up` asks for no more.
pub(crate) fn next_beat(rig: &dyn RootRig, facts: &RootFacts) {
    rig.pause(facts.period);
}

/// The root runs the check by itself: its timer starts lpoco-health.service once, 120 s after the kernel began
/// (part health/suite). The run starts none of its own beside it, and waits for that one: a check the timer never
/// started does not end. The exit status, once the service has ended.
pub(crate) const HEALTH_STATUS: &str = "e=$(systemctl show -P ExecMainExitTimestampMonotonic lpoco-health.service); if [ \"${e:-0}\" -gt 0 ] 2>/dev/null; then echo \"@health=$(systemctl show -P ExecMainStatus lpoco-health.service)\"; else echo @health=; fi";

/// What the check left: when the timer fired, the service's own words, and the latest report, one JSON line a test.
pub(crate) const HEALTH_REPORT: &str = "systemctl show -p LastTriggerUSec lpoco-health.timer; journalctl -u lpoco-health.service -o cat --no-pager; lpoco-health latest";

/// The root's health check, run by its timer, and its report kept, judged by [`crate::health::well`].
pub fn health(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) -> Result<(), String> {
    let gone = |tale: &mut RootTale, why: String| {
        Err(tale.end_on(
            Letter::M,
            format!("the root ended under its health check: {why}"),
        ))
    };
    let began = rig.seconds();
    let status = loop {
        let said = match ask(rig, facts, tale, HEALTH_STATUS) {
            Ok(said) => said,
            Err(why) => return gone(tale, why),
        };
        let status = said
            .out
            .lines()
            .find_map(|l| l.trim().strip_prefix("@health="))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);
        if status.is_some() || rig.seconds().saturating_sub(began) >= HEALTH_S {
            break status;
        }
        next_beat(rig, facts);
    };
    let report = match ask(rig, facts, tale, HEALTH_REPORT) {
        Ok(said) => said.out,
        Err(why) => return gone(tale, why),
    };
    rig.keep("health.txt", &report);
    match status.as_deref() {
        Some(status) => {
            if let Err(why) = crate::health::well(status, &report, &facts.gaps) {
                tale.end_on(Letter::N, why);
            }
        }
        None => {
            tale.end_on(
                Letter::N,
                format!("the health check did not end within {HEALTH_S} s"),
            );
        }
    }
    Ok(())
}

/// The last word on the storage, when everything of the run has run; the way out of the root follows whatever it says.
pub(crate) fn written_last(rig: &dyn RootRig, facts: &RootFacts, tale: &mut RootTale) {
    match ask(rig, facts, tale, &written_question(BLOCK_CLASS)) {
        Ok(said) => {
            rig.keep("written.txt", &said.out);
            if let Some(why) = written_wrong(&said.out) {
                tale.end_on(Letter::N, why);
            }
        }
        Err(why) => {
            tale.end_on(
                Letter::M,
                format!("the root did not say what was written: {why}"),
            );
        }
    }
}

/// The run is back on the kept Debian: said with its boot id and the one the started root had.
pub(crate) fn back_on_the_kept(tale: &mut RootTale) {
    let line = format!(
        "back on the kept Debian: {}; the root this run started had boot id {}",
        tale.shared.saw.as_deref().unwrap_or("seen"),
        tale.boot.as_deref().unwrap_or("not read")
    );
    tale.shared.notes.push(line);
}

/// After a restart asked for at `asked_at`: the kept Debian, and brought by that restart, so its kernel began sooner
/// than `within` s after it was asked, before anything else could have ended the root.
pub(crate) fn kept_base_back(
    rig: &dyn RootRig,
    tale: &mut RootTale,
    asked_at: u64,
    within: u64,
) -> Result<(), String> {
    match rig.await_base(&mut tale.shared) {
        Reached::Kept => {
            let began = match rig.kept_uptime() {
                Ok(up) => rig.seconds().saturating_sub(up).saturating_sub(asked_at),
                Err(why) => {
                    return Err(tale.end_on(
                        Letter::I,
                        format!("the kept Debian is back and its uptime was not read, so it is not known that the restart asked for brought it: {why}"),
                    ))
                }
            };
            if began >= within {
                return Err(tale.end_on(
                    Letter::I,
                    format!(
                        "the kept Debian's kernel began {began} s after the restart was asked, not sooner than {within} s: \
                         the lease or the hard limit may have ended the root, and not the restart"
                    ),
                ));
            }
            back_on_the_kept(tale);
            tale.passed = true;
            Ok(())
        }
        Reached::Fastboot => Err(tale.end_on(
            Letter::I,
            "told to restart, the phone is at its fastboot screen, not on its kept Debian",
        )),
        Reached::Nothing => {
            let gone = rig.nothing_answers(&tale.shared);
            Err(tale.shared_end(gone))
        }
    }
}

/// The end of every run: a phone in fastboot is left there, nothing is sent to it over fastboot, and the letter is
/// said and kept.
pub fn end_of_run(rig: &dyn RootRig, tale: &mut RootTale) -> Letter {
    let first = |tale: &RootTale| {
        tale.shared
            .found
            .iter()
            .map(|e| (Letter::from(e.letter), e.why.clone()))
            .chain(tale.found.iter().cloned())
            .collect::<Vec<_>>()
    };
    if first(tale).is_empty() {
        let (letter, why) = if tale.passed && tale.by_the_word {
            (
                Letter::A,
                "the root was up as it should be and surya is in fastboot by the word",
            )
        } else if tale.passed {
            (
                Letter::A,
                "the root was up as it should be and the kept Debian is back",
            )
        } else if tale.shared.started_at.is_some() {
            (Letter::I, "the run was stopped before its end")
        } else {
            (Letter::G, "the run was stopped before anything was started")
        };
        tale.found.push((letter, why.into()));
    }
    let gone = first(tale).iter().any(|(l, _)| *l == Letter::F);
    let phone = if gone {
        "nothing more is sent to it. It is brought to fastboot by hand: hold volume down and power until the screen says FASTBOOT, on the cable".into()
    } else if tale.by_the_word {
        "at its fastboot screen, left there: brought by the word; nothing is sent to it over fastboot, and nobody has to act".into()
    } else {
        rig.leave(&mut tale.shared)
    };
    rig.keep_the_logs();
    let all = first(tale);
    let letter = all.iter().map(|(l, _)| *l).min().unwrap_or(Letter::I);
    let mut told = tale.shared.notes.clone();
    told.extend(all.into_iter().map(|(_, why)| why));
    told.push(format!("The phone: {phone}"));
    let c = letter.letter();
    let text = format!(
        "{}\nOUTCOME ({c}): {}\nNEXT ({c}): {}",
        told.join("\n"),
        letter.words(),
        letter.next()
    );
    rig.keep("outcome.txt", &text);
    rig.say(&text);
    letter
}

#[cfg(test)]
#[path = "root_start_tests.rs"]
mod tests;
