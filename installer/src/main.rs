// Transformers Armada PC version - setup (tfa-setup.exe).
//
// A window over the repository's setup.ps1: the player picks their disc image and a folder, and
// watches the steps. The work itself is the scripts' (one source of truth with the command line):
// this program fetches the repository with Git, then runs setup.ps1 and turns its "==>" lines into
// the steps below. Nothing from the discs leaves the player's PC.
//
// Opened on a folder that has the game already, it shows the installed version and checks the
// repository for a newer one (git, hidden, never asking for a sign-in: TODO 104); "Update" runs
// update.ps1 (pull, rebuild what changed; Mods\, the mods' choices and settings.ini are kept). The game's
// own "Update now" (F1, About) starts this program as `--update --play --wait-pid <the game>` when it
// is in the install folder (a successful setup puts a copy of itself there).
//
// The repository: the game's public one by default; a build made with TFA_REPO_URL set (the
// environment, at `cargo build`) or a run with --repo <url> uses another. TFA_MODS=1 at build time
// (or --mods) adds the mods' parts: the prototype disc and the Mods step (a repository that holds
// the game's folder as its port\ and builds mods on top: setup.ps1 there takes -PrototypeIso).
// The install is <folder>\<the repository's name>, a clone of it.
#![windows_subsystem = "windows"]

#[cfg(windows)]
mod winapi;
// (Linux: the same functions from /proc, sysfs and the desktop's programs, and the build container, the shortcuts and
// Steam - linux.rs; under winapi's name, so the rest of this file is the same on both)
#[cfg(not(windows))]
#[path = "linux.rs"]
mod winapi;
mod launcher;
#[cfg(windows)]
mod frame_watch;
mod plan; // (TODO 439: the plan before anything runs, the clean-up after)
mod compact; // (TODO 451: the game's own update in a small window in the F1 menu's look)
#[cfg(not(windows))]
use winapi::{desktop_shortcut_once, start_hd_maker};

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const REPO_URL: &str = match option_env!("TFA_REPO_URL") {
    Some(url) => url,
    None => "https://github.com/kayliox/transformers-armada-recomp",
};
const MODS: bool = option_env!("TFA_MODS").is_some();
const USA_ISO_SIZE: u64 = 2_900_951_040; // Transformers (USA), SLUS-20668
const PAL_ISO_SIZE: u64 = 4_546_691_072; // Transformers (Europe), SLES-52388: experimental, maintained by a contributor
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// This program's copy in the install folder, and the update script's name in the checkout.
#[cfg(windows)]
const SETUP_EXE: &str = "tfa-setup.exe";
#[cfg(not(windows))]
const SETUP_EXE: &str = "tfa-setup";
#[cfg(windows)]
const UPDATE_SCRIPT: &str = "update.ps1";
#[cfg(not(windows))]
const UPDATE_SCRIPT: &str = "update.sh";
/// What the last screen says starts the game.
#[cfg(windows)]
const PLAY_WITH: &str = "Start the game with Play.bat in the install folder";
#[cfg(not(windows))]
const PLAY_WITH: &str = "Start the game from Steam or the app menu, or with \"Transformers Armada\" in the install folder";

const ACCENT: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x24);
const GOOD: Color32 = Color32::from_rgb(0x4C, 0xC3, 0x6A);
const BAD: Color32 = Color32::from_rgb(0xE5, 0x48, 0x48);
const DIM: Color32 = Color32::from_rgb(0x8A, 0x8F, 0x98);
const WARN: Color32 = Color32::from_rgb(240, 180, 0); // (an update that rebuilds most of the game, said up front: TODO 425)

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Pending,
    Active,
    Done,
    Skipped,
    Failed,
}

struct Step {
    title: &'static str,
    detail: String,
    status: Status,
    started: Option<Instant>,
    seconds: u64,
}

enum Msg {
    Step(usize),               // this step starts (the ones before it are done)
    Detail(usize, String),     // a line of what a step is doing
    Progress(f32),             // overall, 0..1
    Finished(Result<(), String>),
    Kept(String), // the player's own changes were committed to this branch before the update
    Forecast(String), // (TODO 425) update.ps1's "This update rebuilds ...": how much the update rebuilds
}

#[derive(PartialEq)]
enum Phase {
    Form,
    Installed, // the game is there: its version, the update check
    Running,
    Done(bool),
}

/// The update check's answer (check_updates).
#[derive(Clone, Default)]
struct Check {
    done: bool,
    available: bool,
    current: String,      // the version built, short
    current_name: String, // its number from the VERSION file ("0.1.3"), "" for a build from before the file
    date: String,
    latest: String,
    latest_name: String,
    count: usize,
    changes: Vec<String>, // "hash  subject", newest first
    forecast: String,     // (TODO 425) how much the update rebuilds on this PC, in plain words ("" not known)
    error: String,
}

struct App {
    repo_url: String, // the repository the install is a clone of
    mods: bool,       // the mods' parts shown (the prototype disc, the Mods step)
    retail: String,
    prototype: String,
    folder: String,
    hd: bool,
    hd_quality: HdQuality,  // (TODO 219, PR #20) HD textures preset: Fast / Balanced / Best
    hd_saved: Option<HdQuality>, // the preset hd_options.json says (None: none saved)
    hd_set_gb: Option<f32>,      // the install's HD set (hd_textures\upscaled) now, GB (None: no set)
    hd_note: String,             // the update screen's line after Apply
    hd_while_playing: bool, // keep making them while the game runs
    hd_gentle: bool,        // (TODO 310) "Go easy on my PC": the build on half the processor threads at a lower priority, the HD textures with rests
    gpu: Option<(String, u64)>, // the graphics card the suggestion is for (name, video memory)
    low_end: bool,              // built-in or low-end graphics: no HD textures made (detect_gpu)
    hd_playable: bool,      // the HD step has got to the upscale: the game can be played meanwhile
    phase: Phase,
    steps: Vec<Step>,
    progress: f32,
    error: String,
    rx: Option<Receiver<Msg>>,
    child: Arc<Mutex<Option<Arc<winapi::ProcessTree>>>>, // the running step's process tree (Cancel ends it)
    cancelled: Arc<std::sync::atomic::AtomicBool>, // (Cancel was pressed: no other way to install Git is tried after it)
    update: bool,  // the job updates an installed copy (update.ps1) instead of setting up
    play: bool,    // the game asked for the update (its own "Update now"): it is started again afterwards
    start_game: bool,    // (TODO 426) "Start the game when the update is done" (states\update_options.json, remembered)
    choice_note: String, // why that choice could not be saved ("" saved)
    play_started: bool,  // the update ended with the game being started (the window says so and closes)
    forecast: String,    // (TODO 425) the running update's "This update rebuilds ..." line ("" none yet)
    wait_pid: u32, // the game that asked for the update: the update waits for it to close
    kept: String,  // the branch the player's own changes were kept on ("" none)
    check: Check,
    check_rx: Option<Receiver<Check>>,
    done_at: Option<Instant>,
    // Tests (--shot <file.bmp> [--offscreen]): the window's own picture once it has settled (the
    // update check answered, or the update done), then the program closes.
    shot: Option<String>,
    shot_state: Arc<Mutex<u8>>, // 0 waiting, 1 asked, 2 written
    settled_at: Option<Instant>,
    #[cfg(not(windows))]
    tools_note: String, // (Linux: where the build tools come from - the form's last line)
    // (TODO 439) What is installed (the plan's "already installed"), found on a thread of its own; and the build's
    // leftovers after a setup (tools\clean_build.ps1 -Report), the clean-up running, and what it said.
    found: plan::Found,
    found_rx: Option<Receiver<plan::Found>>,
    leftovers: Option<plan::Leftovers>,
    leftovers_rx: Option<Receiver<Option<plan::Leftovers>>>,
    clean_rx: Option<Receiver<Result<String, String>>>,
    clean_note: String,
    compact: compact::Compact, // (TODO 451) --compact: the game's update in the small window (its notes, its placing)
}

const STEP_TOOLS: usize = 0;
const STEP_DOWNLOAD: usize = 1;
const STEP_GAME: usize = 2;
const STEP_HD: usize = 3;
const STEP_MODS: usize = 4;

impl App {
    fn new() -> Self {
        #[cfg(windows)]
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into());
        #[cfg(not(windows))]
        let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
        Self {
            repo_url: REPO_URL.to_string(),
            mods: MODS,
            retail: String::new(),
            prototype: String::new(),
            #[cfg(windows)]
            folder: format!("{home}\\Games\\TFA"), // (short: Windows' path limit, see exec)
            #[cfg(not(windows))]
            folder: format!("{home}/Games/TFA"), // (the same place as on Windows)
            #[cfg(not(windows))]
            tools_note: winapi::tools_note(),
            hd: true,
            hd_quality: HdQuality::Balanced,
            hd_saved: None,
            hd_set_gb: None,
            hd_note: String::new(),
            hd_while_playing: false,
            hd_gentle: false,
            gpu: None,
            low_end: false,
            hd_playable: false,
            phase: Phase::Form,
            steps: make_steps(MODS),
            progress: 0.0,
            error: String::new(),
            rx: None,
            child: Arc::new(Mutex::new(None)),
            cancelled: Arc::default(),
            update: false,
            play: false,
            start_game: true,
            choice_note: String::new(),
            play_started: false,
            forecast: String::new(),
            wait_pid: 0,
            kept: String::new(),
            check: Check::default(),
            check_rx: None,
            done_at: None,
            shot: None,
            shot_state: Arc::new(Mutex::new(0)),
            settled_at: None,
            found: plan::Found::default(),
            found_rx: None,
            leftovers: None,
            leftovers_rx: None,
            clean_rx: None,
            clean_note: String::new(),
            compact: compact::Compact::default(),
        }
    }

    /// (TODO 439) What is installed, for the plan: found on a thread (vswhere, a python started).
    fn start_detect(&mut self) {
        let (tx, rx) = channel();
        self.found_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(plan::detect());
        });
    }

    /// (TODO 439) The build's leftovers now (tools\clean_build.ps1 -Report), on a thread.
    fn start_leftovers(&mut self) {
        let (tx, rx) = channel();
        self.leftovers_rx = Some(rx);
        let game = game_folder(&self.repo());
        std::thread::spawn(move || {
            let _ = tx.send(plan::report(&game));
        });
    }

    /// The graphics card found, and the preset suggested for it (suggest_quality).
    fn detect_gpu(&mut self) {
        let cards = winapi::graphics_cards();
        let best = cards.into_iter().filter(|(n, _)| !n.to_ascii_lowercase().contains("basic")).max_by_key(|(_, v)| *v);
        if let Some((name, vram)) = best {
            self.hd_quality = suggest_quality(&name, vram);
            // (User decision 2026-11-11) Built-in or low-end graphics (no card with 3.5 GB of its own video memory; the
            // GTX 1650's 4 GB and up are not): no HD textures are made on it - make_hd_textures.ps1 refuses too.
            self.low_end = vram < 3584 * 1024 * 1024 || std::env::var("TFA_LOW_END").is_ok_and(|v| v == "1"); // (TFA_LOW_END=1: tests)
            if self.low_end {
                self.hd = false;
            }
            self.gpu = Some((name, vram));
        }
    }

    /// The HD choices an install made before (hd_textures\hd_options.json), shown again in the form.
    fn load_hd_options(&mut self) {
        let hd = game_folder(&self.repo()).join("hd_textures");
        self.hd_saved = None;
        if let Ok(text) = std::fs::read_to_string(hd.join("hd_options.json")) {
            let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            if let Some(q) = HdQuality::ALL.into_iter().find(|q| t.contains(&format!("\"quality\":\"{}\"", q.arg()))) {
                self.hd_quality = q;
                self.hd_saved = Some(q);
            }
            self.hd_while_playing = t.contains("\"while_playing\":true");
            self.hd_gentle = t.contains("\"gentle\":true");
        }
        // (the update screen: the set's size now, beside what each preset makes)
        self.hd_set_gb = dir_size(&hd.join("upscaled")).map(|b| b as f32 / (1u64 << 30) as f32);
    }

    /// (PR #20) The preset chosen on the update screen, saved for the HD step (hd_options.json, as setup.ps1 writes it).
    fn save_hd_quality(&mut self) -> Result<(), String> {
        let hd = game_folder(&self.repo()).join("hd_textures");
        let text = format!("{{\n    \"quality\":  \"{}\",\n    \"while_playing\":  {},\n    \"gentle\":  {}\n}}",
                           self.hd_quality.arg(), self.hd_while_playing, self.hd_gentle);
        std::fs::write(hd.join("hd_options.json"), text).map_err(|e| format!("could not save the HD texture preset: {e}"))?;
        self.hd_saved = Some(self.hd_quality);
        Ok(())
    }

    fn repo(&self) -> PathBuf {
        checkout_in(Path::new(&self.folder), &self.repo_url)
    }

    /// --repo / --mods after new(): the steps follow.
    fn set_flavour(&mut self, repo_url: Option<String>, mods: bool) {
        if let Some(url) = repo_url {
            self.repo_url = url;
        }
        self.mods = self.mods || mods;
        self.steps = make_steps(self.mods);
    }

    fn installed(&self) -> bool {
        self.repo().join(".git").exists() && self.repo().join("update.ps1").exists()
    }

    /// The update check, on a thread of its own.
    fn start_check(&mut self) {
        let (tx, rx) = channel();
        self.check_rx = Some(rx);
        self.check = Check::default();
        let repo = self.repo();
        std::thread::spawn(move || {
            let _ = tx.send(check_updates(&repo));
        });
    }

    fn start_update(&mut self) {
        self.update = true;
        self.update_step_texts();
        self.start();
    }

    /// The steps' texts for an update.
    fn update_step_texts(&mut self) {
        for (i, s) in self.steps.iter_mut().enumerate() {
            s.status = Status::Pending;
            s.detail = match i {
                STEP_TOOLS => "already there".into(),
                STEP_DOWNLOAD => "the new changes, from GitHub".into(),
                STEP_GAME => "rebuilt when the changes need it".into(),
                STEP_HD => "updated when the changes need it".into(),
                _ => "rebuilt when the changes need it (your on / off choices are kept)".into(),
            };
        }
        self.steps[STEP_TOOLS].status = Status::Done;
    }

    fn start(&mut self) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.phase = Phase::Running;
        self.cancelled = Arc::default();
        self.kept.clear();
        self.forecast.clear();
        self.progress = 0.0;
        self.hd_playable = false;
        if !self.hd && !self.update {
            self.steps[STEP_HD].status = Status::Skipped;
            self.steps[STEP_HD].detail = "skipped: the game shows its original textures".into();
        }
        if self.mods && self.prototype.is_empty() && !self.update {
            self.steps[STEP_MODS].detail = "without the prototype disc: no jet bike".into();
        }
        let job = Job {
            repo_url: self.repo_url.clone(),
            mods: self.mods,
            retail: self.retail.clone(),
            prototype: self.prototype.clone(),
            folder: PathBuf::from(&self.folder),
            hd: self.hd,
            hd_quality: self.hd_quality,
            hd_while_playing: self.hd_while_playing,
            hd_gentle: self.hd_gentle,
            child: self.child.clone(),
            cancelled: self.cancelled.clone(),
            update: self.update,
            // (TODO 426, the user 2026-11-18: option 1) the update script starts the game when it ends only when the game
            // asked for the update (its own "Update now"); there the script reads the choice again at its end, so
            // unticking it while the update runs counts. The setup's own Update button never starts the game (as before).
            play: self.play,
            wait_pid: self.wait_pid,
            source_ref: None,
            managed: false,
        };
        std::thread::spawn(move || {
            let result = job.run(&tx);
            let _ = tx.send(Msg::Finished(result));
        });
    }

    /// (TODO 289) A step the setup before this one left running (its window died - a graphics driver reset): followed
    /// to its end in this window instead of a second update or install started beside it.
    fn follow_left_step(&mut self, left: LeftStep) {
        self.update = left.update;
        self.play = left.play;
        for s in self.steps.iter_mut() {
            s.status = Status::Pending;
        }
        if self.update {
            self.update_step_texts();
        }
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.phase = Phase::Running;
        self.progress = 0.0;
        let folder = PathBuf::from(&self.folder);
        let repo = self.repo();
        let (update, managed) = (self.update, false);
        let first = if update { STEP_DOWNLOAD } else { STEP_TOOLS };
        let _ = tx.send(Msg::Step(first));
        let _ = tx.send(Msg::Detail(first, "the setup closed while this was running: it went on by itself, followed here".into()));
        std::thread::spawn(move || {
            let (pid, started) = (left.pid, left.started);
            let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let code = Arc::new(Mutex::new(None::<i32>));
            let waiter = {
                let (done, code) = (done.clone(), code.clone());
                std::thread::spawn(move || {
                    *code.lock().unwrap() = wait_for_left_step(pid, started);
                    done.store(true, std::sync::atomic::Ordering::SeqCst);
                })
            };
            // (from a little before the log's end: the last lines shown at once)
            let len = std::fs::metadata(&left.log).map(|m| m.len()).unwrap_or(0);
            let tail = Arc::new(Mutex::new(Vec::<String>::new()));
            follow_log(&left.log, len.saturating_sub(4096), first, &tx, &tail, &|| done.load(std::sync::atomic::Ordering::SeqCst));
            let _ = waiter.join();
            LeftStep::clear(&folder);
            let result = match *code.lock().unwrap() {
                Some(0) => {
                    copy_self(&folder);
                    if !update && !managed {
                        remember_folder(&folder);
                    }
                    let _ = std::fs::remove_file(folder.join(UNFINISHED_MARK));
                    desktop_shortcut_once(&folder, &repo);
                    Ok(())
                }
                _ => Err(format!("{}\n\nThe full log: {}", tail.lock().unwrap().join("\n"), left.log.display())),
            };
            let _ = tx.send(Msg::Finished(result));
        });
    }

    fn cancel(&mut self) {
        self.cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
        let tree = self.child.lock().unwrap().clone();
        if let Some(tree) = tree {
            tree.terminate();
        }
    }

    fn poll(&mut self) {
        if let Some(rx) = &self.check_rx {
            if let Ok(c) = rx.try_recv() {
                self.check = c;
                self.check_rx = None;
            }
        }
        if let Some(rx) = &self.found_rx {
            if let Ok(f) = rx.try_recv() {
                self.found = f;
                self.found_rx = None;
            }
        }
        if let Some(rx) = &self.leftovers_rx {
            if let Ok(l) = rx.try_recv() {
                self.leftovers = l;
                self.leftovers_rx = None;
            }
        }
        if let Some(rx) = &self.clean_rx {
            if let Ok(r) = rx.try_recv() {
                self.clean_note = match r {
                    Ok(t) => t,
                    Err(e) => format!("The clean-up stopped: {e}"),
                };
                self.clean_rx = None;
                self.start_leftovers();
            }
        }
        let mut want_leftovers = false;
        let mut want_notes = false;
        let Some(rx) = &self.rx else { return };
        while let Ok(msg) = rx.try_recv() {
            match msg {
                Msg::Step(i) if i < self.steps.len() => {
                    // (the tools step comes back after the download: setup.ps1 checks them again)
                    for (j, s) in self.steps.iter_mut().enumerate() {
                        if j != i && s.status == Status::Active {
                            s.status = Status::Done;
                        }
                    }
                    if self.steps[i].status != Status::Skipped {
                        self.steps[i].status = Status::Active;
                        self.steps[i].started = Some(Instant::now());
                    }
                }
                Msg::Detail(i, line) if i < self.steps.len() => {
                    // (TODO 219: from the upscale on, the game can be played while the rest is made)
                    if i == STEP_HD && (line.starts_with("Upscaling") || line.starts_with("HD textures:") || line.starts_with("paused while")) {
                        self.hd_playable = true;
                    }
                    if self.steps[i].status != Status::Skipped {
                        self.steps[i].detail = line;
                    }
                }
                Msg::Step(_) | Msg::Detail(..) => {} // (a step this flavour does not show)
                Msg::Progress(p) => self.progress = self.progress.max(p),
                Msg::Kept(branch) => self.kept = branch,
                Msg::Forecast(text) => self.forecast = text,
                Msg::Finished(Ok(())) => {
                    for s in &mut self.steps {
                        if s.status == Status::Active || s.status == Status::Pending {
                            s.status = Status::Done;
                        }
                    }
                    self.progress = 1.0;
                    self.phase = Phase::Done(true);
                    self.done_at = Some(Instant::now());
                    // (TODO 439) after a setup: the build's leftovers, for the clean-up offer (asked for below)
                    want_leftovers = !self.update;
                    want_notes = self.compact.on;
                    // (TODO 426) whether the update started the game (an update script from before the choice starts it
                    // whenever it was told to)
                    let repo = self.repo();
                    self.play_started = self.update && self.play
                        && (start_game_after_update(&repo) || !update_script_reads_choice(&repo));
                }
                Msg::Finished(Err(e)) => {
                    for s in &mut self.steps {
                        if s.status == Status::Active {
                            s.status = Status::Failed;
                        }
                    }
                    self.error = e;
                    self.phase = Phase::Done(false);
                    want_notes = self.compact.on;
                    // (the update script starts the game as it was after a failure too, when it starts it at all)
                    let repo = self.repo();
                    self.play_started = self.update && self.play
                        && (start_game_after_update(&repo) || !update_script_reads_choice(&repo));
                }
            }
        }
        if want_leftovers {
            self.start_leftovers();
        }
        // (TODO 451) the versions read again once the update has moved the install on (the version it came from kept)
        if want_notes {
            let from = Some(self.compact.notes.from.clone()).filter(|f| !f.is_empty());
            self.start_notes(from);
        }
        for s in &mut self.steps {
            if s.status == Status::Active {
                if let Some(t) = s.started {
                    s.seconds = t.elapsed().as_secs();
                }
            }
        }
    }
}

