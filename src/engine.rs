// Made by Nordan
use crate::{
    Message, Result, Shortcut,
    platform::{Device, PadOutput},
    settings::InputSource,
    sound::{Cue, Sounds},
    tape::{Action, MAX_EVENTS, MAX_MS, Tape},
};
use iced::Task;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

const PASS_GAP: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Progress {
    pub stop: AtomicBool,
    pub stop_click: AtomicBool,
    pub ready: AtomicBool,
    pub elapsed: AtomicU32,
    pub count: AtomicU32,
    pub pass: AtomicU32,
}

pub enum Job {
    Click(crate::clicker::Options, PadOutput),
    Record {
        delay: bool,
        source: InputSource,
        auto_trim: bool,
    },
    Play {
        tape: Arc<Tape>,
        speed: u32,
        repeats: u32,
        output: Option<PadOutput>,
        midi: bool,
    },
}

#[derive(Clone, Debug)]
pub enum Outcome {
    Clicked(u32),
    Recorded(Tape, bool),
    Cancelled,
    Finished,
}

pub struct Session {
    pub progress: Arc<Progress>,
    pub started: Instant,
    pub recording: bool,
    pub countdown: bool,
}

impl Job {
    fn countdown(&self) -> bool {
        matches!(self, Self::Record { delay: true, .. })
    }
}

impl Session {
    /// Starts the worker. The task reports `Message::Finished` once and must reach Iced.
    pub fn start(job: Job, stop: Shortcut, sounds: bool) -> (Self, Task<Message>) {
        let progress = Arc::<Progress>::default();
        let session = Self {
            started: Instant::now(),
            recording: matches!(job, Job::Record { .. }),
            countdown: job.countdown(),
            progress: progress.clone(),
        };
        let result = spawn(move || {
            let sounds = Sounds::new(sounds);
            // The device closes before the result is sent, so its shortcut is free again.
            let result = run(job, &progress, stop, &sounds);
            match &result {
                Ok(Outcome::Recorded(..)) => sounds.play(Cue::RecordEnd),
                Ok(Outcome::Finished) => sounds.play(Cue::PlayEnd),
                Ok(Outcome::Cancelled) => sounds.play(Cue::Cancel),
                Ok(Outcome::Clicked(_)) | Err(_) => (),
            }
            result.map_err(|e| e.to_string())
        });
        let task = Task::perform(result, |r| Message::Finished(Arc::new(r)));
        (session, task)
    }
}

/// Runs `work` on its own thread and resolves as soon as it ends.
fn spawn(
    work: impl FnOnce() -> std::result::Result<Outcome, String> + Send + 'static,
) -> impl Future<Output = std::result::Result<Outcome, String>> {
    let rx = crate::background(work);
    async move {
        rx.await
            .unwrap_or_else(|_| Err("The session ended unexpectedly.".into()))
    }
}

/// Sleeps until `due`. Returns false as soon as the user stops the session.
pub fn wait(
    due: Instant,
    state: &Progress,
    mut stopped: impl FnMut() -> Result<bool>,
) -> Result<bool> {
    loop {
        if state.stop.load(Relaxed) || stopped()? {
            return Ok(false);
        }
        let delay = due.saturating_duration_since(Instant::now());
        if delay.is_zero() {
            return Ok(true);
        }
        thread::sleep(delay.min(Duration::from_millis(8)));
    }
}

