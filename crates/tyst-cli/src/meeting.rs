//! `tyst-cli meeting`: a two-channel meeting session without the app (the same
//! `tyst_runtime::meeting` the app runs). Me and Others come from the microphone and system
//! audio, or from files played in real time, and the result is saved as Markdown.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use clap::Args;
use tyst_core::transcript::{Channel, SpeakerLabels};
use tyst_runtime::meeting::{Meeting, MeetingEvent, MeetingOptions, SourceFactory};
use tyst_runtime::playback::FilePlayback;

use crate::transcribe::app_name;
use crate::{EngineArgs, setup};

#[derive(Args)]
pub struct MeetingArgs {
    /// Transcripts folder (journal while running, Markdown when stopped).
    #[arg(long)]
    pub out_dir: PathBuf,
    /// Me from the default microphone.
    #[arg(long, conflicts_with = "me")]
    pub mic: bool,
    /// Others from system audio (Linux: monitor of the default PipeWire sink; macOS: process tap).
    #[arg(long, conflicts_with = "others")]
    pub system: bool,
    /// With --system: record only these apps (comma-separated, part of the app's name or binary,
    /// e.g. `teams,zoom,firefox`), as the app's "Only from meeting apps" setting does.
    #[arg(long, value_name = "APPS", value_delimiter = ',', requires = "system")]
    pub only_apps: Vec<String>,
    /// Me from this file, played in real time.
    #[arg(long, value_name = "FILE")]
    pub me: Option<PathBuf>,
    /// Others from this file, played in real time.
    #[arg(long, value_name = "FILE")]
    pub others: Option<PathBuf>,
    /// Stop after this many seconds (default: Enter, or when the files have played).
    #[arg(long)]
    pub seconds: Option<f64>,
    #[arg(long)]
    pub title: Option<String>,
    /// Do not print transcript text.
    #[arg(long)]
    pub quiet: bool,
    /// Leave the microphone as it is: no echo cancellation with system audio as the reference.
    #[arg(long)]
    pub no_echo_cancellation: bool,
    #[command(flatten)]
    pub engine: EngineArgs,
}

pub fn run(args: MeetingArgs) -> Result<()> {
    let mut sources: Vec<(Channel, SourceFactory)> = Vec::new();
    let mut finished: Vec<Arc<AtomicBool>> = Vec::new();
    for (channel, file) in [(Channel::Me, &args.me), (Channel::Others, &args.others)] {
        if let Some(path) = file {
            let src = FilePlayback::open(path, channel, 1.0)?;
            finished.push(src.finished_flag());
            sources.push((channel, Box::new(move || Ok(Box::new(src) as _))));
        }
    }
    if args.mic {
        sources.push((Channel::Me, mic_source()?));
    }
    let mut echo_reference = None;
    if args.system && !args.only_apps.is_empty() {
        if !tyst_runtime::sources::FILTERS_APPS {
            bail!("--only-apps is not supported in this build");
        }
        let apps = args.only_apps.clone();
        sources.push((Channel::Others, tyst_runtime::sources::meeting_apps_audio(apps).ok_or_else(no_system_audio)?));
        echo_reference = tyst_runtime::sources::meeting_apps_echo_reference();
    } else if args.system {
        sources.push((Channel::Others, system_source()?));
    }
    if sources.is_empty() {
        bail!("pass --mic/--me and/or --system/--others");
    }

    let rt = setup::load(&args.engine)?;
    let (tx, rx) = mpsc::channel();
    let opts = MeetingOptions {
        transcripts_dir: args.out_dir.clone(),
        labels: SpeakerLabels::default(),
        app: app_name(),
        mode: rt.mode,
        sources,
        echo_cancellation: !args.no_echo_cancellation,
        echo_reference,
    };
    let meeting = Meeting::start(&rt, opts, tx)?;
    let stop = Arc::new(AtomicBool::new(false));
    if args.seconds.is_none() && finished.is_empty() {
        let stop = stop.clone();
        eprintln!("recording… press Enter to stop");
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = std::io::stdin().read_line(&mut line);
            stop.store(true, Ordering::SeqCst);
        });
    }
    let deadline = args.seconds.map(|s| Instant::now() + Duration::from_secs_f64(s));
    let print = |e: MeetingEvent| match e {
        MeetingEvent::Final(s) if !args.quiet => {
            println!("[{:>7.1}s] {:<6} {}", s.start.as_secs_f32(), format!("{:?}", s.channel), s.text)
        }
        MeetingEvent::CaptureError { channel, message } => eprintln!("{channel:?} capture: {message}"),
        MeetingEvent::Error { message, .. } => eprintln!("error: {message}"),
        _ => {}
    };
    loop {
        if stop.load(Ordering::SeqCst)
            || deadline.is_some_and(|d| Instant::now() >= d)
            || (!finished.is_empty() && finished.iter().all(|f| f.load(Ordering::SeqCst)))
        {
            break;
        }
        if let Ok(e) = rx.recv_timeout(Duration::from_millis(100)) {
            print(e);
        }
    }
    let stopped = meeting.stop()?;
    for e in rx.try_iter() {
        print(e);
    }
    let path = stopped.save(args.title)?;
    eprintln!("saved {}", path.display());
    Ok(())
}

pub(crate) fn mic_source() -> Result<SourceFactory> {
    tyst_runtime::sources::microphone().ok_or_else(|| anyhow::anyhow!("built without microphone support"))
}

fn system_source() -> Result<SourceFactory> {
    tyst_runtime::sources::system_audio().ok_or_else(no_system_audio)
}

fn no_system_audio() -> anyhow::Error {
    anyhow::anyhow!("system audio capture is not available in this build")
}