/// The steps the window shows (the Mods step only with the mods' parts).
fn make_steps(mods: bool) -> Vec<Step> {
    let mut steps = vec![
        #[cfg(windows)]
        ("Tools", "Git, Python and the Visual Studio C++ tools"),
        #[cfg(not(windows))]
        ("Tools", "Git and the build tools (in a container of their own on SteamOS and Bazzite)"),
        ("Download", "the game's code, from GitHub"),
        ("Disc and game", "your disc checked, the game compiled (15-25 minutes)"),
        ("HD textures", "every texture upscaled on your graphics card"),
    ];
    if mods {
        steps.push(("Mods", "the jet bike and the other mods, from your discs"));
    }
    steps.into_iter().map(|(title, detail)| Step { title, detail: detail.into(), status: Status::Pending, started: None, seconds: 0 }).collect()
}

/// The install's folder name: the repository's ("https://github.com/x/name(.git)" -> "name").
/// (TODO 279) The checkout in an install folder: source\ (the name planned for new installs) when it is a clone, else the
/// repository's own name (every install so far). Either way the rest is the same.
fn checkout_in(folder: &Path, url: &str) -> PathBuf {
    let source = folder.join("source");
    if source.join(".git").exists() { source } else { folder.join(repo_name(url)) }
}

/// (TODO 279) The install folder's layout number (layout.json: {"layout": 2}), 1 without it.
fn layout_of(folder: &Path) -> u32 {
    let Ok(text) = std::fs::read_to_string(folder.join("layout.json")) else { return 1 };
    let Some(at) = text.find("\"layout\"") else { return 1 };
    let rest = &text[at + 8..];
    let Some(colon) = rest.find(':') else { return 1 };
    rest[colon + 1..].trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(1)
}

fn repo_name(url: &str) -> String {
    let last = url.trim_end_matches('/').rsplit(['/', '\\', ':']).next().unwrap_or("transformers");
    let name = last.strip_suffix(".git").unwrap_or(last);
    if name.is_empty() { "transformers".to_string() } else { name.to_string() }
}

/// The game's own folder in an install: the clone itself, or its port\ (a repository holding it).
fn game_folder(repo: &Path) -> PathBuf {
    let port = repo.join("port");
    if port.is_dir() { port } else { repo.to_path_buf() }
}

/// (TODO 426) "Start the game when the update is done": the choice, kept in the checkout's states\update_options.json
/// (git-ignored; the updater's own files are there). This window and the game's F1 > About write it at once; update.ps1 /
/// update.sh read it when the update ends, so a change made while the update runs counts. Missing or unreadable: ticked.
fn update_options_file(repo: &Path) -> PathBuf {
    game_folder(repo).join("states").join("update_options.json")
}

fn start_game_after_update(repo: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(update_options_file(repo)) else { return true };
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    !t.contains("\"start_game\":false")
}

fn set_start_game_after_update(repo: &Path, on: bool) -> Result<(), String> {
    let file = update_options_file(repo);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("could not save the choice ({}): {e}", file.display()))?;
    }
    std::fs::write(&file, format!("{{\n    \"start_game\":  {on}\n}}\n")).map_err(|e| format!("could not save the choice ({}): {e}", file.display()))
}

/// Whether the checkout's update script reads that choice (one from before it starts the game whenever it is told to).
fn update_script_reads_choice(repo: &Path) -> bool {
    let script = game_folder(repo).join(if cfg!(windows) { "update.ps1" } else { "update.sh" });
    std::fs::read_to_string(script).is_ok_and(|t| t.contains("update_options.json"))
}

trait NoWindow {
    fn creation_flags_no_window(&mut self) -> &mut Self;
}
#[cfg(windows)]
impl NoWindow for Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(CREATE_NO_WINDOW)
    }
}
/// (Linux: no console window to hide. A process group of its own: a step goes on when this window's terminal closes,
/// as on Windows, where the steps are not ended with the window either)
#[cfg(not(windows))]
impl NoWindow for Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        use std::os::unix::process::CommandExt;
        self.process_group(0)
    }
}

// ------------------------------------------------------------------------------------------------
// The work, on its own thread.

struct Job {
    repo_url: String,
    mods: bool,
    retail: String,
    prototype: String,
    folder: PathBuf,
    hd: bool,
    hd_quality: HdQuality,
    hd_while_playing: bool,
    hd_gentle: bool,
    child: Arc<Mutex<Option<Arc<winapi::ProcessTree>>>>, // the running step's process tree (Cancel ends it)
    cancelled: Arc<std::sync::atomic::AtomicBool>,
    update: bool,
    play: bool,
    wait_pid: u32,
    source_ref: Option<String>, // RecompLauncher releases build the source embedded by CI.
    managed: bool,             // no standalone shortcuts or remembered install folder
}

impl Job {
    fn log_path(&self) -> PathBuf {
        let name = if self.update { "update-setup.log" } else { "setup.log" };
        // (TODO 279: the install's logs\ once its folders were moved; beside this program before that)
        let logs = self.folder.join("logs");
        if layout_of(&self.folder) == 2 && logs.is_dir() { logs.join(name) } else { self.folder.join(name) }
    }

    /// (TODO 310) The steps' own record beside the log (TF_STEP_LOG, tools\step_log.ps1): each step with its time,
    /// written straight to the disk - it names the step even when the PC went off. Made empty at each start.
    fn step_log_path(&self) -> PathBuf {
        let log = self.log_path();
        log.with_file_name(if self.update { "update_steps.log" } else { "setup_steps.log" })
    }

    #[cfg_attr(not(windows), allow(unreachable_code, unused_mut))]
    fn run(&self, tx: &Sender<Msg>) -> Result<(), String> {
        std::fs::create_dir_all(&self.folder).map_err(|e| format!("cannot make {}: {e}", self.folder.display()))?;
        let log_path = self.log_path();
        // (TODO 289: opened for appending - the steps' programs write their output into it themselves, so a step
        // goes on writing it when this window is gone - a graphics driver reset took a player's setup window, and
        // its update with it)
        let log = Arc::new(Mutex::new(std::fs::File::create(&log_path).ok().and_then(|_| {
            std::fs::OpenOptions::new().append(true).open(&log_path).ok()
        })));
        // (TODO 371) When this run was: a log sent in later says which run it is.
        {
            let mut t = LocalTime::default();
            unsafe { GetLocalTime(&mut t) };
            if let Some(file) = log.lock().unwrap().as_mut() {
                use std::io::Write;
                let _ = writeln!(file, "{} started {:04}-{:02}-{:02} {:02}:{:02}:{:02} (setup program {})", if self.update { "update" } else { "setup" },
                                 t.year, t.month, t.day, t.hour, t.minute, t.second, env!("CARGO_PKG_VERSION"));
            }
        }
        let mut path_env = std::env::var("PATH").unwrap_or_default();
        // (a run that does not finish - closed half way - leaves this mark: the setup opens again next time,
        // not the game; a player's report. Installs from before the mark have none: finished.)
        let _ = std::fs::write(self.folder.join(UNFINISHED_MARK), b"");
        let _ = std::fs::write(self.step_log_path(), b"");
        // (Linux: setup.sh / update.sh, in the build container on SteamOS and Bazzite - linux.rs)
        #[cfg(not(windows))]
        return self.run_linux(tx, &log, &log_path, &path_env);
        // (TODO 421, a testing aid) TF_SETUP_TEST_STEP=<PowerShell command>: that command as the "Disc and game" step
        // in place of setup.ps1 - the window over a long step of your choosing (a CPU burner, the tools' cmake build).
        if let Some(command) = std::env::var("TF_SETUP_TEST_STEP").ok().filter(|c| !c.is_empty()) {
            let _ = tx.send(Msg::Step(STEP_GAME));
            return self.exec("powershell", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &command], None, &path_env, tx,
                             STEP_GAME, &log);
        }

        if self.update {
            // update.ps1 does it all (and, for the game's own update, starts it again: -Play).
            let repo = checkout_in(&self.folder, &self.repo_url);
            let _ = tx.send(Msg::Step(STEP_DOWNLOAD));
            // (the game that asked for the update closes first: its folder is about to change)
            if self.wait_pid != 0 {
                let _ = tx.send(Msg::Detail(STEP_DOWNLOAD, "waiting for the game to close".into()));
                winapi::wait_for_process(self.wait_pid, 120_000);
            }
            self.keep_local_work(&repo, tx, &log).map_err(|e| format!("{e}\n\nThe full log: {}", log_path.display()))?;
            let script = repo.join("update.ps1").to_string_lossy().to_string();
            let mut args: Vec<String> = vec!["-NoProfile".into(), "-ExecutionPolicy".into(), "RemoteSigned".into(), "-File".into(), script,
                "-StashLocalChanges".into()];
            if self.wait_pid != 0 {
                args.extend(["-WaitForPid".into(), self.wait_pid.to_string()]);
            }
            if self.play {
                args.push("-Play".into());
            }
            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            self.exec("powershell", &refs, Some(&repo), &path_env, tx, STEP_DOWNLOAD, &log)
                .map_err(|e| format!("{e}\n\nThe full log: {}", log_path.display()))?;
            copy_self(&self.folder);
            let _ = std::fs::remove_file(self.folder.join(UNFINISHED_MARK));
            // (installs from before the shortcut get it with their next update, once)
            desktop_shortcut_once(&self.folder, &repo);
            return Ok(());
        }