fn run(job: Job, state: &Progress, shortcut: Shortcut, sounds: &Sounds) -> Result<Outcome> {
    let (output, instant) = match &job {
        Job::Play { output, midi, .. } => (output.as_ref(), *midi),
        Job::Click(_, output) => (Some(output), false),
        Job::Record { .. } => (None, false),
    };
    let absolute = matches!(&job, Job::Play { tape, .. } if tape.absolute_pointer());
    let mut device = Device::open(
        matches!(job, Job::Record { .. }),
        output,
        absolute,
        shortcut,
    )?;
    let stop_code = device.stop_code();
    if let Job::Play { tape, .. } = &job {
        let mut held = crate::settings::ModifiersDown::default();
        for &(_, action) in &tape.events {
            if let Action::Key(code, _, down) = action {
                held.update(code, down);
                if down && code == stop_code && (shortcut.mods == 0 || shortcut.mods == held.mask())
                {
                    return Err(format!("Macro uses {shortcut}. Change Stop in Settings.").into());
                }
            }
        }
    }
    if job.countdown() {
        let due = Instant::now() + Duration::from_secs(3);
        if !wait(due, state, || device.poll(&mut Vec::new()))? {
            return Ok(Outcome::Cancelled);
        }
    }
    match job {
        Job::Click(options, _) => {
            crate::clicker::run(options, state, shortcut, &mut device).map(Outcome::Clicked)
        }
        Job::Record {
            source, auto_trim, ..
        } => {
            // Ignore keys held when recording starts, including repeats of the Record shortcut.
            let mut held = device.record(source)?;
            state.ready.store(true, Relaxed);
            sounds.play(Cue::RecordStart);
            let mut pressed = [false; 256];
            let mut pending = Vec::new();
            let start = Instant::now();
            let mut tape = Tape::new();
            loop {
                let stop = device.poll(&mut pending)?;
                let ms = start.elapsed().as_millis().min(MAX_MS as u128) as u32;
                tape.duration_ms = ms;
                for action in pending.drain(..) {
                    if !source.accepts(action) {
                        continue;
                    }
                    if let Action::Key(code, _, down) = action {
                        let key = usize::from(code);
                        if held[key] {
                            held[key] = down;
                            continue;
                        }
                        if !down && !pressed[key] {
                            continue;
                        }
                        pressed[key] = down;
                    }
                    if tape.events.len() == MAX_EVENTS {
                        break;
                    }
                    tape.events.push((ms, action));
                }
                state.elapsed.store(ms, Relaxed);
                state.count.store(tape.events.len() as u32, Relaxed);
                let limit = ms >= MAX_MS || tape.events.len() == MAX_EVENTS;
                let stopping = state.stop.load(std::sync::atomic::Ordering::Acquire);
                if stopping && state.stop_click.load(Relaxed) {
                    trim_stop_click(&mut tape);
                } else if stop || stopping {
                    // A shortcut can span multiple polls. Drop its trailing modifier presses.
                    while let Some(&(_, Action::Key(code, _, true))) = tape.events.last() {
                        if code != stop_code && shortcut.mods & crate::settings::modifier(code) == 0
                        {
                            break;
                        }
                        tape.events.pop();
                    }
                }
                if stop || stopping || limit {
                    if auto_trim {
                        trim_pauses(&mut tape);
                    }
                    return Ok(Outcome::Recorded(tape, limit));
                }
                thread::sleep(Duration::from_millis(2));
            }
        }
        Job::Play {
            tape,
            speed,
            repeats,
            ..
        } => {
            state.ready.store(true, Relaxed);
            sounds.play(Cue::PlayStart);
            let mut held = Vec::new();
            for pass in 1..=u32::MAX {
                state.pass.store(pass, Relaxed);
                let result = play_once(&mut device, &mut held, state, &tape, speed, instant);
                let mut released = Ok(());
                for action in held.drain(..).rev() {
                    if let Err(e) = device.send(action) {
                        released = Err(e);
                    }
                }
                let complete = result?;
                released?;
                if !complete {
                    return Ok(Outcome::Cancelled);
                }
                if pass == repeats {
                    break;
                }
                let due = Instant::now() + PASS_GAP;
                if !wait(due, state, || device.poll(&mut Vec::new()))? {
                    return Ok(Outcome::Cancelled);
                }
            }
            Ok(Outcome::Finished)
        }
    }
}

fn trim_pauses(tape: &mut Tape) {
    let start = tape.events.first().map_or(0, |e| e.0);
    for (ms, _) in &mut tape.events {
        *ms -= start;
    }
    tape.duration_ms = tape.events.last().map_or(0, |e| e.0);
}

fn trim_stop_click(tape: &mut Tape) {
    if let Some(i) = tape.events.iter().rposition(|(_, a)| {
        !matches!(
            a,
            Action::Move(..) | Action::Relative(..) | Action::Absolute(..)
        )
    }) && tape.events[i].1 == Action::Button(1, false)
        && let Some(j) = tape.events[..i]
            .iter()
            .rposition(|(_, a)| *a == Action::Button(1, true))
    {
        tape.events.truncate(j);
        tape.duration_ms = tape.events.last().map_or(0, |e| e.0);
    }
}

fn track(held: &mut Vec<Action>, action: Action) {
    if let Some((up, down)) = action.release() {
        held.retain(|a| *a != up);
        if down {
            held.push(up);
        }
    }
}

fn scaled(ms: u32, percent: u32) -> Duration {
    Duration::from_micros(u64::from(ms) * 100_000 / u64::from(percent))
}

fn play_once(
    device: &mut Device,
    held: &mut Vec<Action>,
    state: &Progress,
    tape: &Tape,
    speed: u32,
    instant: bool,
) -> Result<bool> {
    let offset = if instant {
        tape.events.first().map_or(0, |e| e.0)
    } else {
        0
    };
    let start = Instant::now();
    for index in 0..=tape.events.len() {
        let ms = tape.events.get(index).map_or_else(
            || {
                if instant {
                    tape.events.last().map_or(0, |e| e.0)
                } else {
                    tape.duration_ms
                }
            },
            |e| e.0,
        );
        let due = start + scaled(ms.saturating_sub(offset), speed);
        let running = wait(due, state, || {
            state.elapsed.store(
                (start.elapsed().as_millis() * speed as u128 / 100).min(tape.duration_ms as u128)
                    as u32,
                Relaxed,
            );
            device.poll(&mut Vec::new())
        })?;
        if !running {
            return Ok(false);
        }
        if let Some(&(_, action)) = tape.events.get(index) {
            device.send(action)?;
            track(held, action);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_reports_its_result_or_a_panic() {
        let runtime = iced::executor::Default::new().unwrap();
        let result = runtime.block_on(spawn(|| Ok(Outcome::Clicked(3))));
        assert!(matches!(result, Ok(Outcome::Clicked(3))));
        let result = runtime.block_on(spawn(|| panic!("Expected by this test.")));
        assert_eq!(result.unwrap_err(), "The session ended unexpectedly.");
    }

    #[test]
    fn waiting_ends_on_time_or_on_stop() {
        let state = Progress::default();
        let due = Instant::now() + Duration::from_millis(20);
        assert!(wait(due, &state, || Ok(false)).unwrap());
        assert!(Instant::now() >= due);

        let far = Instant::now() + Duration::from_secs(3600);
        let mut polls = 0;
        let shortcut = || {
            polls += 1;
            Ok(polls == 3)
        };
        assert!(!wait(far, &state, shortcut).unwrap());
        assert_eq!(polls, 3);
        assert!(wait(far, &state, || Err("Device lost.".into())).is_err());

        // Stop wins even when the next event is already due.
        state.stop.store(true, Relaxed);
        assert!(!wait(due, &state, || Ok(false)).unwrap());
    }

    #[test]
    fn only_recording_has_a_countdown() {
        for delay in [false, true] {
            let record = Job::Record {
                delay,
                source: InputSource::Both,
                auto_trim: true,
            };
            assert_eq!(record.countdown(), delay);
        }
        for midi in [false, true] {
            let job = Job::Play {
                tape: Arc::new(Tape::new()),
                speed: 100,
                repeats: 1,
                output: None,
                midi,
            };
            assert!(!job.countdown());
        }
    }

    #[test]
    fn recording_source_filters_every_pointer_format() {
        for action in [
            Action::Key(65, false, true),
            Action::Key(65, false, false),
            Action::Move(0, 0),
            Action::Relative(1, -1),
            Action::Absolute(12, 34),
            Action::Button(1, true),
            Action::Scroll(120, false),
        ] {
            let key = matches!(action, Action::Key(..));
            assert!(InputSource::Both.accepts(action));
            assert_eq!(InputSource::Keyboard.accepts(action), key);
            assert_eq!(InputSource::Mouse.accepts(action), !key);
        }
    }

    #[test]
    fn auto_trim_preserves_key_holds_and_internal_pauses() {
        let mut tape = Tape::new();
        tape.duration_ms = 900;
        tape.events = vec![
            (100, Action::Key(65, false, true)),
            (140, Action::Key(65, false, false)),
            (680, Action::Button(2, true)),
            (680, Action::Button(2, false)),
        ];
        trim_pauses(&mut tape);
        assert_eq!(tape.duration_ms, 580);
        let times: Vec<_> = tape.events.iter().map(|e| e.0).collect();
        assert_eq!(times, [0, 40, 580, 580]);
        tape.validate().unwrap();
        tape.events = vec![(200, Action::Scroll(120, false))];
        trim_pauses(&mut tape);
        assert_eq!((tape.duration_ms, tape.events[0].0), (0, 0));
        tape.validate().unwrap();
        tape.events.clear();
        trim_pauses(&mut tape);
        assert_eq!(tape.duration_ms, 0);
    }

    #[test]
    fn repeat_key_down_needs_one_release() {
        let mut held = Vec::new();
        for action in [
            Action::Key(65, false, true),
            Action::Key(65, false, true),
            Action::Button(1, true),
            Action::Button(1, false),
        ] {
            track(&mut held, action);
        }
        assert_eq!(held, [Action::Key(65, false, false)]);
    }
    #[test]
    fn speed_scales_absolute_deadlines() {
        assert_eq!(scaled(750, 150), Duration::from_millis(500));
        assert_eq!(scaled(MAX_MS, 25), Duration::from_secs(14400));
    }
    #[test]
    fn stop_click_does_not_repeat() {
        let mut tape = Tape::new();
        tape.events = vec![
            (3, Action::Move(1, 2)),
            (4, Action::Button(1, true)),
            (5, Action::Button(1, false)),
        ];
        trim_stop_click(&mut tape);
        assert_eq!(tape.events.len(), 1);
    }
}