        // Git first: the repository comes with it.
        let _ = tx.send(Msg::Step(STEP_TOOLS));
        // (a testing aid) TF_SETUP_TEST_GIT=<folder>: a PC without Git. Its own Git is not looked for, winget is the stand-in
        // winget.exe in that folder (none there: a PC without winget), its package list is not repaired and Git's installer is downloaded and
        // checked but not started: nothing on the PC changes.
        let test_dir = std::env::var("TF_SETUP_TEST_GIT").ok().filter(|d| !d.is_empty());
        if let Some(dir) = &test_dir {
            path_env = dir.clone();
        }
        // (a Git that is installed but not on PATH - its "Git Bash only" option, a per-user install - is used where it is)
        if test_dir.is_none() && !has(&path_env, "git") {
            path_env = with_git_dir(&path_env);
        }
        if !has(&path_env, "git") {
            let git_args = ["install", "--id", "Git.Git", "-e", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements",
                "--disable-interactivity"];
            let direct = git_direct_ps(GIT_DIRECT_URL, test_dir.is_none());
            install_git(|way| {
                let _ = tx.send(Msg::Detail(STEP_TOOLS, way.detail().into()));
                let ps = |script: &str, path: &str| self.exec("powershell", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script], None, path, tx, STEP_TOOLS, &log);
                let r = match way {
                    // (never the PC's own winget: Windows would find it even though PATH does not name it)
                    GitWay::Winget | GitWay::WingetAgain if test_dir.is_some() && !has(&path_env, "winget") => Err("winget could not be started: not there (testing aid)".into()),
                    GitWay::Winget | GitWay::WingetAgain => self.exec("winget", &git_args, None, &path_env, tx, STEP_TOOLS, &log),
                    GitWay::SourceReset if test_dir.is_some() => Err("winget source reset: not run (testing aid)".into()),
                    GitWay::SourceReset => ps(SOURCE_RESET_PS, &path_env),
                    GitWay::Direct => ps(&direct, &path_env),
                };
                if test_dir.is_none() && way != GitWay::SourceReset {
                    path_env = with_git_dir(&fresh_path(&path_env));
                }
                (r, has(&path_env, "git"))
            }, || self.cancelled.load(std::sync::atomic::Ordering::SeqCst))?;
        }
        let _ = tx.send(Msg::Progress(0.03));

        let _ = tx.send(Msg::Step(STEP_DOWNLOAD));
        let repo = checkout_in(&self.folder, &self.repo_url);
        if self.managed {
            // Settings may already exist here: initialize around them rather than requiring an
            // empty clone destination. Checkout refuses conflicting files instead of deleting them.
            let r = repo.to_string_lossy().to_string();
            if !repo.join(".git").exists() {
                std::fs::create_dir_all(&repo).map_err(|e| e.to_string())?;
                self.exec("git", &["init", &r], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
                self.exec("git", &["-C", &r, "remote", "add", "origin", &self.repo_url], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
            }
            let revision = self.source_ref.as_deref().unwrap_or("HEAD");
            self.exec("git", &["-C", &r, "fetch", "--depth", "1", &self.repo_url, revision], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
            self.exec("git", &["-C", &r, "checkout", "--detach", "FETCH_HEAD"], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
            self.exec("git", &["-C", &r, "submodule", "update", "--init", "--recursive"], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
        } else if repo.join(".git").exists() {
            let _ = tx.send(Msg::Detail(STEP_DOWNLOAD, "already there: the newest changes pulled".into()));
            let r = repo.to_string_lossy().to_string();
            // Edits in the install folder (a player's, or an AI helper's fix) would stop the pull:
            // they are committed to a branch of their own first - kept, never deleted.
            self.keep_local_work(&repo, tx, &log)?;
            self.exec("git", &["-C", &r, "pull", "--ff-only"], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
            self.exec("git", &["-C", &r, "submodule", "update", "--init", "--recursive"], None, &path_env, tx, STEP_DOWNLOAD, &log)?;
        } else {
            let r = repo.to_string_lossy().to_string();
            self.exec("git", &["clone", "--recursive", &self.repo_url, &r], None, &path_env, tx, STEP_DOWNLOAD, &log)
                .map_err(|e| format!("{e}\n\nThe repository could not be downloaded from {} (no network? the address right?).", self.repo_url))?;
        }
        let _ = tx.send(Msg::Progress(0.06));

        // setup.ps1 does the rest; a second run after it installed missing tools (they need a fresh PATH).
        let script = repo.join("setup.ps1").to_string_lossy().to_string();
        let mut args: Vec<String> = vec!["-NoProfile".into(), "-ExecutionPolicy".into(), "RemoteSigned".into(), "-File".into(), script,
            "-Iso".into(), self.retail.clone(), "-InstallPrerequisites".into()];
        if self.mods && !self.prototype.is_empty() {
            args.extend(["-PrototypeIso".into(), self.prototype.clone()]);
        }
        if !self.hd {
            args.push("-SkipHdTextures".into());
        } else {
            args.extend(["-HdQuality".into(), self.hd_quality.arg().into()]);
            args.extend(["-HdWhilePlaying".into(), if self.hd_while_playing { "on" } else { "off" }.into()]);
        }
        // (TODO 310) "Go easy on my PC": the build too, so also without the HD textures (setup.ps1 keeps it in hd_options.json)
        args.extend(["-HdGentle".into(), if self.hd_gentle { "on" } else { "off" }.into()]);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let _ = tx.send(Msg::Step(STEP_TOOLS));
        for attempt in 0..2 {
            match self.exec("powershell", &refs, Some(&repo), &path_env, tx, STEP_TOOLS, &log) {
                Ok(()) => {
                    copy_self(&self.folder);
                    if !self.managed { remember_folder(&self.folder); }
                    let _ = std::fs::remove_file(self.folder.join(UNFINISHED_MARK));
                    if !self.managed { desktop_shortcut_once(&self.folder, &repo); }
                    return Ok(());
                }
                Err(e) if attempt == 0 && e.contains("prerequisites installed") => {
                    path_env = fresh_path(&path_env);
                    let _ = tx.send(Msg::Detail(STEP_TOOLS, "tools installed: carrying on".into()));
                }
                Err(e) => return Err(format!("{e}\n\nThe full log: {}", log_path.display())),
            }
        }
        Err("the tools were installed but are still not found: restart the setup".into())
    }

    /// The player's own work in the install (local commits, changed files, new files that are not
    /// ignored) would stop the update: all of it is committed to a branch of its own,
    /// my-changes-<date>-<time>, and the install's branch goes back to where it and the repository
    /// part (the update then moves it on as always). Nothing that is not on that branch first is
    /// touched; ignored files (game data, builds, settings, saves, Mods\) never are. Ok(None):
    /// nothing to keep. Err: the backup could not be made - nothing was changed, the update stops.
    fn keep_local_work(&self, repo: &Path, tx: &Sender<Msg>, log: &Arc<Mutex<Option<std::fs::File>>>) -> Result<Option<String>, String> {
        let say = |text: &str| {
            if let Some(f) = log.lock().unwrap().as_mut() {
                use std::io::Write;
                let _ = writeln!(f, "{text}");
            }
        };
        let kept = keep_local_work(repo, &say)?;
        if let Some(branch) = &kept {
            let line = kept_text(branch);
            say(&line);
            let _ = tx.send(Msg::Detail(STEP_DOWNLOAD, line));
            let _ = tx.send(Msg::Kept(branch.clone()));
            // (the game says so too at its next start: updates.cpp reads and deletes this file)
            let states = game_folder(repo).join("states");
            let _ = std::fs::create_dir_all(&states);
            let _ = std::fs::write(states.join("update_kept.txt"), format!("{branch}\n"));
        }
        Ok(kept)
    }

    /// Runs a program, its output into the log and turned into steps/details. Err = its last lines.
    fn exec(&self, exe: &str, args: &[&str], dir: Option<&Path>, path_env: &str, tx: &Sender<Msg>, step: usize,
            log: &Arc<Mutex<Option<std::fs::File>>>) -> Result<(), String> {
        // (Linux: the scripts run in the build container when the install builds there; every process of the step
        // carries its mark, so Cancel finds the ones in the container too)
        #[cfg(not(windows))]
        let mark = winapi::new_mark();
        #[cfg(not(windows))]
        let wrapped = winapi::wrap(exe, args, &[
            ("GIT_CONFIG_COUNT", "1".into()), ("GIT_CONFIG_KEY_0", "safe.directory".into()), ("GIT_CONFIG_VALUE_0", "*".into()),
            ("TFA_UPDATE_NO_PAUSE", "1".into()), ("TF_STEP_LOG", self.step_log_path().to_string_lossy().to_string()),
            (winapi::TREE_VAR, mark.clone())]);
        #[cfg(not(windows))]
        let wrapped_args: Vec<&str> = wrapped.1.iter().map(String::as_str).collect();
        #[cfg(not(windows))]
        let (exe, args): (&str, &[&str]) = (wrapped.0.as_str(), &wrapped_args);
        let mut cmd = Command::new(program(exe));
        // (on this PC the mark goes in the environment; never on distrobox's own command - see linux.rs's ProcessTree)
        #[cfg(not(windows))]
        if exe != "distrobox" {
            cmd.env(winapi::TREE_VAR, &mark);
        }
        let path_env = with_system_dirs(path_env);
        // (PSModulePath dropped: started from PowerShell 7, Windows PowerShell would inherit its
        // module folders and miss its own commands - Get-FileHash, found in the first test)
        // (long paths for git and the build's own downloads: 260 characters is not enough in a
        // nested install folder - toml11's test files, found in the first install test)
        cmd.env("GIT_CONFIG_COUNT", "2").env("GIT_CONFIG_KEY_0", "core.longpaths").env("GIT_CONFIG_VALUE_0", "true");
        // (an install on a drive that records no file owners - exFAT, FAT32: git calls it "dubious ownership" and
        // stops; a player's report. Safe for these git commands only, nothing global is changed.)
        cmd.env("GIT_CONFIG_KEY_1", "safe.directory").env("GIT_CONFIG_VALUE_1", "*");
        // (update.ps1 on a failure: no 30 s pause in a window nobody sees)
        cmd.env("TFA_UPDATE_NO_PAUSE", "1");
        // (TODO 310) each step of setup.ps1 / update.ps1 / build.ps1 / make_hd_textures.ps1 with its time, to the disk
        cmd.env("TF_STEP_LOG", self.step_log_path());
        if self.managed { cmd.env("RECOMPLAUNCHER", "1"); }
        // (TODO 289) Its output goes straight into the log file, which this window follows - not through pipes to this
        // window: a player's graphics driver reset (a GTX 1660 SUPER, during the HD textures) took the setup's window
        // down, and with its pipes gone and its job object closed the whole update died with it. Now the step carries
        // on by itself, and the setup started again follows it (see `follow_left_step`).
        let log_path = self.log_path();
        let out_file = log.lock().unwrap().as_ref().and_then(|f| f.try_clone().ok());
        let (out_file, err_file) = match out_file.and_then(|f| f.try_clone().ok().map(|g| (f, g))) {
            Some(pair) => pair,
            None => return Err(format!("the log {} could not be written", log_path.display())),
        };
        let start_at = std::fs::metadata(&log_path).map(|m| m.len()).unwrap_or(0);
        cmd.args(args).env("PATH", &path_env).env_remove("PSModulePath").stdout(Stdio::from(out_file)).stderr(Stdio::from(err_file))
            .stdin(Stdio::null()).creation_flags_no_window();
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        winapi::allow_foreground();
        let mut child = cmd.spawn().map_err(|e| format!("{exe} could not be started: {e}"))?;
        // (its whole process tree in a job object: Cancel ends all of it, and so does closing this window (on_exit).
        // Not ended when this program dies (no kill-on-close): an update then finishes on its own. When the step is
        // done what it left is ended - but not after an update that starts the game again at its end)
        let tree = Arc::new(winapi::ProcessTree::new(&child, false));
        *self.child.lock().unwrap() = Some(tree.clone());
        let running = LeftStep { pid: child.id(), started: winapi::process_started(child.id()).unwrap_or(0), log: log_path.clone(),
                                 update: self.update, play: self.play };
        running.write(&self.folder);
        let tail = Arc::new(Mutex::new(Vec::<String>::new()));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let follower = {
            let (tx, tail, done, log_path) = (tx.clone(), tail.clone(), done.clone(), log_path.clone());
            std::thread::spawn(move || follow_log(&log_path, start_at, step, &tx, &tail, &|| done.load(std::sync::atomic::Ordering::SeqCst)))
        };
        let status = child.wait().map_err(|e| e.to_string());
        done.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = follower.join();
        LeftStep::clear(&self.folder);
        *self.child.lock().unwrap() = None;
        if !self.play {
            tree.terminate(); // (what the step left running)
        }
        drop(tree);
        if status?.success() {
            Ok(())
        } else {
            Err(tail.lock().unwrap().join("\n"))
        }
    }
}

/// (TODO 289) The step that is running, written beside the log while it runs: a setup started again after its window
/// died (a graphics driver reset) finds the step still going and follows it instead of starting a second one.
struct LeftStep {
    pid: u32,
    started: u64, // (its start time: with the id it names the process - ids are given out again)
    log: PathBuf,
    update: bool,
    play: bool,
}

const LEFT_STEP_FILE: &str = "setup-running.txt";

impl LeftStep {
    fn write(&self, folder: &Path) {
        let _ = std::fs::write(folder.join(LEFT_STEP_FILE),
                               format!("{}\n{}\n{}\n{}\n{}\n", self.pid, self.started, u8::from(self.update), u8::from(self.play),
                                       self.log.display()));
    }

    fn clear(folder: &Path) {
        let _ = std::fs::remove_file(folder.join(LEFT_STEP_FILE));
    }

    /// The step a setup before this one left running: Some only while that very process still runs.
    fn find(folder: &Path) -> Option<LeftStep> {
        let text = std::fs::read_to_string(folder.join(LEFT_STEP_FILE)).ok()?;
        let mut lines = text.lines();
        let pid: u32 = lines.next()?.trim().parse().ok()?;
        let started: u64 = lines.next()?.trim().parse().ok()?;
        let update = lines.next()?.trim() == "1";
        let play = lines.next()?.trim() == "1";
        let log = PathBuf::from(lines.next()?.trim());
        match winapi::process_started(pid) {
            Some(t) if started == 0 || t == started => Some(LeftStep { pid, started, log, update, play }),
            _ => {
                LeftStep::clear(folder); // (gone: nothing to follow)
                None
            }
        }
    }
}

/// Follows a step's log from `start_at`: each new line into the log's tail, the steps and the details shown, until
/// `ended()` says the step has ended (then what is left is read too).
fn follow_log(log_path: &Path, start_at: u64, step: usize, tx: &Sender<Msg>, tail: &Arc<Mutex<Vec<String>>>, ended: &dyn Fn() -> bool) {
    use std::io::{Read, Seek, SeekFrom};
    let mut current = step;
    let mut file = None;
    let mut pending: Vec<u8> = Vec::new();
    let mut buf = vec![0u8; 16384];
    let (mut quiet_since, mut hinted) = (Instant::now(), false);
    loop {
        let finished = ended(); // (asked before the read: what was written before the end is still read)
        if file.is_none() {
            file = std::fs::File::open(log_path).ok().and_then(|mut f| f.seek(SeekFrom::Start(start_at)).ok().map(|_| f));
        }
        let mut got = false;
        if let Some(f) = file.as_mut() {
            while let Ok(n) = f.read(&mut buf) {
                if n == 0 {
                    break;
                }
                got = true;
                pending.extend_from_slice(&buf[..n]);
                while let Some(at) = pending.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = pending.drain(..=at).collect();
                    show_line(&String::from_utf8_lossy(&line), &mut current, tx, tail);
                }
            }
        }
        if finished && !got {
            if !pending.is_empty() {
                show_line(&String::from_utf8_lossy(&pending), &mut current, tx, tail);
            }
            return;
        }
        if got {
            quiet_since = Instant::now();
            hinted = false;
        } else {
            // (TODO 290) A step quiet for a while after an installer started: Windows' permission prompt is most
            // likely waiting, perhaps only as a flashing button in the taskbar.
            // (the last few lines: winget ends with "The installer will request to run as administrator. Expect a
            // prompt." after "Starting package install..." - on the ThinkPad test only the last line was looked at and
            // the hint never came, while Windows' question sat unanswered until it closed itself)
            let recent = tail.lock().unwrap().iter().rev().take(3).map(|l| l.to_ascii_lowercase()).collect::<Vec<_>>().join("\n");
            if !hinted && quiet_since.elapsed().as_secs() >= 20 && waiting_for_permission(&recent) {
                hinted = true;
                let _ = tx.send(Msg::Detail(current, "Windows may be asking for permission to install: if a shield button flashes in the taskbar, click it and choose Yes".into()));
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
}

/// A line without a terminal's colour codes ("\x1b[32m [ OK ]": distrobox's, on Linux).
#[cfg(not(windows))]
fn without_colours(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
        } else if chars.next() == Some('[') {
            for d in chars.by_ref() {
                if ('@'..='~').contains(&d) {
                    break;
                }
            }
        }
    }
    out
}

/// One line of a step's output: the steps and details it marks, and the tail kept for an error.
fn show_line(line: &str, current: &mut usize, tx: &Sender<Msg>, tail: &Arc<Mutex<Vec<String>>>) {
    #[cfg(windows)]
    let text = line.trim().to_string();
    // (Linux: without a terminal's colour codes - distrobox's "[ OK ]" lines)
    #[cfg(not(windows))]
    let text = without_colours(line).trim().to_string();
    if text.is_empty() {
        return;
    }
    // (TODO 425) update.ps1's "This update rebuilds ...", said before the pull: kept on the window for the whole update
    if text.starts_with("This update ") {
        let _ = tx.send(Msg::Forecast(text.clone()));
    }
    #[cfg(windows)]
    let step_title = text.strip_prefix("==> ");
    // (Linux: build.sh's own steps are "== " lines)
    #[cfg(not(windows))]
    let step_title = text.strip_prefix("==> ").or_else(|| text.strip_prefix("== "));
    if let Some(title) = step_title {
        // (Linux: ninja's "[120/329] ..." lines count while the game itself is compiled, not the recompiler's tools)
        #[cfg(not(windows))]
        GAME_COMPILE.with(|c| c.set(title.to_ascii_lowercase().starts_with("building transformersrecomp")));
        let (s, p) = classify(title, *current);
        if s != *current {
            *current = s;
            let _ = tx.send(Msg::Step(s));
        }
        if let Some(p) = p {
            let _ = tx.send(Msg::Progress(p));
        }
        let _ = tx.send(Msg::Detail(s, title.to_string()));
    } else if !text.starts_with("--") && !text.contains("warning") && !text.contains("RemoteException") {
        if *current == STEP_GAME {
            if let Some(p) = compile_progress(&text) {
                let _ = tx.send(Msg::Progress(p));
            }
            // (Linux: ninja's own lines are long and many: shown as build.ps1's "compiling the game: 120 of about 329 files")
            #[cfg(not(windows))]
            if let Some((done, total)) = ninja_counts(&text).filter(|_| GAME_COMPILE.with(|c| c.get())) {
                let _ = tx.send(Msg::Progress(0.40 + 0.20 * (done / total).clamp(0.0, 1.0)));
                let _ = tx.send(Msg::Detail(*current, format!("compiling the game: {done} of {total} files")));
                let mut t = tail.lock().unwrap();
                t.push(text);
                if t.len() > 12 {
                    t.remove(0);
                }
                return;
            }
        }
        if *current == STEP_HD {
            if let Some(p) = hd_progress(&text) {
                let _ = tx.send(Msg::Progress(p));
            }
        }
        let short: String = text.chars().take(110).collect();
        let _ = tx.send(Msg::Detail(*current, short));
    }
    let mut t = tail.lock().unwrap();
    t.push(text);
    if t.len() > 12 {
        t.remove(0);
    }
}

/// A "==>" line of setup.ps1 / build.ps1 / make_hd_textures.ps1: which step it belongs to, and the
/// overall progress it marks.
fn classify(title: &str, current: usize) -> (usize, Option<f32>) {
    let t = title.to_ascii_lowercase();
    // update.ps1's steps
    let update = [("waiting for the game to close", STEP_DOWNLOAD, 0.03), ("checking the repository", STEP_DOWNLOAD, 0.05),
                  ("pulling", STEP_DOWNLOAD, 0.08), ("rebuilding the game", STEP_GAME, 0.10), ("installing the prebuilt game", STEP_GAME, 0.10),
                  ("updating the hd textures", STEP_HD, 0.85), ("rebuilding the mods", STEP_MODS, 0.92)];
    for (k, s, p) in update {
        if t.starts_with(k) {
            return (s, Some(p));
        }
    }
    if t.starts_with("starting the game") {
        return (current, Some(0.99));
    }
    if t.starts_with("checking what the build needs") || t.starts_with("installing") {
        return (STEP_TOOLS, Some(0.07));
    }
    if t.starts_with("building the game") || t.starts_with("fetching the ps2recomp") {
        return (STEP_GAME, Some(0.10));
    }
    if t.starts_with("making the hd textures") {
        return (STEP_HD, Some(0.62));
    }
    if t.starts_with("making the mods") {
        return (STEP_MODS, Some(0.92));
    }
    // build.ps1's own steps, in its order
    let game = [("extracting", 0.13), ("building recompiler", 0.17), ("scanning", 0.20), ("recovering", 0.24),
                ("translating", 0.28), ("updating generated", 0.33), ("applying the ps2recomp", 0.15),
                ("configuring", 0.36), ("building transformersrecomp", 0.40)];
    if current == STEP_GAME {
        for (k, p) in game {
            if t.starts_with(k) {
                return (STEP_GAME, Some(p));
            }
        }
    }
    let hd = [("extracting the disc", 0.64), ("converting", 0.67), ("downloading real-esrgan", 0.70), ("upscaling", 0.72)];
    if current == STEP_HD {
        for (k, p) in hd {
            if t.starts_with(k) {
                return (STEP_HD, Some(p));
            }
        }
    }
    (current, None)
}

/// build.ps1's "compiling the game: 120 of about 329 files, about 3 min left" (TODO 115): the bar
/// moves through the compile, from where "building transformersrecomp" put it (0.40) to 0.60.
fn compile_progress(text: &str) -> Option<f32> {
    let rest = text.strip_prefix("compiling the game: ")?;
    let mut words = rest.split_whitespace();
    let done: f32 = words.next()?.parse().ok()?;
    if words.next()? != "of" || words.next()? != "about" {
        return None;
    }
    let total: f32 = words.next()?.parse().ok()?;
    if total <= 0.0 {
        return None;
    }
    Some(0.40 + 0.20 * (done / total).clamp(0.0, 1.0))
}

#[cfg(not(windows))]
thread_local! {
    /// (Linux) The step that runs is the game's own compile (build.sh's "Building TransformersRecomp"): ninja's counts count.
    static GAME_COMPILE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// (Linux) ninja's "[120/329] Building CXX object ...": (120, 329).
#[cfg(not(windows))]
fn ninja_counts(text: &str) -> Option<(f32, f32)> {
    let inner = text.strip_prefix('[')?.split(']').next()?;
    let (done, total) = inner.split_once('/')?;
    let (done, total): (f32, f32) = (done.trim().parse().ok()?, total.trim().parse().ok()?);
    (total > 0.0).then_some((done, total))
}

/// The mark a setup run keeps in the install folder until it has finished every step.
const UNFINISHED_MARK: &str = ".setup_unfinished";

/// (TODO 310) The last line of the newer steps record (setup_steps.log / update_steps.log, beside the setup's log or in
/// the install's logs\): the step a setup or an update was at when it stopped.
fn last_step(folder: &Path) -> Option<String> {
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    for dir in [folder.to_path_buf(), folder.join("logs")] {
        for name in ["setup_steps.log", "update_steps.log"] {
            let p = dir.join(name);
            if let Ok(t) = std::fs::metadata(&p).and_then(|m| m.modified()) {
                if newest.as_ref().map_or(true, |(n, _)| t > *n) {
                    newest = Some((t, p));
                }
            }
        }
    }
    let text = std::fs::read_to_string(newest?.1).ok()?;
    let line = text.lines().rev().find(|l| !l.trim().is_empty())?.trim().to_string();
    Some(line.chars().take(140).collect())
}

/// make_hd_textures.ps1's "HD textures: 640 of 1900 made, about 25 min left" (TODO 219): the bar moves
/// through the upscale, from where "upscaling" put it (0.72) to 0.97.
fn hd_progress(text: &str) -> Option<f32> {
    let rest = text.strip_prefix("HD textures: ")?;
    let mut words = rest.split_whitespace();
    let done: f32 = words.next()?.parse().ok()?;
    if words.next()? != "of" {
        return None;
    }
    let total: f32 = words.next()?.trim_end_matches(',').parse().ok()?;
    if total <= 0.0 {
        return None;
    }
    Some(0.72 + 0.25 * (done / total).clamp(0.0, 1.0))
}

/// The HD textures presets (PR #20): tools/hd_textures/tier_rules.py PRESETS and ESTIMATES, measured in the home
/// repository's docs/HD_UPSCALE_RATIOS.md. Keep the numbers here in step with ESTIMATES.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HdQuality {
    Fast,
    Balanced,
    Best,
}

impl HdQuality {
    const ALL: [HdQuality; 3] = [HdQuality::Fast, HdQuality::Balanced, HdQuality::Best];

    /// setup.ps1's -HdQuality and hd_options.json's "quality".
    fn arg(self) -> &'static str {
        match self {
            HdQuality::Fast => "fast",
            HdQuality::Balanced => "balanced",
            HdQuality::Best => "best",
        }
    }

    fn label(self) -> &'static str {
        match self {
            HdQuality::Fast => "Fast",
            HdQuality::Balanced => "Balanced",
            HdQuality::Best => "Best",
        }
    }

    /// The HD set in the renderer's form (BC7 with mipmaps), GB.
    fn gigabytes(self) -> f32 {
        match self {
            HdQuality::Fast => 0.6,
            HdQuality::Balanced => 1.4,
            HdQuality::Best => 2.3,
        }
    }

    /// Making time measured on an RTX 3070, minutes.
    fn minutes_rtx3070(self) -> f32 {
        match self {
            HdQuality::Fast => 10.0,
            HdQuality::Balanced => 25.0,
            HdQuality::Best => 33.0,
        }
    }

    fn hover(self) -> &'static str {
        match self {
            HdQuality::Fast => "For the Steam Deck and 1080p: characters 8x, the rest 4x (menus 2x). One upscale pass for all but the characters: the quickest and smallest",
            HdQuality::Balanced => "For 1440p: your characters and the levels 8x (two upscale passes); enemies, Mini-Cons and effects 4x; menus 2x",
            HdQuality::Best => "For 4K: your characters 16x; enemies, Mini-Cons, levels and effects 8x; menus 4x",
        }
    }

    /// "about 35 min, 1.9 GB" for the card found: one of the stronger cards about as quick as the RTX 3070 it was
    /// measured on, another (or none found) about 1.5-2 times slower.
    fn estimate(self, gpu: Option<&(String, u64)>) -> String {
        format!("about {} min, {:.1} GB", self.minutes(gpu), self.gigabytes())
    }

    /// (TODO 439) The making time on the card found, minutes (rounded to 5; the plan's too).
    fn minutes(self, gpu: Option<&(String, u64)>) -> u32 {
        let slow = gpu.is_none_or(|(n, v)| suggest_quality(n, *v) == HdQuality::Fast);
        let m = self.minutes_rtx3070() * if slow { 1.75 } else { 1.0 };
        ((m / 5.0).round() * 5.0).max(5.0) as u32
    }
}

/// The bytes of the files in a folder and its subfolders (None: no such folder).
fn dir_size(dir: &Path) -> Option<u64> {
    let mut total = 0u64;
    let mut stack = vec![std::fs::read_dir(dir).ok()?];
    while let Some(entries) = stack.pop() {
        for e in entries.flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => {
                    if let Ok(sub) = std::fs::read_dir(e.path()) {
                        stack.push(sub);
                    }
                }
                Ok(_) => total += e.metadata().map(|m| m.len()).unwrap_or(0),
                Err(_) => {}
            }
        }
    }
    Some(total)
}

/// (PR #20) The HD step in its own small window (make_hd_textures.ps1 -Resume, as the game starts it for an unfinished
/// set): it waits while the game runs and carries on when it closes.
#[cfg(windows)]
fn start_hd_maker(repo: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let game = game_folder(repo);
    let script = game.join("tools").join("make_hd_textures.ps1");
    if !script.is_file() {
        return Err(format!("{} is missing", script.display()));
    }
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    Command::new(program("powershell"))
        .args(["-NoProfile", "-ExecutionPolicy", "RemoteSigned", "-File"])
        .arg(&script)
        .arg("-Resume")
        .current_dir(&game)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start the HD textures window: {e}"))
}

/// The preset suggested for a graphics card: Fast for the older and smaller ones (suggest_fast), the Steam Deck and a
/// card it does not know; Best for the strongest (RTX 4080 / 5080 and up, Radeon RX 7900, RX 9070 XT, with 16 GB);
/// Balanced between.
fn suggest_quality(name: &str, vram: u64) -> HdQuality {
    if suggest_fast(name, vram) {
        return HdQuality::Fast;
    }
    let n = name.to_ascii_lowercase();
    let gb = vram as f64 / (1u64 << 30) as f64;
    let model = |after: &str| -> Option<u32> {
        let at = n.find(after)? + after.len();
        let d: String = n[at..].trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        d.parse().ok()
    };
    let strong = match (model("rtx"), model("rx")) {
        (Some(m), _) => m >= 4000 && m % 1000 >= 80,
        (None, Some(m)) if m >= 9000 => n.contains(" xt"),
        (None, Some(m)) => m >= 7000 && m % 1000 >= 900,
        _ => false,
    };
    if strong && (vram == 0 || gb >= 15.5) { HdQuality::Best } else { HdQuality::Balanced }
}

/// Fast suggested for a graphics card on which the two-pass presets would take a long time (TODO 219: the times
/// measured are in docs/TODO.md, item 219). Fast for the older and smaller cards, and for a card it does not know.
fn suggest_fast(name: &str, vram: u64) -> bool {
    let n = name.to_ascii_lowercase();
    let gb = vram as f64 / (1u64 << 30) as f64;
    if vram > 0 && gb < 5.5 {
        return true;
    }
    let model = |after: &str| -> Option<u32> {
        let at = n.find(after)? + after.len();
        let d: String = n[at..].trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        d.parse().ok()
    };
    if n.contains("nvidia") || n.contains("geforce") {
        // RTX 30, 40 and 50 series: the 60 cards and up; RTX 20 series: the 70 and up; GTX and older: Fast.
        return match model("rtx") {
            Some(m) if m >= 3000 => m % 1000 < 60,
            Some(m) if m >= 2000 => m % 1000 < 70,
            _ => true,
        };
    }
    if n.contains("amd") || n.contains("radeon") {
        // Radeon RX 7000 and 9000: Best; RX 6000: the 6700 and up.
        return match model("rx") {
            Some(m) if m >= 7000 => false,
            Some(m) if m >= 6000 => m % 1000 < 700,
            _ => true,
        };
    }
    if n.contains("arc") {
        return !(n.contains("a770") || n.contains("a750") || n.contains(" b5") || n.contains(" b7"));
    }
    true
}

/// Where the install finished last, so a setup started from somewhere else (a launcher's own copy, Quiver) finds it.
#[cfg(windows)]
fn remembered_folder_file() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA").ok().map(|v| Path::new(&v).join("TransformersArmadaSetup").join("install_folder.txt"))
}

/// (Linux: the same file under the user's data folder, ~/.local/share/TransformersArmadaSetup)
#[cfg(not(windows))]
fn remembered_folder_file() -> Option<PathBuf> {
    let data = std::env::var("XDG_DATA_HOME").ok().filter(|v| !v.is_empty()).map(PathBuf::from)
        .or_else(|| std::env::var("HOME").ok().map(|h| Path::new(&h).join(".local").join("share")))?;
    Some(data.join("TransformersArmadaSetup").join("install_folder.txt"))
}

fn remember_folder(folder: &Path) {
    if let Some(f) = remembered_folder_file() {
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(f, folder.to_string_lossy().as_bytes());
    }
}

fn remembered_folder() -> Option<String> {
    let text = std::fs::read_to_string(remembered_folder_file()?).ok()?;
    let t = text.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// A "Transformers Armada" shortcut on the desktop, made once after the first finished install (deleted by the
/// player, it stays deleted). It starts the setup's copy in the install folder, which starts the game when the
/// install is finished and carries on the setup when it is not; its icon is the game's own.
#[cfg(windows)]
fn desktop_shortcut_once(folder: &Path, repo: &Path) {
    grant_player(folder);
    shortcut_once(folder, repo, "Desktop", "desktop_shortcut_made");
    // (TODO 276) The same in the Start menu's programs: Steam's "Add a Non-Steam Game" lists the Start menu's
    // programs, so the game is there to tick - no browsing for a file deep in the install folder.
    shortcut_once(folder, repo, "Programs", "start_menu_shortcut_made");
}

/// (TODO 290) A setup run as administrator with another account's password: the install's files are made by that
/// account. The signed-in player (who owns Windows' desktop - explorer.exe) is given the right to change them, so the
/// game's settings, saves, HD textures and updates work when he plays without being administrator. Nothing happens
/// when the setup is not elevated, or elevated as the player himself (the folder's own rights already cover him).
#[cfg(windows)]
fn grant_player(folder: &Path) {
    let script = "if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { exit 0 }; $o = Get-CimInstance Win32_Process -Filter \"name='explorer.exe'\" | Select-Object -First 1 | Invoke-CimMethod -MethodName GetOwner; if (-not $o.User) { exit 0 }; $u = \"$($o.Domain)\\$($o.User)\"; if ($u -ieq [Security.Principal.WindowsIdentity]::GetCurrent().Name) { exit 0 }; icacls $env:TFA_DIR /grant \"${u}:(OI)(CI)M\" /Q | Out-Null";
    let _ = Command::new(program("powershell"))
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("TFA_DIR", folder)
        .env_remove("PSModulePath")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags_no_window()
        .status();
}

/// The shortcut in one of Windows' special folders (`Desktop`, `Programs`: the Start menu's), once (its flag file
/// beside the remembered folder's).
#[cfg(windows)]
fn shortcut_once(folder: &Path, repo: &Path, place: &str, flag_name: &str) {
    let Some(flag) = remembered_folder_file().and_then(|f| f.parent().map(|d| d.join(flag_name))) else { return };
    if flag.exists() {
        return;
    }
    // (TODO 290) A setup run as administrator: the shortcut where every user of the PC sees it (the Public desktop,
    // the all-users Start menu) - run elevated by another account's password, "the user's own" desktop is that
    // account's, not the player's, and the player found no shortcut.
    let script = "$p=$env:TFA_PLACE; if (([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { $p=@{Desktop='CommonDesktopDirectory'; Programs='CommonPrograms'}[$p] }; $d=[Environment]::GetFolderPath($p); $s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $d 'Transformers Armada.lnk'));                   $s.TargetPath=$env:TFA_TARGET; $s.WorkingDirectory=$env:TFA_DIR; $s.IconLocation=$env:TFA_ICON+',0';                   $s.Description='Transformers Armada (PC)'; $s.Save()";
    let ok = Command::new(program("powershell"))
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("TFA_PLACE", place)
        .env("TFA_TARGET", folder.join("tfa-setup.exe"))
        .env("TFA_DIR", folder)
        .env("TFA_ICON", game_exe(repo))
        .env_remove("PSModulePath")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags_no_window()
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        let _ = std::fs::write(flag, b"");
    }
}

/// The built game's exe in an install.
#[cfg(windows)]
fn game_exe(repo: &Path) -> PathBuf {
    game_folder(repo).join("out").join("build").join("transformers").join("RelWithDebInfo").join("TransformersRecomp.exe")
}

/// (Linux: build.sh's Ninja build has no configuration folder)
#[cfg(not(windows))]
fn game_exe(repo: &Path) -> PathBuf {
    game_folder(repo).join("out").join("build").join("transformers").join("TransformersRecomp")
}

/// A copy of this program in the install folder (tfa-setup.exe; tfa-setup on Linux), for the game's own "Update now".
fn copy_self(folder: &Path) {
    let Ok(me) = std::env::current_exe() else { return };
    // (TODO 451) never an older copy over the setup program an update has just put in place: the running program's file
    // was renamed to tfa-setup.old.exe then (tools\setup_refresh.ps1)
    if me.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_ascii_lowercase().starts_with("tfa-setup.old")) {
        return;
    }
    let target = folder.join(SETUP_EXE);
    let same = std::fs::canonicalize(&me).ok().zip(std::fs::canonicalize(&target).ok()).is_some_and(|(a, b)| a == b);
    if !same {
        let _ = std::fs::copy(&me, &target);
    }
}

/// git in the install, hidden, never asking for anything (a sign-in would wait for nobody).
fn git_out(repo: &Path, args: &[&str]) -> Result<String, String> {
    git_out_env(repo, args, &[])
}

/// git_out with variables of its own (GIT_INDEX_FILE: keep_local_work).
fn git_out_env(repo: &Path, args: &[&str], vars: &[(&str, &std::ffi::OsStr)]) -> Result<String, String> {
    #[cfg(windows)]
    let mut git = Command::new("git");
    #[cfg(not(windows))]
    let mut git = winapi::git_command(vars); // (this PC's Git, else the build container's)
    let out = git
        .envs(vars.iter().copied())
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .stdin(Stdio::null())
        .creation_flags_no_window()
        .output()
        .map_err(|e| format!("Git could not be started: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.trim().lines().last().unwrap_or("git failed").to_string())
    }
}

/// The commit the install was last built at (.setup.json's SetUpAt), else its HEAD.
fn built_commit(repo: &Path) -> Option<String> {
    let text = std::fs::read_to_string(repo.join(".setup.json")).unwrap_or_default();
    if let Some(at) = text.find("\"SetUpAt\"") {
        let rest = &text[at + 9..];
        if let Some(q1) = rest.find('"') {
            if let Some(len) = rest[q1 + 1..].find('"') {
                let v = rest[q1 + 1..q1 + 1 + len].trim().to_string();
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
    }
    git_out(repo, &["rev-parse", "HEAD"]).ok()
}

/// "0.1.3" and the like: three numbers with dots.
fn is_version_name(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// "0.1.3": the number a commit's VERSION file holds (TODO 111), None before the file existed.
fn version_at(repo: &Path, commit: &str) -> Option<String> {
    let prefix = if repo.join("port").is_dir() { "port/" } else { "" };
    let v = git_out(repo, &["show", &format!("{commit}:{prefix}VERSION")]).ok()?;
    let v = v.trim();
    is_version_name(v).then(|| v.to_string())
}

/// The version bump's own commit ("version 0.1.3", sync_home.ps1): bookkeeping, not a change.
fn is_version_bump(subject: &str) -> bool {
    subject.strip_prefix("version ").is_some_and(is_version_name)
}

impl Check {
    /// "v0.1.0 (2026-11-01)", or "an earlier build (a5cb9f5, 2026-10-31)" from before the VERSION file.
    fn current_text(&self) -> String {
        if self.current_name.is_empty() {
            let date = if self.date.is_empty() { String::new() } else { format!(", {}", self.date) };
            format!("an earlier build ({}{date})", self.current)
        } else if self.date.is_empty() {
            format!("v{}", self.current_name)
        } else {
            format!("v{} ({})", self.current_name, self.date)
        }
    }

    /// "v0.1.3", or the commit's short code when it has no number.
    fn latest_text(&self) -> String {
        if self.latest_name.is_empty() { self.latest.clone() } else { format!("v{}", self.latest_name) }
    }
}

/// What the player reads after their own changes were kept (the setup's screen, the logs).
fn kept_text(branch: &str) -> String {
    format!("Your own changes were kept on the branch {branch}; nothing was lost.")
}

#[repr(C)]
#[derive(Default)]
struct LocalTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    millis: u16,
}

#[cfg(windows)]
unsafe extern "system" {
    fn GetLocalTime(time: *mut LocalTime);
}

#[cfg(not(windows))]
#[allow(non_snake_case)]
unsafe fn GetLocalTime(time: *mut LocalTime) {
    winapi::local_time(unsafe { &mut *time });
}

/// The install's own work kept on a branch (Job::keep_local_work; the steps are there).
fn keep_local_work(repo: &Path, say: &dyn Fn(&str)) -> Result<Option<String>, String> {
    let git = |args: &[&str]| {
        let mut all = vec!["-c", "core.longpaths=true"];
        all.extend_from_slice(args);
        git_out(repo, &all)
    };
    let branch = match git(&["rev-parse", "--abbrev-ref", "HEAD"]) {
        Ok(b) if !b.is_empty() && b != "HEAD" => b,
        _ => "main".to_string(),
    };
    // (no answer from the repository: nothing to compare with - update.ps1 says why it cannot go on)
    if git(&["fetch", "--quiet", "--no-tags", "origin", &branch]).is_err() {
        return Ok(None);
    }
    let upstream = format!("origin/{branch}");
    let Ok(theirs) = git(&["rev-parse", "--verify", &upstream]) else { return Ok(None) };
    let head = git(&["rev-parse", "HEAD"]).map_err(|e| format!("cannot read the install's repository: {e}"))?;
    // (nothing new to merge: the update's merge is a no-op, the player's work is not in its way)
    if git(&["merge-base", "--is-ancestor", &theirs, "HEAD"]).is_ok() {
        return Ok(None);
    }
    let on_branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]).is_ok_and(|b| b == branch);
    let commits: usize = git(&["rev-list", "--count", &format!("{theirs}..HEAD")]).ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    // (the PS2Recomp submodule always has the port's patches applied: not the player's change)
    // (update.log: update.ps1's own log, not ignored by older copies)
    let changes = git(&["status", "--porcelain", "--ignore-submodules=dirty", "--", ".", ":(exclude)update.log"])
        .map_err(|e| format!("git status failed: {e}"))?;
    if commits == 0 && changes.is_empty() && on_branch {
        return Ok(None);
    }
    // (a copy not on its branch: that branch is moved below, so it must hold nothing of its own)
    if !on_branch {
        let local = format!("refs/heads/{branch}");
        if git(&["rev-parse", "--verify", "--quiet", &local]).is_ok()
            && git(&["merge-base", "--is-ancestor", &local, &theirs]).is_err()
            && git(&["merge-base", "--is-ancestor", &local, "HEAD"]).is_err()
        {
            return Err(format!("your copy is not on its branch {branch}, and that branch has commits of its own: put it back on {branch} (git switch {branch}), then update again"));
        }
    }
    let base = git(&["merge-base", "HEAD", &theirs]).map_err(|_| format!("your copy shares no history with {upstream}: cannot update it"))?;
    // Ignored files the update would write over (a file of yours with the name of a new one): stop.
    let added = git(&["diff", "--name-only", "--diff-filter=A", "--no-renames", &head, &theirs]).unwrap_or_default();
    for path in added.lines().filter(|p| !p.is_empty()) {
        if repo.join(path).exists() && git(&["check-ignore", "-q", "--no-index", path]).is_ok() {
            return Err(format!("the update brings {path}, and your copy has a file of its own there (an ignored one): move it away, then update again"));
        }
    }
    let mut t = LocalTime::default();
    unsafe { GetLocalTime(&mut t) };
    let stamp = format!("my-changes-{:04}-{:02}-{:02}-{:02}{:02}", t.year, t.month, t.day, t.hour, t.minute);
    let mut name = stamp.clone();
    let mut n = 2;
    while git(&["rev-parse", "--verify", "--quiet", &format!("refs/heads/{name}")]).is_ok() {
        name = format!("{stamp}-{n}");
        n += 1;
    }
    say(&format!("update: your own changes ({commits} commit(s) of your own, {} changed or new file(s)) are kept on the branch {name}",
                 changes.lines().count()));
    // 1. The backup commit, made beside the copy (in a temporary index): the folder, its index and
    //    its branch are not touched until a branch holding all of it exists.
    let kept = if changes.is_empty() {
        head.clone()
    } else {
        let temp = git(&["rev-parse", "--git-path", "tfa-keep.index"]).map(|p| repo.join(p)).map_err(|e| format!("git rev-parse: {e}"))?;
        if let Ok(index) = git(&["rev-parse", "--git-path", "index"]) {
            let _ = std::fs::copy(repo.join(index), &temp); // (none yet: git starts an empty one)
        }
        let tgit = |args: &[&str]| {
            let mut all = vec!["-c", "core.longpaths=true"];
            all.extend_from_slice(args);
            git_out_env(repo, &all, &[("GIT_INDEX_FILE", temp.as_os_str())])
        };
        let made = (|| -> Result<String, String> {
            tgit(&["add", "-A"]).map_err(|e| format!("git add: {e}"))?;
            // (update.ps1's own log stays out: an older copy does not ignore it)
            let _ = tgit(&["reset", "-q", "--", "update.log"]);
            // (everything in: nothing untracked or unstaged left beside it)
            let left = tgit(&["status", "--porcelain", "--ignore-submodules=dirty", "--", ".", ":(exclude)update.log"]).map_err(|e| format!("git status: {e}"))?;
            if let Some(l) = left.lines().find(|l| l.starts_with("??") || l.as_bytes().get(1).is_some_and(|c| *c != b' ')) {
                return Err(format!("a file left out: {l}"));
            }
            let tree = tgit(&["write-tree"]).map_err(|e| format!("git write-tree: {e}"))?;
            let mut commit: Vec<&str> = Vec::new();
            // (a commit needs a name: the player's own when git has one)
            if git(&["config", "user.email"]).map(|v| v.is_empty()).unwrap_or(true) {
                commit.extend_from_slice(&["-c", "user.name=Transformers setup", "-c", "user.email=setup@transformers.local"]);
            }
            commit.extend_from_slice(&["commit-tree", &tree, "-p", &head, "-m", "My own changes, kept before an update"]);
            git(&commit).map_err(|e| format!("git commit-tree: {e}"))
        })();
        let _ = std::fs::remove_file(&temp);
        made.map_err(|e| format!("your own changes could not be kept on a branch ({e}): nothing was changed, the update stops"))?
    };
    git(&["branch", &name, &kept])
        .map_err(|e| format!("your own changes could not be kept on a branch (git branch: {e}): nothing was changed, the update stops"))?;
    // From here on all of it is on the branch: a step that fails stops the update, nothing is lost.
    let stopped = |e: String| format!("your own changes are kept on the branch {name}, but the update could not go on ({e}): it stops here");
    // 2. The install's branch back to where it and the repository part (the update moves it on);
    //    its changed files go back to that version (theirs are on the branch).
    git(&["checkout", "-q", "-f", "-B", &branch, &base]).map_err(&stopped)?;
    // 3. The new files out of the way, one by one: exactly the ones on the branch (never a folder,
    //    never an ignored file).
    let untracked = git(&["status", "--porcelain", "-z", "-uall", "--ignore-submodules=dirty", "--", ".", ":(exclude)update.log"]).map_err(&stopped)?;
    for path in untracked.split('\0').filter_map(|e| e.strip_prefix("?? ")) {
        if git(&["cat-file", "-e", &format!("{kept}:{path}")]).is_err() {
            return Err(stopped(format!("{path} is not on the branch: left as it is")));
        }
        std::fs::remove_file(repo.join(path)).map_err(|e| stopped(format!("{path}: {e}")))?;
    }
    Ok(Some(name))
}

/// Is there a newer version on the repository's branch than the one built? (TODO 104)
fn check_updates(repo: &Path) -> Check {
    let mut c = Check { done: true, ..Default::default() };
    let Some(built) = built_commit(repo) else {
        c.error = "this folder's copy of the repository cannot be read".into();
        return c;
    };
    c.current = built.chars().take(7).collect();
    c.current_name = version_at(repo, &built).unwrap_or_default();
    c.date = git_out(repo, &["log", "-1", "--format=%cs", &built]).unwrap_or_default();
    let branch = match git_out(repo, &["rev-parse", "--abbrev-ref", "HEAD"]) {
        Ok(b) if !b.is_empty() && b != "HEAD" => b,
        _ => "main".into(),
    };
    if let Err(e) = git_out(repo, &["fetch", "--quiet", "--no-tags", "origin", &branch]) {
        c.error = if e.contains("could not read Username") || e.contains("terminal prompts disabled") || e.contains("Authentication") {
            format!("the repository asked for a sign-in: run {UPDATE_SCRIPT} once in the install folder (it asks), then check again")
        } else {
            e
        };
        return c;
    }
    let latest = match git_out(repo, &["rev-parse", "--verify", &format!("origin/{branch}")]) {
        Ok(l) => l,
        Err(e) => {
            c.error = e;
            return c;
        }
    };
    c.latest = latest.chars().take(7).collect();
    c.latest_name = version_at(repo, &latest).unwrap_or_default();
    if latest == built || git_out(repo, &["merge-base", "--is-ancestor", &latest, &built]).is_ok() {
        return c;
    }
    c.available = true;
    let range = format!("{built}..{latest}");
    c.count = git_out(repo, &["rev-list", "--count", &range]).ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    for line in git_out(repo, &["log", "--no-merges", "-n", "40", "--format=%h%x09%s", &range]).unwrap_or_default().lines() {
        if let Some((hash, subject)) = line.split_once('\t') {
            if !subject.starts_with("port: sync from the working copy") && !is_version_bump(subject) && c.changes.len() < 15 {
                c.changes.push(format!("{hash}  {subject}"));
            }
        }
    }
    c.forecast = update_forecast(repo, &built, &latest);
    c
}

/// (TODO 425) How much of the game the update rebuilds on this PC, as the install's tools\update_forecast.ps1 says it
/// ("This update rebuilds most of the game, because ...: about 25 min on this PC."); "" when it cannot tell (an install
/// from before the tool, Linux).
fn update_forecast(repo: &Path, from: &str, to: &str) -> String {
    #[cfg(windows)]
    {
        let port = game_folder(repo);
        let script = port.join("tools").join("update_forecast.ps1");
        if !script.exists() {
            return String::new();
        }
        let out = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "RemoteSigned", "-File"])
            .arg(&script)
            .args(["-From", from, "-To", to, "-Text", "-Port"])
            .arg(&port)
            .arg("-Repo")
            .arg(repo)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags_no_window()
            .output();
        return match out {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).lines().map(str::trim).find(|l| l.starts_with("This update ")).unwrap_or("").to_string(),
            _ => String::new(),
        };
    }
    #[cfg(not(windows))]
    {
        let _ = (repo, from, to);
        String::new()
    }
}

/// A picture as a 24-bit BMP (tests: --shot).
fn write_bmp(path: &str, image: &egui::ColorImage) -> std::io::Result<()> {
    let (w, h) = (image.size[0], image.size[1]);
    let row = (w * 3 + 3) & !3;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0]);
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&[1, 0, 24, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&((row * h) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for y in (0..h).rev() {
        let start = out.len();
        for x in 0..w {
            let c = image.pixels[y * w + x];
            out.extend_from_slice(&[c.b(), c.g(), c.r()]);
        }
        out.resize(start + row, 0);
    }
    std::fs::write(path, out)
}

/// Whether a step's last lines say an installer is waiting for Windows' permission (winget's own words).
fn waiting_for_permission(recent_lower: &str) -> bool {
    recent_lower.contains("starting package install")
        || recent_lower.contains("expect a prompt")
        || recent_lower.contains("request to run as administrator")
        || recent_lower.contains("winget install")
        || recent_lower.contains("asks for permission") // (setup.ps1's own steps: the Build Tools, Visual Studio's installer)
}

/// (TODO 438) Whether winget's words say its source (the package list it installs from) is damaged or missing: every
/// winget install then fails the same way. A player's screen (2026-11-18): "Failed when opening source(s); try the 'source
/// reset' command if the problem persists. ... 0x8a15000f : Data required by the source is missing". Keep in step with
/// tools\setup_common.ps1 Test-WingetSourceBroken (setup.ps1's own installs: Python, the Build Tools).
fn winget_source_broken(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    // (TODO 443: the codes also as winget may print them, unsigned: 2316632079 = 0x8a15000f, 2316632132 = 0x8a150044)
    ["0x8a15000f", "0x8a150044", "-1978335217", "-1978335164", "2316632079", "2316632132", "data required by the source is missing", "failed when opening source",
     "failed when searching source", "failed in attempting to update the source", "source reset", "no sources match the given value",
     "no sources are configured"]
        .iter().any(|w| lower.contains(w))
}

/// (TODO 438) Whether a failed winget install calls for the source repair (asked once, after the first try).
fn needs_source_repair(install: &Result<(), String>) -> bool {
    matches!(install, Err(e) if winget_source_broken(e))
}

/// (TODO 438) How the repair of winget's source went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SourceRepair {
    Repaired,
    Declined, // (Windows' permission question declined or unanswered)
    Failed,
}

/// (TODO 438) "winget source reset --force" needs administrator rights: run through Windows' permission question, the same
/// way setup.ps1 runs Visual Studio's installer (Start-Process -Verb RunAs). Its output goes to a file (an elevated
/// program's output cannot be read directly) and is shown in the log. Exit 1223: the permission was not given.
const SOURCE_RESET_PS: &str = concat!(
    "$f = Join-Path $env:TEMP 'tfa_winget_source_reset.txt'; Remove-Item -LiteralPath $f -ErrorAction SilentlyContinue; ",
    "Write-Host \"Repairing winget's package list (winget source reset --force). Windows asks for permission: click Yes\"; ",
    "try { $p = Start-Process -FilePath cmd.exe -ArgumentList ('/c winget source reset --force > \"' + $f + '\" 2>&1') -Verb RunAs -WindowStyle Hidden -Wait -PassThru } ",
    "catch { if ($_.Exception.NativeErrorCode -eq 1223 -or $_.Exception.Message -match 'canceled by the user|cancelled by the user') { ",
    "Write-Host \"winget source reset: Windows' permission was not given\"; exit 1223 }; ",
    "Write-Host \"winget source reset did not start: $($_.Exception.Message)\"; exit 1 }; ",
    "if (Test-Path -LiteralPath $f) { Get-Content -LiteralPath $f | ForEach-Object { Write-Host $_ }; Remove-Item -LiteralPath $f -ErrorAction SilentlyContinue }; ",
    "Write-Host \"winget source reset: exit code $($p.ExitCode)\"; exit $p.ExitCode");

/// (TODO 438) The repair's outcome, from how its PowerShell step ended.
fn source_repair_outcome(r: &Result<(), String>) -> SourceRepair {
    match r {
        Ok(()) => SourceRepair::Repaired,
        Err(e) if e.contains("permission was not given") => SourceRepair::Declined,
        Err(_) => SourceRepair::Failed,
    }
}

/// (TODO 443) Whether an installer's words say the disk was full (ERROR_DISK_FULL 112, ERROR_HANDLE_DISK_FULL 39, as HRESULTs
/// 0x80070070 / 0x80070027, signed or unsigned). Keep in step with tools\setup_common.ps1 Get-InstallFailureMeaning.
fn disk_full(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["0x80070070", "0x80070027", "2147942512", "2147942439", "-2147024784", "-2147024857", "there is not enough space", "disk is full",
     "not enough disk space", "not enough free disk space"]
        .iter().any(|w| lower.contains(w))
        || lower.lines().any(|l| l.trim_end().ends_with("exit code: 112") || l.trim_end().ends_with("exit code: 39"))
}

/// (TODO 1173) The ways to get Git, in the order install_git tries them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GitWay {
    Winget,
    SourceReset, // (TODO 438: winget's package list repaired, then winget once more)
    WingetAgain,
    Direct, // (its makers' own installer, without winget)
}

impl GitWay {
    /// What the window says while it runs.
    fn detail(self) -> &'static str {
        match self {
            GitWay::Winget => "installing Git (winget)",
            GitWay::SourceReset => "repairing winget's package list: Windows asks for permission, click Yes",
            GitWay::WingetAgain => "installing Git (winget, once more after the repair)",
            GitWay::Direct => "winget could not install Git: downloading it from its makers instead",
        }
    }
}

/// Git installed: with winget, else with its makers' own installer. `attempt` runs one way and says how it went and
/// whether Git is there now. (winget's exit code does not decide: "already installed, no newer version" is an error code
/// too - a player's setup stopped on it.) `cancelled`: the player pressed Cancel, nothing else is started.
fn install_git(mut attempt: impl FnMut(GitWay) -> (Result<(), String>, bool), cancelled: impl Fn() -> bool) -> Result<(), String> {
    let (mut r, mut there) = attempt(GitWay::Winget);
    // (TODO 438) winget's source (its package list) damaged: every winget install fails the same way. Repaired once
    // ("winget source reset --force", Windows asks for permission), then the install once more.
    let mut repair = None;
    if !there && !cancelled() && needs_source_repair(&r) {
        let outcome = source_repair_outcome(&attempt(GitWay::SourceReset).0);
        if outcome == SourceRepair::Repaired && !cancelled() {
            (r, there) = attempt(GitWay::WingetAgain);
        }
        repair = Some(outcome);
    }
    // (TODO 1173) Still no Git, whatever winget's reason (no winget, a list that cannot be updated, an empty download):
    // Git's own installer from its makers, as setup.ps1 does it for Python and the Build Tools.
    let mut direct = None;
    if !there && !cancelled() && git_direct_wanted(&r, repair) {
        let (d, now) = attempt(GitWay::Direct);
        there = now;
        direct = Some(d);
    }
    if there {
        return Ok(());
    }
    if cancelled() {
        return Err("Cancelled.".into());
    }
    let winget = r.err().unwrap_or_default();
    match direct {
        // (what to do comes first: the programs' own lines can be longer than the window's text field)
        Some(Err(d)) if !d.contains(GIT_DIRECT_NOT_ARM) => {
            let before = if winget.is_empty() { String::new() } else { format!("\n\nwinget, before that:\n{winget}") };
            Err(format!("{}\n\n{d}{before}", git_direct_failure_text(&d)))
        }
        Some(Ok(())) => Err("Git was installed but is not found: restart the setup".into()),
        _ if winget.is_empty() => Err("Git was installed but is not found: restart the setup".into()),
        _ => Err(format!("{winget}\n\n{}", git_failure_text(&winget, repair))),
    }
}

/// (TODO 1173) Whether Git's own installer is tried after winget: always, but not when Windows' question was answered with
/// No (it would only ask again) and not on a full disk (it would fail the same way). Both have their own text.
fn git_direct_wanted(install: &Result<(), String>, repair: Option<SourceRepair>) -> bool {
    repair != Some(SourceRepair::Declined) && !matches!(install, Err(e) if permission_refused(e) || disk_full(e))
}

/// Whether an installer's words say Windows' permission question was answered with No or closed itself unanswered.
fn permission_refused(text: &str) -> bool {
    // (exit code 2: Git's installer when Windows' question was declined or closed itself unanswered - the ThinkPad test)
    let lower = text.to_ascii_lowercase();
    lower.contains("you cancelled the installation")
        || lower.lines().any(|l| ["exit code: 2", "exit code: 1223", "exit code: 1602"].iter().any(|c| l.trim_end().ends_with(c)))
}

/// (TODO 1173) Whether the words of winget, or of the direct way below, say the download itself failed. A player's screen
/// (2026-12-23): "Downloaded zero byte installer; ensure that your network connection is working properly." (0x8a150086
/// that, 0x8a150008 "Downloading installer failed", 0x8a15002e a cut download, 0x80072e.. / 0x80072f.. / 0x801901..
/// Windows' own network errors.) Keep in step with tools\setup_common.ps1 Test-DownloadFailed.
fn download_failed(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["zero byte installer", "download request status is not success", "internetopenurl() failed", "the download failed", "0x8a150086", "0x8a150008",
     "0x8a15002e", "-1978335098", "-1978335224", "-1978335186", "2316632198", "2316632072", "2316632110", "0x80072e", "0x80072f", "0x801901"]
        .iter().any(|w| lower.contains(w))
}

/// (TODO 1173) Git for Windows' own installer, from its makers' releases on GitHub. One fixed version, as setup.ps1 does it
/// for Python: old releases stay online, and this file's signature was looked at (signed by the maker of Git for Windows,
/// Johannes Schindelin). A newer version: check its signer first.
const GIT_DIRECT_URL: &str = "https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/Git-2.56.1.2-64-bit.exe";
const GIT_DIRECT_NOT_ARM: &str = "Git directly: not on this processor (ARM64)";

/// (TODO 1173) Git's own installer downloaded, checked (not empty, a valid Authenticode signature by its maker) and run with
/// its quiet options, the way setup.ps1 does it for Python and the Build Tools (tools\setup_common.ps1 Invoke-DirectInstall).
/// Anything else that arrives - a proxy's page, a changed file - is deleted, never run. ARM64 PCs: not done (the file is the
/// x64 one). `start` false: all of it but the start (TF_SETUP_TEST_GIT). Its last line says what went wrong.
fn git_direct_ps(url: &str, start: bool) -> String {
    let script = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$url = '@URL@'
$dest = Join-Path $env:TEMP "tfa_git_$PID.exe"
$options = '/SP- /VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
function Stop-Git([string]$Line, [int]$Code = 1) { Remove-Item -LiteralPath $dest -ErrorAction SilentlyContinue; Write-Host $Line; exit $Code }
if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { Stop-Git '@NOTARM@' }
Write-Host "Downloading Git from its makers, without winget (about 72 MB): $url"
try {
    # (an older Windows 10 may not offer TLS 1.2 by itself; 0 = Windows decides)
    $tls = [Net.ServicePointManager]::SecurityProtocol
    if ([int]$tls -ne 0) { [Net.ServicePointManager]::SecurityProtocol = $tls -bor [Net.SecurityProtocolType]::Tls12 }
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $dest
    if ((Get-Item -LiteralPath $dest).Length -eq 0) { throw 'the file came empty (zero bytes)' }
} catch {
    $why = $_.Exception.GetBaseException()
    Stop-Git ('Git directly: the download failed: {0} (0x{1:X8})' -f $why.Message, $why.HResult)
}
$sig = Get-AuthenticodeSignature -LiteralPath $dest
$by = "$($sig.SignerCertificate.Subject)"
if ($sig.Status -ne 'Valid' -or $by -notmatch '(^|, )CN=Johannes Schindelin(,|$)') {
    Stop-Git "Git directly: the signature is not right, not run ($($sig.Status); signed by: $(if ($by) { $by } else { 'nobody' }))"
}
if (-not $@START@) { Stop-Git "Git directly: signature $($sig.Status), $by. Not started (testing aid): $dest $options" }
Write-Host "Installing Git (signed by its maker, Johannes Schindelin). Windows asks for permission: click Yes"
try { $p = Start-Process -FilePath $dest -ArgumentList $options -Verb RunAs -Wait -PassThru } catch {
    if ($_.Exception.NativeErrorCode -eq 1223 -or $_.Exception.Message -match 'canceled by the user|cancelled by the user') {
        Stop-Git 'Installer failed with exit code: 1223' 1223
    }
    Stop-Git "Git directly: the installer did not start: $($_.Exception.Message)"
}
if ($p.ExitCode -ne 0) { Stop-Git "Installer failed with exit code: $($p.ExitCode)" $p.ExitCode }
Stop-Git "Git's installer finished" 0
"#;
    script.replace("@URL@", url).replace("@NOTARM@", GIT_DIRECT_NOT_ARM).replace("@START@", if start { "true" } else { "false" })
}

const GIT_BY_HAND: &str = "Or install Git by hand: https://git-scm.com/download/win (keep the default choices), then run the setup again.";

/// (TODO 1173) What to do when the download itself failed: said as that, not as a damaged package list.
fn git_download_text() -> String {
    format!("Git could not be downloaded: something between this PC and github.com stops the download. Things to check, then run the setup again:\n\
             - the internet connection: does https://github.com open in your browser?\n\
             - a VPN or a proxy: switch it off while the setup runs.\n\
             - an antivirus or a firewall: it may block programs that are downloaded (look in its history, and allow the setup there).\n\
             {GIT_BY_HAND}\nThe game's code comes from github.com too, so the setup needs that address either way.")
}

/// (TODO 1173) What to do when the direct way failed as well, from its last lines.
fn git_direct_failure_text(d: &str) -> String {
    if permission_refused(d) || disk_full(d) || download_failed(d) {
        git_failure_text(d, None)
    } else if d.contains("the signature is not right") {
        format!("What was downloaded is not Git's installer as its makers signed it, so the setup did not run it. A proxy, a VPN or an \
                 antivirus may have put something else in its place, or Windows could not check the signature (Windows Update switched off \
                 for long). Switch a VPN or proxy off, then run the setup again.\n{GIT_BY_HAND}")
    } else {
        format!("winget could not install Git, and Git's own installer stopped too (its lines are below). Check that Windows' drive has \
                 1 GB free and that no antivirus blocks it, then run the setup again.\n{GIT_BY_HAND}")
    }
}

/// What to do when Git could not be installed, from what winget said (`e`: its last lines, or why it did not start) and
/// how the repair of winget's source went, if one was tried.
fn git_failure_text(e: &str, repair: Option<SourceRepair>) -> String {
    let lower = e.to_ascii_lowercase();
    let by_hand = GIT_BY_HAND;
    // (TODO 1173: before the package list: a player whose downloads all came empty was told his list was damaged)
    if repair != Some(SourceRepair::Declined) && download_failed(e) && !disk_full(e) {
        return git_download_text();
    }
    // (TODO 438) winget's package list damaged, and the setup's own repair declined or no help
    if repair == Some(SourceRepair::Declined) || winget_source_broken(e) {
        let tried = match repair {
            Some(SourceRepair::Declined) => "The setup tried to repair it, but Windows' permission was not given: run the setup again and click Yes. Or repair it yourself: ",
            Some(SourceRepair::Repaired) | Some(SourceRepair::Failed) => "The setup's own repair did not help. To repair it yourself: ",
            None => "To repair it: ",
        };
        return format!("Windows' package manager (winget) has a damaged package list, so the setup cannot install Git with it.\n{tried}\
                        right-click the Start button, open 'Terminal (Admin)' (or 'Windows PowerShell (Admin)'), run: winget source reset --force , \
                        then run the setup again.\n{by_hand}\nPython and the Visual Studio Build Tools come next; to install them by hand \
                        too: https://www.python.org/downloads/windows/ (tick 'Add python.exe to PATH') and \
                        https://visualstudio.microsoft.com/visual-cpp-build-tools/ (tick 'Desktop development with C++').");
    }
    // (TODO 443) the disk full: ERROR_DISK_FULL as an HRESULT, 0x80070070 = 2147942512 (winget prints it unsigned) = -2147024784
    if disk_full(e) {
        return format!("Not enough free disk space on Windows' drive. Git needs about 0.5 GB there, and Microsoft's C++ Build Tools, \
                        which come next, about 7 GB, even when the game goes on another drive. Free some space on it (Windows Settings > \
                        System > Storage, or Disk Cleanup), then run the setup again: finished steps are kept.\n{by_hand}");
    }
    if permission_refused(e) {
        format!("Windows asked for permission to install Git and nobody answered (or No was chosen). The question may show only as \
                 a flashing shield button in the taskbar, and it closes by itself after about 2 minutes. Run the setup again and click Yes.\n{by_hand}")
    } else if lower.contains("winget could not be started") {
        format!("winget (Windows' package manager) is not on this PC, so the setup cannot install the tools for you. Install or \
                 update 'App Installer' from the Microsoft Store (https://apps.microsoft.com/detail/9NBLGGH4NNS1) and run the setup again.\n{by_hand}")
    } else {
        format!("Git could not be installed or found.\n{by_hand}")
    }
}

#[cfg(windows)]
fn has(path_env: &str, exe: &str) -> bool {
    path_env.split(';').any(|d| !d.is_empty() && Path::new(d).join(format!("{exe}.exe")).exists())
}

#[cfg(not(windows))]
fn has(path_env: &str, exe: &str) -> bool {
    path_env.split(':').any(|d| !d.is_empty() && Path::new(d).join(exe).is_file())
}

/// PATH plus the folder of an installed Git that is not on it (the usual install folders), if any.
fn with_git_dir(path_env: &str) -> String {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for var in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Ok(v) = std::env::var(var) {
            dirs.push(Path::new(&v).join("Git").join("cmd"));
        }
    }
    if let Ok(v) = std::env::var("LOCALAPPDATA") {
        dirs.push(Path::new(&v).join("Programs").join("Git").join("cmd"));
    }
    match dirs.into_iter().find(|d| d.join("git.exe").exists()) {
        Some(d) => format!("{};{path_env}", d.display()),
        None => path_env.to_string(),
    }
}

/// Windows' own folders added to a PATH that lacks them (at its end: the player's order stays). A player's PC had a PATH
/// without them and the setup stopped at once: "powershell could not be started: program not found" (2026-11-09);
/// setup.ps1 also runs cmd and winget, which need System32.
#[cfg(not(windows))]
fn with_system_dirs(path: &str) -> String {
    path.to_string()
}

#[cfg(windows)]
fn with_system_dirs(path: &str) -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let mut out = path.trim_end_matches(';').to_string();
    for dir in [format!(r"{root}\System32"), root.clone(), format!(r"{root}\System32\Wbem"),
                format!(r"{root}\System32\WindowsPowerShell\v1.0")] {
        if !out.split(';').any(|p| p.trim().trim_end_matches('\\').eq_ignore_ascii_case(&dir)) {
            if !out.is_empty() { out.push(';'); }
            out.push_str(&dir);
        }
    }
    out
}

/// The program to start: Windows PowerShell by its full path (found even when PATH lacks its folder), else the name.
fn program(exe: &str) -> PathBuf {
    if exe.eq_ignore_ascii_case("powershell") {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let full = PathBuf::from(format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"));
        if full.is_file() {
            return full;
        }
    }
    PathBuf::from(exe)
}

/// PATH as the registry has it now (programs installed meanwhile), plus what we had.
/// (Windows) PATH as the registry has it now (Machine + User) first, then this process's own entries it lacks (a
/// folder the starting program added), each folder once; then an installed Git's folder when none of them has git.
#[cfg(windows)]
fn refreshed_path(registry: &str, old: &str) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<&str> = Vec::new();
    for d in registry.split(';').chain(old.split(';')) {
        let key = d.trim().trim_end_matches('\\').to_ascii_lowercase();
        if key.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(d.trim());
    }
    let path = out.join(";");
    if has(&path, "git") { path } else { with_git_dir(&path) }
}

fn fresh_path(old: &str) -> String {
    let now = winapi::registry_path();
    if now.is_empty() { old.to_string() } else { format!("{now};{old}") }
}

/// Starts the game (what Play.bat does): settings.ini made from settings.example.ini on the first
/// start, then the game's exe in the game's folder.
fn play(repo: &Path) {
    // (TODO 371) A start Windows refuses ends within seconds with its code: watched for a minute, then said plainly.
    if let Some(child) = start_game(repo) {
        std::thread::spawn(move || watch_start(child));
    }
}

/// (TODO 371) The caption of the message a refused start gets.
pub(crate) const BLOCKED_CAPTION: &str = "Transformers Armada: Windows blocked the game";

/// (TODO 371) What to tell a player when Windows refused the game or a file it loads: Windows 11's Smart App Control
/// (it lets run only what is signed or what Microsoft's cloud already knows; the game is built on the player's PC, so
/// its files are new to it) or a file that is missing or refused. `code`: the game's exit code (0xC0E90002 a policy
/// refusal, 0xC0000428 a refused signature, 0xC0000135 / 0xC000012F / 0xC0000142 the loader's), or 4551, the start's
/// own error when the game's exe itself is refused. None: not one of these.
pub(crate) fn blocked_start_text(code: i32) -> Option<String> {
    const POLICY_VIOLATION: i32 = 0xC0E9_0002u32 as i32;
    const INVALID_IMAGE_HASH: i32 = 0xC000_0428u32 as i32;
    const DLL_NOT_FOUND: i32 = 0xC000_0135u32 as i32;
    const BAD_IMAGE: i32 = 0xC000_012Fu32 as i32;
    const DLL_INIT_FAILED: i32 = 0xC000_0142u32 as i32;
    const ERROR_POLICY_VIOLATION: i32 = 4551;
    let switch = "To play, turn it off: Windows Security > App & browser control > Smart App Control settings > Off. \
                  On some Windows 11 versions it cannot be turned back on without resetting Windows.";
    let events = "To see which files it blocked: Event Viewer > Applications and Services Logs > Microsoft > Windows > \
                  CodeIntegrity > Operational, event 3077.";
    match code {
        POLICY_VIOLATION | INVALID_IMAGE_HASH | ERROR_POLICY_VIOLATION => Some(format!(
            "Windows' Smart App Control blocked the game, or a file it loads, from starting. It lets only programs \
             Microsoft already knows run, and this game is built on your PC, so its files are new to it. Nothing is \
             damaged.\n\n{events}\n\n{switch}")),
        DLL_NOT_FOUND | BAD_IMAGE | DLL_INIT_FAILED => {
            let sac = if winapi::smart_app_control_state() == Some(1) {
                format!(" Smart App Control is on on this PC and may have refused it. {events} {switch}")
            } else {
                String::new()
            };
            Some(format!(
                "The game could not start: Windows did not load one of its files (code 0x{:08X}). If Windows Security's \
                 Protection history lists one of the game's files, restore it; running the setup again puts missing files \
                 back.{sac}", code as u32))
        }
        _ => None,
    }
}

/// (TODO 371) A started game watched for a minute: refused by Windows, it ends at once with one of the codes above.
fn watch_start(mut child: std::process::Child) {
    for _ in 0..240 {
        match child.try_wait() {
            Ok(Some(status)) => {
                if let Some(text) = status.code().and_then(blocked_start_text) {
                    winapi::message_box(BLOCKED_CAPTION, &text);
                }
                return;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(250)),
            Err(_) => return,
        }
    }
}

fn start_game(repo: &Path) -> Option<std::process::Child> {
    let game = game_folder(repo);
    let settings = game.join("settings.ini");
    let example = game.join("settings.example.ini");
    // (TODO 279: with the install's folders moved its settings.ini is the one in use - none made in the checkout)
    let moved = repo.parent().is_some_and(|f| layout_of(f) == 2 && f.join("settings.ini").exists());
    if !moved && !settings.exists() && example.exists() {
        let _ = std::fs::copy(&example, &settings);
    }
    let mut command = Command::new(game_exe(repo));
    command.current_dir(&game);
    // (Windows: never a console window beside the game - the game is a windows program now, and a console one built
    // before that, still in place when a build failed, gets none either; its log goes to logs\play_*.err / .out)
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    match command.spawn() {
        Ok(child) => Some(child),
        Err(error) => {
            // (TODO 371: the game's exe itself refused - os error 4551)
            if let Some(text) = error.raw_os_error().and_then(blocked_start_text) {
                winapi::message_box(BLOCKED_CAPTION, &text);
            }
            None
        }
    }
}

/// (TODO 276) The game started for a launcher - Steam's non-Steam game, Quiver, a shortcut - and waited for: the
/// setup's process lives as long as the game, and as long as a game the game started again itself (a setting's
/// restart), so Steam shows the player in game for the whole session and keeps its overlay and Steam Input on it.
/// (Before, the setup ended at once: to Steam the game had closed as soon as it opened.) No window: nothing shows.
fn play_and_wait(repo: &Path) {
    let Some(child) = start_game(repo) else { return };
    let tree = winapi::ProcessTree::new(&child, false);
    // (TODO 371: refused by Windows - said plainly, as nothing else shows for a launcher's start)
    if let Some(text) = winapi::wait_for_exit(child.id()).and_then(blocked_start_text) {
        winapi::message_box(BLOCKED_CAPTION, &text);
    }
    loop {
        let left: Vec<u32> = tree.processes().into_iter().filter(|&pid| !winapi::is_console_host(pid)).collect();
        if left.is_empty() {
            break;
        }
        for pid in left {
            let _ = tree.wait_for_member(pid); // (TODO 370: never a stranger that was given a member's id)
        }
    }
}

// ------------------------------------------------------------------------------------------------
// The window.

/// (TODO 303) How often the window is drawn again while a step runs or the update check waits: the steps' texts, the
/// seconds and the progress bar follow at this pace. (The mouse and the keys still draw it at once.)
const TICK: std::time::Duration = std::time::Duration::from_millis(500);

/// (TODO 303) The running mark: a quarter arc moved an eighth of a turn each TICK. egui's Spinner asks for a new frame
/// every frame (it turns smoothly), so the window was drawn at the screen's refresh rate for the whole build - about
/// 14% of one core on a fast PC, for a few lines of text.
fn ticking_spinner(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    use std::f64::consts::TAU;
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5 - 1.5;
    let p = ui.painter();
    p.circle_stroke(c, r, Stroke::new(2.0, color.gamma_multiply(0.25)));
    let start = (ui.input(|i| i.time) / TICK.as_secs_f64()).floor() * TAU / 8.0;
    let points: Vec<egui::Pos2> = (0..=12)
        .map(|k| {
            let a = start + k as f64 * (TAU / 4.0) / 12.0;
            c + Vec2::new(a.cos() as f32, a.sin() as f32) * r
        })
        .collect();
    p.add(egui::Shape::line(points, Stroke::new(2.5, color)));
}

fn status_icon(ui: &mut egui::Ui, status: Status) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
    let c = rect.center();
    let p = ui.painter();
    match status {
        Status::Active => {
            ticking_spinner(ui, rect, ACCENT);
        }
        Status::Done => {
            p.circle_stroke(c, 9.5, Stroke::new(2.0, GOOD));
            p.line_segment([c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.0, 4.0)], Stroke::new(2.0, GOOD));
            p.line_segment([c + Vec2::new(-1.0, 4.0), c + Vec2::new(5.0, -3.5)], Stroke::new(2.0, GOOD));
        }
        Status::Failed => {
            p.circle_stroke(c, 9.5, Stroke::new(2.0, BAD));
            p.line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], Stroke::new(2.0, BAD));
            p.line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(-4.0, 4.0)], Stroke::new(2.0, BAD));
        }
        Status::Pending | Status::Skipped => {
            p.circle_stroke(c, 9.5, Stroke::new(1.5, DIM));
        }
    }
}

fn pick_iso(target: &mut String, title: &str) {
    #[cfg(windows)]
    let picked = rfd::FileDialog::new().set_title(title).add_filter("Disc image", &["iso"]).pick_file();
    #[cfg(not(windows))]
    let picked = winapi::pick_file(title); // (the desktop's own dialog: KDE's, GNOME's)
    if let Some(f) = picked {
        *target = f.to_string_lossy().to_string();
    }
}

fn pick_folder(title: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    return rfd::FileDialog::new().set_title(title).pick_folder();
    #[cfg(not(windows))]
    return winapi::pick_folder(title);
}

fn file_row(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str, pick: impl FnOnce(&mut String)) {
    ui.label(RichText::new(label).strong());
    ui.horizontal(|ui| {
        ui.add_sized([ui.available_width() - 90.0, 28.0], egui::TextEdit::singleline(value).hint_text(hint));
        if ui.add_sized([80.0, 28.0], egui::Button::new("Browse…")).clicked() {
            pick(value);
        }
    });
    ui.add_space(10.0);
}

impl eframe::App for App {
    // (TODO 289) Closing the window ends the running step, as before; only a setup that dies (a graphics driver
    // reset took one) leaves it running - to finish on its own, followed by the setup started again.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.play {
            self.cancel(); // (the game's own "Update now" goes on without the window, as before)
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        frame_watch::frame(); // (TODO 421: TF_SETUP_FRAMELOG)
        self.poll();
        if self.phase == Phase::Running || self.check_rx.is_some() || self.found_rx.is_some() || self.leftovers_rx.is_some() || self.clean_rx.is_some()
            || self.compact.notes_rx.is_some()
        {
            ui.ctx().request_repaint_after(TICK); // (TODO 303: was every 100 ms, and every frame for the Spinner)
        }
        // (the update done and the game starting - this window goes after a moment)
        if self.play_started && self.phase == Phase::Done(true) {
            // (TODO 451: the small window a little sooner - the game is in front by then)
            let after = if self.compact.on { 3 } else { 5 };
            if self.done_at.is_some_and(|t| t.elapsed().as_secs() >= after) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        if let Some(path) = self.shot.clone() {
            // (tests: the window's picture, a second after the check answered or the update ended)
            // (the plan's "already installed" and the build's leftovers are found on threads: the picture waits for them)
            let settled = (self.phase == Phase::Installed && self.check.done && self.leftovers_rx.is_none())
                || matches!(self.phase, Phase::Done(_))
                || (self.phase == Phase::Form && self.found_rx.is_none())
                || (self.compact.demo.is_some() && self.compact.notes_rx.is_none());
            if settled && self.settled_at.is_none() {
                self.settled_at = Some(Instant::now());
            }
            let state = *self.shot_state.lock().unwrap();
            if state == 0 && self.settled_at.is_some_and(|t| t.elapsed().as_millis() >= 1000) {
                *self.shot_state.lock().unwrap() = 1;
                let done = self.shot_state.clone();
                ui.ctx().request_screenshot(move |image| {
                    let _ = write_bmp(&path, &image);
                    *done.lock().unwrap() = 2;
                });
            }
            if state == 2 {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        // (TODO 451) the game's update in the small window
        if self.compact.on {
            egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(0.0)).show(ui, |ui| compact::view(self, ui));
            return;
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(0x15, 0x17, 0x1C)).inner_margin(28.0)).show(ui, |ui| {
            match self.phase {
                Phase::Form => self.form(ui),
                Phase::Installed => self.installed_view(ui),
                _ => self.progress_view(ui),
            }
        });
    }
}

impl App {
    /// (TODO 426) "Start the game when the update is done", saved at once (the update script reads it when it ends).
    fn start_game_checkbox(&mut self, ui: &mut egui::Ui) {
        if ui.checkbox(&mut self.start_game, "Start the game when the update is done")
            .on_hover_text("Untick it to leave the update running (overnight, say): it ends on \"Update done\" and the game stays closed. Remembered for the next updates.")
            .changed()
        {
            self.choice_note = match set_start_game_after_update(&self.repo(), self.start_game) {
                Ok(()) => String::new(),
                Err(e) => e,
            };
        }
        if !self.choice_note.is_empty() {
            ui.label(RichText::new(&self.choice_note).color(BAD).small());
        }
    }

    fn installed_view(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Transformers Armada - PC version").size(26.0).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.label(RichText::new(format!("Installed in {}", self.folder)).color(DIM));
        let unfinished = Path::new(&self.folder).join(UNFINISHED_MARK).exists();
        if unfinished {
            ui.add_space(8.0);
            ui.label(RichText::new("The setup did not finish last time. Press \"Finish the setup\" to carry on: finished steps are kept.")
                .color(Color32::from_rgb(240, 180, 0)));
            // (TODO 310) where it stopped, from the steps' own record (it survives the PC going off)
            if let Some(last) = last_step(Path::new(&self.folder)) {
                ui.label(RichText::new(format!("It stopped at: {last}")).color(DIM).small());
            }
        }
        ui.add_space(20.0);
        let c = self.check.clone();
        if !c.current.is_empty() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Your version: {}", c.current_text())).size(15.0).color(Color32::WHITE));
                if !c.current_name.is_empty() {
                    // (the commit's code, small: for support)
                    ui.label(RichText::new(&c.current).color(DIM).small());
                }
            });
            ui.add_space(8.0);
        }
        if self.check_rx.is_some() {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                ticking_spinner(ui, rect, ACCENT);
                ui.label(RichText::new("Checking for updates...").color(DIM));
            });
        } else if !c.error.is_empty() {
            ui.label(RichText::new(format!("Could not check for updates: {}", c.error)).color(BAD));
        } else if c.available {
            let n = if c.count == 1 { "1 change".to_string() } else { format!("{} changes", c.count) };
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("A new version is available: {} ({n})", c.latest_text())).size(17.0).color(ACCENT));
                if !c.latest_name.is_empty() {
                    ui.label(RichText::new(&c.latest).color(DIM).small());
                }
            });
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for line in &c.changes {
                    ui.label(RichText::new(line).color(DIM));
                }
            });
            ui.add_space(6.0);
            let kept = if self.mods { "Your mods, their on / off choices, your settings and saves are kept." } else { "Your settings and saves are kept." };
            // (TODO 425) how much the update rebuilds here, when the install's tools can say it (update_forecast.ps1)
            if c.forecast.is_empty() {
                ui.label(RichText::new(format!("Updating rebuilds the game on this PC (a few minutes). {kept}")).color(DIM).small());
            } else {
                let colour = if c.forecast.contains(" most of the game") { WARN } else { DIM };
                ui.label(RichText::new(&c.forecast).color(colour));
                ui.label(RichText::new(kept).color(DIM).small());
            }
            // (TODO 426) the choice only matters when the game asked for the update (option 1: the setup's own button never starts it)
            if self.play {
                ui.add_space(4.0);
                self.start_game_checkbox(ui);
            }
        } else if c.done {
            ui.label(RichText::new("Up to date.").size(17.0).color(GOOD));
        }
        // (PR #20) The HD textures preset, for an install that has a set: saved with the update (whose HD step shrinks
        // or makes what it needs), or applied at once in the maker's own window when there is no update.
        let has_set = self.hd_set_gb.is_some();
        if has_set {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("HD texture preset");
                let gpu = self.gpu.as_ref();
                let text = |q: HdQuality| format!("{}  ({})", q.label(), q.estimate(gpu));
                egui::ComboBox::from_id_salt("hd_quality_update")
                    .width(240.0)
                    .selected_text(text(self.hd_quality))
                    .show_ui(ui, |ui| {
                        for q in HdQuality::ALL {
                            ui.selectable_value(&mut self.hd_quality, q, text(q)).on_hover_text(q.hover());
                        }
                    })
                    .response
                    .on_hover_text(self.hd_quality.hover());
                if self.hd_saved != Some(self.hd_quality) && !c.available
                    && ui.button("Apply").on_hover_text("Saved, and made in a small window of its own: larger images are shrunk (no graphics card needed), the ones this preset needs larger are made").clicked()
                {
                    self.hd_note = match self.save_hd_quality().and_then(|_| start_hd_maker(&self.repo())) {
                        Ok(()) => "Being made in a small window of its own. You can play meanwhile; restart the game once it is done.".into(),
                        Err(e) => e,
                    };
                }
            });
            let mut line = format!("Your HD set now: {:.1} GB.", self.hd_set_gb.unwrap_or(0.0));
            if self.hd_saved != Some(self.hd_quality) && c.available {
                line.push_str(" The new preset is applied with the update.");
            } else if !self.hd_note.is_empty() {
                line = self.hd_note.clone();
            }
            ui.label(RichText::new(line).color(DIM).small());
        }
        // (TODO 439) the build's leftovers, when there are any (not while an update is on offer: it brings them back)
        if !c.available {
            ui.add_space(12.0);
            self.cleanup_view(ui);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
            ui.horizontal(|ui| {
                if c.available && self.check_rx.is_none() && ui.add_sized([150.0, 40.0], egui::Button::new(RichText::new("Update").size(16.0)).fill(ACCENT)).clicked() {
                    // (the update's HD step reads it; an update that does not touch the HD tools runs it for a new preset)
                    if has_set && self.hd_saved != Some(self.hd_quality) {
                        if let Err(e) = self.save_hd_quality() {
                            self.hd_note = e;
                        }
                    }
                    self.start_update();
                }
                if ui.add_sized([150.0, 40.0], egui::Button::new("Play")).clicked() {
                    play(&self.repo());
                }
                if ui.add_enabled(self.check_rx.is_none(), egui::Button::new("Check again").min_size(Vec2::new(150.0, 40.0))).clicked() {
                    self.start_check();
                }
                let again = if unfinished {
                    egui::Button::new(RichText::new("Finish the setup").size(16.0)).fill(ACCENT)
                } else {
                    egui::Button::new("Set up again...")
                };
                if ui.add_sized([150.0, 40.0], again).on_hover_text("The setup form: other discs, the HD textures").clicked() {
                    self.phase = Phase::Form;
                }
            });
        });
    }

    fn form(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Transformers Armada - PC version").size(26.0).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.label(RichText::new("Built on your PC from your own disc: nothing of the game is downloaded.").color(DIM));
        ui.add_space(20.0);

        file_row(ui, "Transformers disc image", &mut self.retail, "USA SLUS-20668 or Europe SLES-52388, .iso", |v| pick_iso(v, "Transformers disc image"));
        let retail_note = match std::fs::metadata(&self.retail) {
            Ok(m) if m.len() == USA_ISO_SIZE => Some(("the USA release (its checksum is checked by the setup)", GOOD)),
            Ok(m) if m.len() == PAL_ISO_SIZE => Some(("the European release (SLES-52388): experimental, the game is made for the USA disc", GOOD)),
            Ok(_) => Some(("not the size of the USA release (SLUS-20668) or the European one (SLES-52388): only those discs work", BAD)),
            Err(_) if !self.retail.is_empty() => Some(("file not found", BAD)),
            Err(_) => None,
        };
        if let Some((t, c)) = retail_note {
            ui.label(RichText::new(t).color(c));
            ui.add_space(8.0);
        }
        if self.mods {
            ui.label(RichText::new("Prototype disc image (optional)").strong());
            ui.horizontal(|ui| {
                ui.add_sized([ui.available_width() - 180.0, 28.0],
                    egui::TextEdit::singleline(&mut self.prototype).hint_text("Nov 2003 prototype (PS2 ALPHA 3944B), for the jet bike"));
                if ui.add_sized([80.0, 28.0], egui::Button::new("Browse…")).clicked() {
                    pick_iso(&mut self.prototype, "Prototype disc image");
                }
                // (or the small copy of it that the mods' make_prototype_extract.py makes)
                if ui.add_sized([80.0, 28.0], egui::Button::new("Folder…")).on_hover_text("The small copy made by make_prototype_extract.py").clicked() {
                    if let Some(f) = pick_folder("Prototype files folder") {
                        self.prototype = f.to_string_lossy().to_string();
                    }
                }
            });
        }
        ui.add_space(10.0);
        file_row(ui, "Install folder", &mut self.folder, "", |v| {
            if let Some(f) = pick_folder("Install folder") {
                *v = f.to_string_lossy().to_string();
            }
        });
        if self.installed() {
            ui.horizontal(|ui| {
                ui.label(RichText::new("The game is installed in this folder.").color(GOOD));
                if ui.button("Its version and updates").clicked() {
                    self.phase = Phase::Installed;
                    self.start_check();
                }
            });
            ui.add_space(6.0);
        }
        if self.low_end {
            ui.add_enabled(false, egui::Checkbox::new(&mut self.hd, "HD textures"));
            ui.label(RichText::new("Your graphics are built-in, so HD textures are off to keep the game smooth.").color(DIM).small());
        } else {
            ui.checkbox(&mut self.hd, "HD textures (recommended; made on your graphics card, you can play meanwhile)");
        }
        if self.hd {
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label("Texture preset");
                let gpu = self.gpu.as_ref();
                let text = |q: HdQuality| format!("{}  ({})", q.label(), q.estimate(gpu));
                egui::ComboBox::from_id_salt("hd_quality")
                    .width(240.0)
                    .selected_text(text(self.hd_quality))
                    .show_ui(ui, |ui| {
                        for q in HdQuality::ALL {
                            ui.selectable_value(&mut self.hd_quality, q, text(q)).on_hover_text(q.hover());
                        }
                    })
                    .response
                    .on_hover_text(self.hd_quality.hover());
            });
            if let Some((name, vram)) = &self.gpu {
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    let pick = suggest_quality(name, *vram).label();
                    ui.label(RichText::new(format!("suggested for your {name}: {pick}")).color(DIM).small());
                });
            }
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.checkbox(&mut self.hd_while_playing, "Keep making HD textures while I play").on_hover_text(
                    "Off: they wait while the game runs and carry on when you close it. On: they carry on, and the game runs a little slower meanwhile.");
            });
        }
        // (TODO 310) Not only the HD textures: the build too (a player's PC reset with 8 BIOS beeps near the end of the last bar)
        ui.checkbox(&mut self.hd_gentle, "Go easy on my PC (slower)").on_hover_text(
            "For a PC that restarts, freezes or overheats while it is set up or updated: the build uses half the processor at a lower priority, and the HD textures are made in short bursts with rests, never at full power for minutes. Takes about twice as long.");
        #[cfg(not(windows))]
        winapi::steam_checkbox(ui);
        ui.add_space(6.0);
        self.plan_view(ui);

        let ready = matches!(retail_note, Some((_, c)) if c == GOOD) && !self.folder.trim().is_empty();
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
            if ui.add_enabled_ui(ready, |ui| ui.add_sized([150.0, 40.0], egui::Button::new(RichText::new("Install").size(16.0)).fill(ACCENT))).inner.clicked() {
                self.start();
            }
        });
    }

    /// (TODO 439) The plan, before anything runs: each program, why, its size, already installed or not; the game, the HD
    /// textures; the space and time in all.
    fn plan_view(&mut self, ui: &mut egui::Ui) {
        let hd = (self.hd && !self.low_end).then(|| (self.hd_quality.gigabytes(), self.hd_quality.minutes(self.gpu.as_ref())));
        let (lines, disk, minutes) = plan::lines(&self.found, hd, cfg!(windows));
        ui.label(RichText::new("What the setup does").strong());
        #[cfg(windows)]
        ui.label(RichText::new("It installs only these three programs, and only the missing ones (with winget; Windows may ask for permission):").color(DIM).small());
        #[cfg(not(windows))]
        ui.label(RichText::new(&self.tools_note).color(DIM).small());
        // (the lines at the normal size, wrapped inside their indent: the screen a player reads before installing)
        for (i, l) in lines.iter().enumerate() {
            ui.indent(("plan_line", i), |ui| {
                ui.label(RichText::new(&l.text).color(if l.present { GOOD } else { DIM }));
            });
        }
        ui.label(RichText::new(plan::total_text(disk, minutes)));
    }

    /// (TODO 439) The build's leftovers and the two ways to free them; nothing is deleted unless a button is pressed.
    fn cleanup_view(&mut self, ui: &mut egui::Ui) {
        if self.leftovers.is_none() && self.leftovers_rx.is_none() && self.clean_rx.is_none() && self.phase == Phase::Installed {
            self.start_leftovers();
        }
        if !self.clean_note.is_empty() {
            let colour = if self.clean_note.starts_with("The clean-up stopped") { BAD } else { GOOD };
            ui.label(RichText::new(&self.clean_note).color(colour).small());
        }
        if self.clean_rx.is_some() {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                ticking_spinner(ui, rect, ACCENT);
                ui.label(RichText::new("Deleting the build's files...").color(DIM));
            });
            return;
        }
        let Some(l) = self.leftovers else { return };
        let (temp, all) = (plan::gb(l.temp), plan::gb(l.temp + l.build));
        if all < 0.1 {
            return;
        }
        ui.label(RichText::new("Free up disk space (optional)").strong());
        ui.label(RichText::new(format!(
            "The build left {all:.1} GB of files that playing never needs. Updates use most of them to rebuild only what changed."))
            .color(DIM).small());
        let mut level = None;
        ui.horizontal(|ui| {
            if temp >= 0.05
                && ui.button(format!("Delete temporary files ({temp:.1} GB)"))
                    .on_hover_text("The recompiler's raw output, written again by every build. Nothing changes: updates stay as quick.")
                    .clicked()
            {
                level = Some("temp");
            }
            if ui.button(format!("Delete all build files ({all:.1} GB)"))
                .on_hover_text("The game plays as before. The next update then rebuilds the whole game once (about as long as the first build) and makes these files again.")
                .clicked()
            {
                level = Some("all");
            }
        });
        ui.label(RichText::new("With \"all\" the game plays as before, but the next update rebuilds the whole game once (about as long as the first build).")
            .color(DIM).small());
        if let Some(level) = level {
            let (tx, rx) = channel();
            self.clean_rx = Some(rx);
            self.clean_note.clear();
            let game = game_folder(&self.repo());
            std::thread::spawn(move || {
                let _ = tx.send(plan::clean(&game, level));
            });
        }
    }

    fn progress_view(&mut self, ui: &mut egui::Ui) {
        let (updated, ready, ready_mods) = (format!("{PLAY_WITH} (or Play below)."), format!("{PLAY_WITH}. F5 = settings."),
                                            format!("{PLAY_WITH}. F5 = settings, F1 = mods and cheats."));
        let (title, sub) = match (&self.phase, self.update) {
            (Phase::Done(true), true) if self.play_started && self.play => ("Updated", "The game is starting again, where you were."),
            (Phase::Done(true), true) if self.play_started => ("Updated", "The game is starting."),
            (Phase::Done(true), true) => ("Update done", updated.as_str()),
            (Phase::Done(false), true) if self.play_started => ("The update stopped", "The game starts again as it was; try the update later (the log says why)."),
            (Phase::Done(false), true) => ("The update stopped", "Try again: finished steps are kept."),
            (Phase::Done(true), false) if self.mods => ("Ready to play", ready_mods.as_str()),
            (Phase::Done(true), false) => ("Ready to play", ready.as_str()),
            (Phase::Done(false), false) => ("Setup stopped", "Run the setup again to carry on: finished steps are kept."),
            (_, true) if self.mods => ("Updating", "The new version is built on this PC. Your mods, their choices and your settings are kept."),
            (_, true) => ("Updating", "The new version is built on this PC. Your settings and saves are kept."),
            _ => ("Setting up", "You can leave this running. Finished steps are kept if it is interrupted."),
        };
        ui.label(RichText::new(title).size(26.0).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.label(RichText::new(sub).color(DIM));
        if !self.forecast.is_empty() && self.update {
            ui.add_space(4.0);
            ui.label(RichText::new(&self.forecast).color(if self.forecast.contains(" most of the game") { WARN } else { DIM }));
        }
        if !self.kept.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(kept_text(&self.kept)).color(GOOD));
        }
        // (TODO 426) While the update runs: whether the game starts when it is done (an update left overnight)
        if self.update && self.play && self.phase == Phase::Running {
            ui.add_space(6.0);
            self.start_game_checkbox(ui);
        }
        // (Linux: what adding the game to Steam did)
        #[cfg(not(windows))]
        if let (Phase::Done(true), Some((ok, t))) = (&self.phase, winapi::steam_result()) {
            ui.add_space(6.0);
            ui.label(RichText::new(t).color(if ok { GOOD } else { Color32::from_rgb(240, 180, 0) }));
        }
        ui.add_space(22.0);
        for s in &self.steps {
            ui.horizontal(|ui| {
                status_icon(ui, s.status);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    let c = if s.status == Status::Pending || s.status == Status::Skipped { DIM } else { Color32::WHITE };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.title).size(15.0).color(c));
                        if s.status == Status::Active {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let t = if s.seconds >= 60 { format!("{} min {} s", s.seconds / 60, s.seconds % 60) } else { format!("{} s", s.seconds) };
                                ui.label(RichText::new(t).color(DIM));
                            });
                        }
                    });
                    ui.label(RichText::new(&s.detail).color(DIM));
                });
            });
            ui.add_space(10.0);
        }
        ui.add_space(8.0);
        ui.add(egui::ProgressBar::new(self.progress).desired_height(8.0).fill(ACCENT));
        // (TODO 439) after a setup: free the build's leftovers, if the player wants (nothing is deleted unasked)
        if self.phase == Phase::Done(true) && !self.update {
            ui.add_space(10.0);
            self.cleanup_view(ui);
        }
        if !self.error.is_empty() {
            ui.add_space(12.0);
            egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                ui.label(RichText::new(&self.error).color(BAD).monospace().small());
            });
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| match self.phase {
            Phase::Running => {
                ui.horizontal(|ui| {
                    if ui.add_sized([150.0, 40.0], egui::Button::new("Cancel")).clicked() {
                        self.cancel();
                    }
                    // (TODO 219) The game while the HD textures are made: it takes each one as it is ready, and the
                    // upscale waits while the game runs (unless "Keep making HD textures while I play" is on).
                    if !self.update && self.hd_playable && self.steps[STEP_HD].status == Status::Active {
                        let tip = if self.hd_while_playing {
                            "The HD textures carry on while you play; each one shows up as it is ready."
                        } else {
                            "The HD textures wait while you play and carry on when you close the game. The ones made so far are used."
                        };
                        if ui.add_sized([150.0, 40.0], egui::Button::new(RichText::new("Play now").size(16.0)).fill(ACCENT)).on_hover_text(tip).clicked() {
                            play(&self.repo());
                        }
                    }
                });
            }
            Phase::Done(ok) => {
                ui.horizontal(|ui| {
                    let repo = self.repo();
                    if ok && ui.add_sized([150.0, 40.0], egui::Button::new(RichText::new("Play").size(16.0)).fill(ACCENT)).clicked() {
                        play(&repo);
                    }
                    if ui.add_sized([150.0, 40.0], egui::Button::new("Open folder")).clicked() {
                        winapi::open_folder(Path::new(&self.folder));
                    }
                    if !ok && ui.add_sized([150.0, 40.0], egui::Button::new("Try again")).clicked() {
                        self.error.clear();
                        for s in &mut self.steps {
                            if s.status != Status::Skipped {
                                s.status = Status::Pending;
                            }
                        }
                        self.play = false; // (the game started again already, after the failure)
                        self.wait_pid = 0;
                        if self.update {
                            self.start_update();
                        } else {
                            self.start();
                        }
                    }
                });
            }
            Phase::Form | Phase::Installed => {}
        });
    }
}

fn main() -> eframe::Result {
    // (Windows) The PATH every program this one starts gets - the game, update.ps1, git - read again from the registry
    // first: a process started before Git was installed (Explorer, or this setup's own window when the game's update
    // starts it) keeps the PATH it had, without Git, and the game's update then stopped at "git is not recognized"
    // (a fresh Windows 11, 1.0.5). Git installed where PATH does not name it is added too. Done once, at the start,
    // before any thread runs.
    #[cfg(windows)]
    {
        let old = std::env::var("PATH").unwrap_or_default();
        let new = refreshed_path(&winapi::registry_path(), &old);
        if new != old {
            unsafe { std::env::set_var("PATH", new) };
        }
    }
    // Handle the launcher's entry points before creating a window or probing the GPU.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--prepare" || a == "--launch") {
        std::process::exit(launcher::run(&args));
    }
    #[cfg(windows)]
    frame_watch::start(); // (TODO 421: TF_SETUP_FRAMELOG, a testing aid)
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([760.0, 680.0]).with_min_inner_size([640.0, 520.0]).with_title("Transformers Armada - Setup");
    // (Linux: the window's name to the desktop - its taskbar entry, KDE's window rules)
    #[cfg(not(windows))]
    {
        viewport = viewport.with_app_id("tfa-setup");
    }
    // (tests on a worker: --offscreen puts the window where no screen is, out of the taskbar)
    if std::env::args().any(|a| a == "--offscreen") {
        viewport = viewport.with_position([-20000.0, -20000.0]).with_taskbar(false);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    // tfa-setup.exe [--iso <retail>] [--prototype <iso>] [--folder <dir>] [--no-hd] [--start]: the form
    // filled in (and --start: started at once), for a shortcut or a test. [--repo <url>] [--mods]:
    // another repository (and its mods' parts), see the top of this file.
    // On a folder with the game installed: its version and the update check. --update: the update at
    // once; --play: the game started again after it; --wait-pid <n>: the update waits for that process
    // (the game) to close - the game's own "Update now" (TODO 104). --check [--out <file>]: no window,
    // the check's answer as text (exit code 0 up to date, 10 a new version, 1 could not check).
    let mut app = App::new();
    let all: Vec<String> = std::env::args().skip(1).collect();
    let repo_arg = all.iter().position(|a| a == "--repo").and_then(|i| all.get(i + 1).cloned());
    app.set_flavour(repo_arg, all.iter().any(|a| a == "--mods"));
    app.detect_gpu();
    app.start_detect(); // (TODO 439: the plan's "already installed")
    // (the copy a setup leaves in the install folder opens on that folder; a copy elsewhere - a launcher's
    // own, Quiver - on the folder the last install finished in)
    let mut found = false;
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        if checkout_in(&dir, &app.repo_url).join(".git").exists() {
            app.folder = dir.to_string_lossy().to_string();
            found = true;
        }
    }
    if !found {
        if let Some(dir) = remembered_folder() {
            if checkout_in(Path::new(&dir), &app.repo_url).join(".git").exists() {
                app.folder = dir;
            }
        }
    }
    app.load_hd_options();
    app.start_game = start_game_after_update(&app.repo());
    // (Linux: --add-to-steam [--folder <dir>] adds the installed game to Steam now and prints what was done)
    #[cfg(not(windows))]
    if all.iter().any(|a| a == "--add-to-steam") {
        if let Some(dir) = all.iter().position(|a| a == "--folder").and_then(|i| all.get(i + 1)) {
            app.folder = dir.clone();
        }
        std::process::exit(winapi::add_to_steam_cli(Path::new(&app.folder), &app.repo()));
    }
    // Started with nothing on its command line on a finished install (a launcher's Play button, a shortcut to
    // the setup): the game starts, no setup window. Shift held while starting, or --setup: the setup's window.
    if all.is_empty() && app.installed() && game_exe(&app.repo()).exists() && !Path::new(&app.folder).join(UNFINISHED_MARK).exists()
        && !winapi::shift_held()
    {
        play_and_wait(&app.repo());
        return Ok(());
    }
    let mut start = false;
    let mut update = false;
    let mut check = false;
    let mut out: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--iso" => app.retail = args.next().unwrap_or_default(),
            "--prototype" => app.prototype = args.next().unwrap_or_default(),
            "--folder" => app.folder = args.next().unwrap_or_default(),
            "--no-hd" => app.hd = false,
            "--start" => start = true,
            "--update" => update = true,
            "--play" => app.play = true,
            "--wait-pid" => app.wait_pid = args.next().and_then(|n| n.parse().ok()).unwrap_or(0),
            "--check" => check = true,
            "--out" => out = args.next(),
            "--shot" => app.shot = args.next(),
            "--setup" => {} // (the setup's window on a finished install: see above)
            "--repo" => {
                let _ = args.next(); // (read above)
            }
            _ => {}
        }
    }
    // (TODO 451) --compact with --update (the game's own "Update now"): the update in the small window in the F1 menu's
    // look. On its own, or without an install, it changes nothing: the full window as before.
    let want_compact = all.iter().any(|a| a == "--compact");
    let offscreen = all.iter().any(|a| a == "--offscreen");
    // (TODO 289) A step left running by a setup whose window died: this window follows it to its end.
    if !check {
        if let Some(left) = LeftStep::find(Path::new(&app.folder)) {
            let compact = want_compact && left.update;
            app.follow_left_step(left);
            let options = if compact { app.compact_window(offscreen) } else { options };
            return run_window(app, options);
        }
    }
    if check {
        let c = check_updates(&app.repo());
        let mut text = format!("version {} [{}]\n", c.current_text(), c.current);
        if !c.error.is_empty() {
            text += &format!("could not check: {}\n", c.error);
        } else if c.available {
            text += &format!("update available: {} ({} commits) [{}]\n", c.latest_text(), c.count, c.latest);
            for l in &c.changes {
                text += &format!("  {l}\n");
            }
            if !c.forecast.is_empty() {
                text += &format!("{}\n", c.forecast);
            }
        } else {
            text += "up to date\n";
        }
        match out {
            Some(f) => {
                let _ = std::fs::write(f, &text);
            }
            None => print!("{text}"),
        }
        std::process::exit(if !c.error.is_empty() { 1 } else if c.available { 10 } else { 0 });
    }
    let demo = std::env::var("TFA_COMPACT_DEMO").ok().filter(|d| !d.is_empty() && want_compact); // (tests: TFA_COMPACT_DEMO)
    let mut options = options;
    if let Some(state) = demo {
        options = app.compact_window(offscreen);
        app.compact_demo(&state);
    } else if update && app.installed() {
        if want_compact {
            options = app.compact_window(offscreen);
        }
        app.start_update();
    } else if start && !app.retail.is_empty() {
        app.start();
    } else if app.installed() {
        app.phase = Phase::Installed;
        app.start_check();
    }
    run_window(app, options)
}

/// The window, in its look: the full setup's, or (TODO 451) the small updater's in the F1 menu's.
fn run_window(app: App, options: eframe::NativeOptions) -> eframe::Result {
    let (compact, game) = (app.compact.on, game_folder(&app.repo()));
    eframe::run_native("Transformers Armada - Setup", options, Box::new(move |cc| {
        if compact {
            compact::apply_theme(&cc.egui_ctx, &game);
        } else {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
        }
        Ok(Box::new(app))
    }))
}

/// (TODO 370) The step a setup before this one left running (LeftStep::find), waited for: on Linux through its pidfd,
/// checked against the start time written down for it (linux.rs); on Windows as before.
#[cfg(windows)]
fn wait_for_left_step(pid: u32, _started: u64) -> Option<i32> {
    winapi::wait_for_exit(pid)
}

#[cfg(not(windows))]
fn wait_for_left_step(pid: u32, started: u64) -> Option<i32> {
    winapi::wait_for_exit_checked(pid, started)
}

#[cfg(all(test, windows))]
mod path_tests {
    use super::*;

    #[test]
    fn system_dirs_added_once_at_the_end() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let out = with_system_dirs(r"C:\Tools;");
        assert!(out.starts_with(r"C:\Tools;"));
        assert!(out.to_lowercase().contains(&format!(r"{root}\System32\WindowsPowerShell\v1.0").to_lowercase()));
        assert_eq!(with_system_dirs(&out), out);
    }

    #[test]
    fn a_start_windows_refused_is_said_plainly() {
        // (TODO 371) Smart App Control's refusals: the policy code, the refused signature, the start's own error
        for code in [0xC0E9_0002u32 as i32, 0xC000_0428u32 as i32, 4551] {
            let text = blocked_start_text(code).expect("a refusal");
            assert!(text.contains("Smart App Control") && text.contains("event 3077") && text.contains("Off"));
        }
        let missing = blocked_start_text(0xC000_0135u32 as i32).expect("a loader failure");
        assert!(missing.contains("0xC0000135") && missing.contains("Protection history"));
        assert!(blocked_start_text(0).is_none() && blocked_start_text(1).is_none() && blocked_start_text(-1).is_none());
    }

    #[test]
    fn powershell_found_by_full_path() {
        assert!(program("powershell").is_absolute());
        assert!(program("powershell").is_file());
        assert_eq!(program("winget"), PathBuf::from("winget"));
    }

    #[test]
    fn powershell_starts_with_an_empty_path() {
        let out = Command::new(program("powershell"))
            .args(["-NoProfile", "-NonInteractive", "-Command", "Get-Command cmd | Select-Object -Expand Source"])
            .env("PATH", with_system_dirs(""))
            .output()
            .expect("powershell starts without PATH");
        assert!(String::from_utf8_lossy(&out.stdout).to_lowercase().contains("cmd.exe"));
    }

    #[test]
    fn layout_read_from_layout_json() {
        let dir = std::env::temp_dir().join(format!("tfa_layout_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        assert_eq!(layout_of(&dir), 1);
        std::fs::write(dir.join("layout.json"), "{\"layout\": 2}
").unwrap();
        assert_eq!(layout_of(&dir), 2);
        assert_eq!(checkout_in(&dir, "https://github.com/kayliox/transformers-armada-recomp"), dir.join("transformers-armada-recomp"));
        std::fs::create_dir_all(dir.join("source").join(".git")).unwrap();
        assert_eq!(checkout_in(&dir, "https://github.com/kayliox/transformers-armada-recomp"), dir.join("source"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn permission_wait_seen_in_the_last_lines() {
        let winget = "starting package install...\nthe installer will request to run as administrator. expect a prompt.";
        assert!(waiting_for_permission(winget));
        assert!(!waiting_for_permission("downloading https://example.org/x.exe"));
    }

    #[test]
    fn git_failures_say_what_to_do() {
        assert!(git_failure_text("You cancelled the installation.\nInstaller failed with exit code: 2", None).contains("click Yes"));
        assert!(git_failure_text("Installer failed with exit code: 2", None).contains("nobody answered"));
        assert!(!git_failure_text("Installer failed with exit code: 21", None).contains("nobody answered"));
        assert!(git_failure_text("winget could not be started: program not found", None).contains("App Installer"));
        assert!(git_failure_text("something else", None).contains("https://git-scm.com/download/win"));
    }
}

// (TODO 1173) Git without winget: which failure goes which way (winget and the download stood in for), and the real script
// against a small web server on this PC. Git's installer itself is never started here.
#[cfg(test)]
mod git_direct_tests {
    use super::*;

    // (the player's screen, 2026-12-23)
    const ZERO_BYTES: &str = "Failed in attempting to update the source: winget\nFound Git [Git.Git] Version 2.42.0.2\n\
                              Downloading https://github.com/git-for-windows/git/releases/download/v2.42.0.windows.2/Git-2.42.0.2-64-bit.exe\n\
                              Downloaded zero byte installer; ensure that your network connection is working properly.";
    const NO_WINGET: &str = "winget could not be started: program not found";
    const NO_DOWNLOAD: &str = "Git directly: the download failed: The remote name could not be resolved: 'github.com' (0x80131509)";

    /// install_git with each way's outcome given: None = Git is there after it, Some(words) = it failed with them. Which ways
    /// were tried, and the result.
    fn run(outcomes: &[(GitWay, Option<&str>)]) -> (Vec<GitWay>, Result<(), String>) {
        let mut tried = Vec::new();
        let r = install_git(|way| {
            tried.push(way);
            let (_, o) = outcomes.iter().find(|(w, _)| *w == way).unwrap_or_else(|| panic!("{way:?} was not expected"));
            match o {
                None => (Ok(()), way != GitWay::SourceReset),
                Some("") => (Ok(()), false), // (it said it worked, and no Git)
                Some(e) => (Err(e.to_string()), false),
            }
        }, || false);
        (tried, r)
    }

    #[test]
    fn every_other_winget_failure_goes_to_gits_own_installer() {
        use GitWay::*;
        assert_eq!(run(&[(Winget, None)]), (vec![Winget], Ok(())));
        for e in [NO_WINGET, "Downloaded zero byte installer; ensure that your network connection is working properly.", "Installer hash does not match",
                  "Installer failed with exit code: 1", "No package found matching input criteria.", "something never seen", ""] {
            assert_eq!(run(&[(Winget, Some(e)), (Direct, None)]), (vec![Winget, Direct], Ok(())), "{e}");
        }
        // (the player's: the list could not be updated, the reset did not help, the download came empty)
        assert_eq!(run(&[(Winget, Some(ZERO_BYTES)), (SourceReset, Some("winget source reset: exit code 1")), (Direct, None)]),
                   (vec![Winget, SourceReset, Direct], Ok(())));
        assert_eq!(run(&[(Winget, Some(ZERO_BYTES)), (SourceReset, None), (WingetAgain, Some(ZERO_BYTES)), (Direct, None)]),
                   (vec![Winget, SourceReset, WingetAgain, Direct], Ok(())));
        assert_eq!(run(&[(Winget, Some(ZERO_BYTES)), (SourceReset, None), (WingetAgain, None)]), (vec![Winget, SourceReset, WingetAgain], Ok(())));
    }

    #[test]
    fn a_no_to_windows_question_and_a_full_disk_stop_there() {
        use GitWay::*;
        for (e, says) in [("You cancelled the installation.\nInstaller failed with exit code: 2", "click Yes"), ("Installer failed with exit code: 1223", "click Yes"),
                          ("Installer failed with exit code: 2147942512", "Not enough free disk space"),
                          ("0x80070070 : There is not enough space on the disk.", "Not enough free disk space")] {
            let (tried, r) = run(&[(Winget, Some(e))]);
            assert_eq!(tried, [Winget], "{e}");
            assert!(r.unwrap_err().contains(says), "{e}");
        }
        let (tried, r) = run(&[(Winget, Some(ZERO_BYTES)), (SourceReset, Some("winget source reset: Windows' permission was not given"))]);
        assert_eq!(tried, [Winget, SourceReset]);
        assert!(r.unwrap_err().contains("permission was not given"));
    }

    #[test]
    fn nothing_more_is_started_after_cancel() {
        for stop_after in [GitWay::Winget, GitWay::SourceReset, GitWay::Direct] {
            let (last, stop) = (std::cell::Cell::new(None), std::cell::Cell::new(false));
            let r = install_git(|way| {
                last.set(Some(way));
                stop.set(way == stop_after);
                (if way == GitWay::SourceReset { Ok(()) } else { Err(ZERO_BYTES.into()) }, false)
            }, || stop.get());
            assert_eq!((last.get(), r), (Some(stop_after), Err("Cancelled.".to_string())));
        }
    }

    #[test]
    fn a_failure_is_named_as_what_it_was() {
        use GitWay::*;
        let fail = |winget: &str, direct: &str| run(&[(Winget, Some(winget)), (Direct, Some(direct))]).1.unwrap_err();
        // (the download failed: that, with what to check, and no word of a damaged package list)
        let t = fail(NO_WINGET, NO_DOWNLOAD);
        assert!(t.starts_with("Git could not be downloaded") && t.contains(NO_DOWNLOAD) && t.contains(NO_WINGET), "{t}");
        for w in ["VPN", "proxy", "antivirus", "firewall", "https://git-scm.com/download/win"] {
            assert!(t.contains(w), "{w}: {t}");
        }
        let t = run(&[(Winget, Some(ZERO_BYTES)), (SourceReset, Some("x")), (Direct, Some(NO_DOWNLOAD))]).1.unwrap_err();
        assert!(t.starts_with("Git could not be downloaded") && !t.contains("damaged package list"), "{t}");
        // (the direct installer's own ends)
        assert!(fail(NO_WINGET, "Installer failed with exit code: 1223").contains("click Yes"));
        assert!(fail(NO_WINGET, "Git directly: the download failed: There is not enough space on the disk. (0x80070070)").contains("Not enough free disk space"));
        assert!(fail(NO_WINGET, "Git directly: the signature is not right, not run (NotSigned; signed by: nobody)").contains("did not run it"));
        assert!(fail(NO_WINGET, "Installer failed with exit code: 5").contains("stopped too"));
        assert!(run(&[(Winget, Some(NO_WINGET)), (Direct, Some(""))]).1.unwrap_err().contains("restart the setup"));
        // (an ARM64 PC: winget's failure and its text, as before - but an empty download is said as that there too)
        assert!(fail(NO_WINGET, GIT_DIRECT_NOT_ARM).contains("App Installer"));
        assert!(fail("Downloaded zero byte installer; x", GIT_DIRECT_NOT_ARM).contains("Git could not be downloaded"));
        // (no dashes in what a player reads)
        for t in [git_download_text(), git_direct_failure_text("the signature is not right"), git_direct_failure_text("x")] {
            assert!(!t.contains('\u{2014}') && !t.contains('\u{2013}'), "{t}");
        }
    }

    #[cfg(windows)]
    fn run_script(url: &str) -> (i32, String) {
        let out = Command::new(program("powershell")).args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &git_direct_ps(url, false)])
            .env_remove("PSModulePath").output().unwrap();
        (out.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    }

    /// The script as the setup runs it, against downloads that go wrong: none of them may pass the check.
    #[cfg(windows)]
    #[test]
    fn a_bad_download_is_never_run() {
        use std::io::{Read, Write};
        if std::env::var("PROCESSOR_ARCHITECTURE").is_ok_and(|a| a == "ARM64") {
            return;
        }
        let serve = |status: &'static str, body: Vec<u8>| {
            let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/Git.exe", server.local_addr().unwrap());
            std::thread::spawn(move || {
                let (mut c, _) = server.accept().unwrap();
                let _ = c.read(&mut [0u8; 4096]);
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = c.write_all(&body);
            });
            url
        };
        let (code, text) = run_script(&serve("200 OK", Vec::new()));
        assert!(code == 1 && text.contains("came empty") && download_failed(&text), "{text}");
        let (code, text) = run_script(&serve("403 Forbidden", b"no".to_vec()));
        assert!(code == 1 && text.contains("403") && download_failed(&text), "{text}");
        // (nothing listens there any more)
        let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let (code, text) = run_script(&format!("http://{gone}/Git.exe"));
        assert!(code == 1 && download_failed(&text), "{text}");
        // (a proxy's page; a program nobody signed: this test's own)
        for body in [b"<html>Please sign in</html>".to_vec(), std::fs::read(std::env::current_exe().unwrap()).unwrap()] {
            let (code, text) = run_script(&serve("200 OK", body));
            assert!(code == 1 && text.contains("the signature is not right") && !download_failed(&text), "{text}");
        }
        // (a good signature of somebody else: Microsoft's)
        let edge = ["ProgramFiles(x86)", "ProgramFiles"].iter().filter_map(|v| std::env::var(v).ok())
            .map(|d| Path::new(&d).join(r"Microsoft\EdgeUpdate\MicrosoftEdgeUpdate.exe")).find(|p| p.is_file());
        if let Some(edge) = edge {
            let (code, text) = run_script(&serve("200 OK", std::fs::read(edge).unwrap()));
            assert!(code == 1 && text.contains("the signature is not right, not run (Valid; signed by: CN=Microsoft"), "{text}");
        }
    }

    /// The real file, by hand (it downloads 72 MB): <test exe> --ignored --exact git_direct_tests::the_real_download --nocapture
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_real_download() {
        let (_, text) = run_script(GIT_DIRECT_URL);
        println!("{text}");
        assert!(text.contains("signature Valid, CN=Johannes Schindelin") && text.contains("/VERYSILENT"), "{text}");
    }
}

// (TODO 438) not Windows-only: these run on Linux too (debianbox)
#[cfg(test)]
mod winget_source_tests {
    use super::*;

    // (TODO 438) the player's screen: winget's source damaged
    const SOURCE_DAMAGED: &str = "Failed when opening source(s); try the 'source reset' command if the problem persists.\n\
                                  An unexpected error occurred while executing the command:\n0x8a15000f : Data required by the source is missing";

    #[test]
    fn a_damaged_winget_source_is_recognised() {
        assert!(winget_source_broken(SOURCE_DAMAGED));
        assert!(winget_source_broken("An unexpected error occurred while executing the command:\n0x8A15000F : Data required by the source is missing"));
        assert!(winget_source_broken("Failed when searching source: winget"));
        assert!(winget_source_broken("Failed in attempting to update the source: winget"));
        assert!(winget_source_broken("No sources match the given value: winget"));
        assert!(winget_source_broken("There are no sources configured; add one with 'source add' or reset to defaults with 'source reset'"));
        assert!(winget_source_broken("Installer failed with exit code: -1978335217"));
        assert!(winget_source_broken("Installer failed with exit code: 2316632079"));
        // (other failures are not: the permission question, a changed download, "already installed", no winget at all)
        for other in ["You cancelled the installation.\nInstaller failed with exit code: 2", "Installer hash does not match",
                      "Found an existing package already installed. No newer package versions are available from the configured sources.",
                      "winget could not be started: program not found", "Downloading https://github.com/git-for-windows/git/releases/x.exe", ""] {
            assert!(!winget_source_broken(other), "{other}");
        }
    }

    #[test]
    fn a_full_disk_is_said_in_plain_words() {
        // (TODO 443) the disk full, as winget prints an installer's code (unsigned: 2147942512 = 0x80070070), signed, and in words
        for full in ["Starting package install...\nInstaller failed with exit code: 2147942512", "Installer failed with exit code: -2147024784",
                     "0x80070070 : There is not enough space on the disk.", "Installer failed with exit code: 112"] {
            assert!(disk_full(full), "{full}");
            let t = git_failure_text(full, None);
            assert!(t.contains("Not enough free disk space") && t.contains("about 7 GB") && t.contains("git-scm.com"), "{t}");
            assert!(!t.contains('\u{2014}') && !t.contains('\u{2013}'), "no dashes: {t}");
        }
        for other in ["Installer failed with exit code: 1121", "Installer failed with exit code: 2", "Installer failed with exit code: 2147942401", ""] {
            assert!(!disk_full(other), "{other}");
        }
    }

    #[test]
    fn the_repair_is_tried_only_on_a_damaged_source() {
        assert!(needs_source_repair(&Err(SOURCE_DAMAGED.to_string())));
        assert!(!needs_source_repair(&Err("Installer failed with exit code: 2".to_string())));
        assert!(!needs_source_repair(&Ok(())));
        assert_eq!(source_repair_outcome(&Ok(())), SourceRepair::Repaired);
        assert_eq!(source_repair_outcome(&Err("Repairing ...\nwinget source reset: Windows' permission was not given".into())), SourceRepair::Declined);
        assert_eq!(source_repair_outcome(&Err("winget source reset: exit code -1978335217".into())), SourceRepair::Failed);
        assert_eq!(source_repair_outcome(&Err("winget source reset did not start: x".into())), SourceRepair::Failed);
        // (the elevated reset as PowerShell runs it: RunAs, the output kept in a file, 1223 for a declined question)
        assert!(SOURCE_RESET_PS.contains("-Verb RunAs") && SOURCE_RESET_PS.contains("winget source reset --force") && SOURCE_RESET_PS.contains("exit 1223"));
        // (its first line starts the window's "a shield button flashes in the taskbar" hint)
        assert!(waiting_for_permission(&SOURCE_RESET_PS.to_ascii_lowercase()));
    }

    #[test]
    fn a_damaged_winget_source_says_how_to_repair_it() {
        for repair in [None, Some(SourceRepair::Repaired), Some(SourceRepair::Failed), Some(SourceRepair::Declined)] {
            let t = git_failure_text(SOURCE_DAMAGED, repair);
            assert!(t.contains("damaged package list") && t.contains("Terminal (Admin)") && t.contains("winget source reset --force"), "{t}");
            assert!(t.contains("https://git-scm.com/download/win") && t.contains("python.org") && t.contains("visual-cpp-build-tools"), "{t}");
            assert!(!t.contains('\u{2014}') && !t.contains('\u{2013}'), "no dashes: {t}");
        }
        assert!(git_failure_text(SOURCE_DAMAGED, Some(SourceRepair::Declined)).contains("permission was not given"));
        // (declined: the last lines are the reset's own, not winget's)
        assert!(git_failure_text("winget source reset: Windows' permission was not given", Some(SourceRepair::Declined)).contains("click Yes"));
        assert!(git_failure_text(SOURCE_DAMAGED, Some(SourceRepair::Failed)).contains("did not help"));
    }

    /// (TODO 438) The real repair, the way the setup runs it (powershell -Command, Windows' permission question): it
    /// CHANGES the PC's winget sources (back to Windows' defaults), so it runs only by hand on a test PC:
    /// TF_TEST_SOURCE_RESET=1 <test exe> --ignored --exact winget_source_tests::the_real_repair --nocapture
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_real_repair() {
        if std::env::var("TF_TEST_SOURCE_RESET").as_deref() != Ok("1") {
            return;
        }
        let out = Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", SOURCE_RESET_PS]).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        println!("{text}");
        let r = if out.status.success() { Ok(()) } else { Err(text.clone()) };
        println!("outcome: {:?} (exit {:?})", source_repair_outcome(&r), out.status.code());
        assert!(text.contains("winget source reset: exit code 0"), "{text}");
    }
}

#[cfg(test)]
mod hd_quality_tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn suggested_preset_follows_the_card() {
        assert_eq!(suggest_quality("NVIDIA GeForce GTX 1660 SUPER", 6 * GB), HdQuality::Fast);
        assert_eq!(suggest_quality("AMD Custom GPU 0405", GB), HdQuality::Fast); // Steam Deck
        assert_eq!(suggest_quality("NVIDIA GeForce RTX 3070", 8 * GB), HdQuality::Balanced);
        assert_eq!(suggest_quality("NVIDIA GeForce RTX 4070 Ti", 12 * GB), HdQuality::Balanced);
        assert_eq!(suggest_quality("NVIDIA GeForce RTX 4090", 24 * GB), HdQuality::Best);
        assert_eq!(suggest_quality("NVIDIA GeForce RTX 5080", 16 * GB), HdQuality::Best);
        assert_eq!(suggest_quality("AMD Radeon RX 7900 XTX", 24 * GB), HdQuality::Best);
        assert_eq!(suggest_quality("AMD Radeon RX 7800 XT", 16 * GB), HdQuality::Balanced);
        assert_eq!(suggest_quality("AMD Radeon RX 9070 XT", 16 * GB), HdQuality::Best);
        assert_eq!(suggest_quality("Some Unknown Card", 16 * GB), HdQuality::Fast);
    }

    #[test]
    fn presets_match_setup_ps1() {
        let names: Vec<&str> = HdQuality::ALL.iter().map(|q| q.arg()).collect();
        assert_eq!(names, ["fast", "balanced", "best"]);
        let setup = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../setup.ps1")).unwrap();
        assert!(setup.contains(r#"[ValidateSet("", "fast", "balanced", "best")][string]$HdQuality"#));
    }

    #[test]
    #[cfg(windows)]
    fn refreshed_path_puts_the_registry_first_once() {
        // (no git.exe in these made-up folders: an installed Git's folder may come first, so only the end is checked)
        let p = refreshed_path(r"C:\A;C:\B\", r"c:\b;C:\Old;;C:\A\");
        assert!(p == r"C:\A;C:\B\;C:\Old" || p.ends_with(r";C:\A;C:\B\;C:\Old"), "{p}");
    }

    #[test]
    fn estimate_is_slower_on_a_small_card() {
        let strong = ("NVIDIA GeForce RTX 3070".to_string(), 8 * GB);
        let small = ("NVIDIA GeForce GTX 1060".to_string(), 6 * GB);
        assert_eq!(HdQuality::Balanced.estimate(Some(&strong)), "about 25 min, 1.4 GB");
        assert_eq!(HdQuality::Balanced.estimate(Some(&small)), "about 45 min, 1.4 GB");
        assert_eq!(HdQuality::Fast.estimate(None), "about 20 min, 0.6 GB");
    }
}
