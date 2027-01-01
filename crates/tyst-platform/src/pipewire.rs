//! Linux capture through PipeWire (SPEC 10.2): the default source for Me, and the monitor of the
//! default sink for Others (everything the computer plays).
//!
//! With an app list ([`PipeWireSource::only_apps`], SPEC 15 q7) Others records only the apps that
//! match it, so music and notification sounds stay out of the transcript. The stream is not
//! auto-connected then: Tyst watches the PipeWire registry and links the output ports of every
//! matching app's playback stream to its own input ports, next to the app's own link to the
//! speakers. Apps that start or stop playing while recording are linked or dropped as they come
//! and go; while none plays, Others is silent.
//!
//! Streams are auto-connected without a target, so the session manager (WirePlumber) links them
//! to the current default device and moves them when the default changes or a headset is
//! unplugged; the session keeps running across device switches. PipeWire converts to mono f32 at
//! the graph rate; resampling to 16 kHz happens in the core.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::properties::properties;
use pw::spa;
use spa::param::format::{MediaSubtype, MediaType};
use spa::param::format_utils;
use spa::pod::Pod;

use crate::mic_watch::app_matches;
use crate::{AudioChunk, AudioSource, CaptureError, Channel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The default input (microphone).
    DefaultSource,
    /// The monitor of the default output: system audio.
    DefaultSinkMonitor,
    /// The playback streams of the apps matching this list (part of the name or binary, as in
    /// meeting detection), linked by Tyst itself.
    Apps(Vec<String>),
}

pub struct PipeWireSource {
    channel: Channel,
    target: Target,
    rate: Arc<AtomicU32>,
    /// Set by the stream when it fails; `poll` restarts it.
    failed: Arc<Mutex<Option<String>>>,
    running: Option<Running>,
    sink: Option<Sender<AudioChunk>>,
}

struct Running {
    quit: pw::channel::Sender<()>,
    thread: JoinHandle<()>,
}

impl PipeWireSource {
    pub fn new(channel: Channel, target: Target) -> Self {
        Self { channel, target, rate: Arc::new(AtomicU32::new(0)), failed: Arc::default(), running: None, sink: None }
    }

    /// Microphone (Me).
    pub fn microphone() -> Self {
        Self::new(Channel::Me, Target::DefaultSource)
    }

    /// System audio (Others).
    pub fn system_audio() -> Self {
        Self::new(Channel::Others, Target::DefaultSinkMonitor)
    }

    /// System audio from the apps matching `apps` only (Others).
    pub fn only_apps(apps: Vec<String>) -> Self {
        Self::new(Channel::Others, Target::Apps(apps))
    }

    fn spawn(&mut self, sink: Sender<AudioChunk>) -> Result<(), CaptureError> {
        let (quit_tx, quit_rx) = pw::channel::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);
        let (channel, target, rate, failed) =
            (self.channel, self.target.clone(), self.rate.clone(), self.failed.clone());
        *failed.lock().expect("lock") = None;
        let thread = std::thread::Builder::new()
            .name(format!("tyst-pipewire-{channel:?}"))
            .spawn(move || {
                let result = run_stream(channel, target, sink, rate, failed, quit_rx, &ready_tx);
                if let Err(e) = result {
                    let _ = ready_tx.send(Err(e));
                }
            })
            .map_err(|e| CaptureError::Device(e.to_string()))?;
        match ready_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => {
                self.running = Some(Running { quit: quit_tx, thread });
                Ok(())
            }
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(CaptureError::Device(format!("pipewire: {e}")))
            }
            Err(_) => {
                let _ = quit_tx.send(());
                // Wait for the stream thread to end rather than leaving it behind with the sink.
                let deadline = std::time::Instant::now() + Duration::from_secs(5);
                while !thread.is_finished() && std::time::Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                if thread.is_finished() {
                    let _ = thread.join();
                } else {
                    log::error!("{channel:?}: PipeWire stream thread did not stop within 5 s; leaving it");
                }
                Err(CaptureError::Device("pipewire: no answer from the PipeWire daemon".into()))
            }
        }
    }
}

impl AudioSource for PipeWireSource {
    fn start(&mut self, sink: Sender<AudioChunk>) -> Result<(), CaptureError> {
        self.stop()?;
        self.sink = Some(sink.clone());
        self.spawn(sink)
    }

    fn stop(&mut self) -> Result<(), CaptureError> {
        if let Some(r) = self.running.take() {
            let _ = r.quit.send(());
            let _ = r.thread.join();
        }
        Ok(())
    }

    fn sample_rate(&self) -> u32 {
        self.rate.load(Ordering::SeqCst)
    }

    fn device_name(&self) -> String {
        match &self.target {
            Target::DefaultSource => "PipeWire default source".into(),
            Target::DefaultSinkMonitor => "PipeWire default sink monitor".into(),
            Target::Apps(_) => "PipeWire meeting apps".into(),
        }
    }

    /// Restarts the stream after an error (e.g. the daemon restarted).
    fn poll(&mut self) -> Result<(), CaptureError> {
        let failure = self.failed.lock().expect("lock").take();
        let Some(reason) = failure else { return Ok(()) };
        log::warn!("{:?} PipeWire stream failed ({reason}), restarting", self.channel);
        self.stop()?;
        match self.sink.clone() {
            Some(sink) => self.spawn(sink),
            None => Ok(()),
        }
    }
}

impl Drop for PipeWireSource {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

struct StreamData {
    format: spa::param::audio::AudioInfoRaw,
    channel: Channel,
    sink: Sender<AudioChunk>,
    rate: Arc<AtomicU32>,
}

fn run_stream(
    channel: Channel,
    target: Target,
    sink: Sender<AudioChunk>,
    rate: Arc<AtomicU32>,
    failed: Arc<Mutex<Option<String>>>,
    quit: pw::channel::Receiver<()>,
    ready: &mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(|e| e.to_string())?;
    let context = pw::context::ContextRc::new(&mainloop, None).map_err(|e| e.to_string())?;
    let core = context.connect_rc(None).map_err(|e| e.to_string())?;

    let node = match &target {
        Target::DefaultSource => "tyst-microphone".to_string(),
        Target::DefaultSinkMonitor => "tyst-system-audio".to_string(),
        // Unique, so the registry listener can tell this stream's node from another Tyst's.
        Target::Apps(_) => format!("tyst-meeting-apps-{}", std::process::id()),
    };
    let mut props = properties! {
        *pw::keys::MEDIA_TYPE => "Audio",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::MEDIA_ROLE => "Communication",
        *pw::keys::APP_NAME => "Tyst",
        *pw::keys::NODE_NAME => node.as_str(),
        *pw::keys::NODE_LATENCY => "1024/48000",
    };
    match &target {
        Target::DefaultSinkMonitor => props.insert(*pw::keys::STREAM_CAPTURE_SINK, "true"),
        // Tyst links this one itself; the session manager must leave it alone.
        Target::Apps(_) => props.insert(*pw::keys::NODE_AUTOCONNECT, "false"),
        Target::DefaultSource => {}
    }
    let stream = pw::stream::StreamBox::new(&core, &node, props).map_err(|e| e.to_string())?;

    // Meeting apps: follow the registry and keep the links up to date. Dropped before `core`.
    let app_links = match &target {
        Target::Apps(apps) => Some(AppLinker::start(mainloop.loop_(), &core, apps.clone(), node.clone())?),
        _ => None,
    };

    let data = StreamData { format: Default::default(), channel, sink, rate };
    let _listener = stream
        .add_local_listener_with_user_data(data)
        .state_changed(move |_, _, _, new| {
            if let pw::stream::StreamState::Error(e) = new {
                log::warn!("{channel:?} PipeWire stream error: {e}");
                *failed.lock().expect("lock") = Some(e);
            }
        })
        .param_changed(|_, data, id, param| {
            let Some(param) = param else { return };
            if id != spa::param::ParamType::Format.as_raw() {
                return;
            }
            let Ok((MediaType::Audio, MediaSubtype::Raw)) = format_utils::parse_format(param) else { return };
            if data.format.parse(param).is_ok() {
                data.rate.store(data.format.rate(), Ordering::SeqCst);
                log::info!(
                    "{:?} PipeWire format: {} Hz, {} channel(s)",
                    data.channel,
                    data.format.rate(),
                    data.format.channels()
                );
            }
        })
        .process(|stream, data| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let datas = buffer.datas_mut();
            let Some(d) = datas.first_mut() else { return };
            let channels = data.format.channels().max(1) as usize;
            let rate = data.format.rate();
            let size = d.chunk().size() as usize;
            let offset = d.chunk().offset() as usize;
            let Some(bytes) = d.data() else { return };
            let end = (offset + size).min(bytes.len());
            if rate == 0 || end <= offset {
                return;
            }
            let samples: Vec<f32> =
                bytes[offset..end].as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
            let frames: Vec<f32> =
                samples.chunks_exact(channels).map(|f| f.iter().sum::<f32>() / channels as f32).collect();
            let _ = data.sink.send(AudioChunk {
                channel: data.channel,
                sample_rate: rate,
                samples: frames,
                captured_at: Instant::now(),
            });
        })
        .register()
        .map_err(|e| e.to_string())?;

    // Mono f32; rate left open, so the graph rate is used. Linked by hand (meeting apps), the
    // stream takes stereo instead, so each app channel goes to its own port and the process
    // callback averages them, rather than the input port's mixer summing left and right.
    let mut info = spa::param::audio::AudioInfoRaw::new();
    info.set_format(spa::param::audio::AudioFormat::F32LE);
    if matches!(target, Target::Apps(_)) {
        info.set_channels(2);
        let mut position = [0; spa::sys::SPA_AUDIO_MAX_CHANNELS as usize];
        position[0] = spa::sys::SPA_AUDIO_CHANNEL_FL;
        position[1] = spa::sys::SPA_AUDIO_CHANNEL_FR;
        info.set_position(position);
    } else {
        info.set_channels(1);
    }
    let obj = spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
        id: spa::param::ParamType::EnumFormat.as_raw(),
        properties: info.into(),
    };
    let values: Vec<u8> =
        spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &spa::pod::Value::Object(obj))
            .map_err(|e| format!("{e:?}"))?
            .0
            .into_inner();
    let mut params = [Pod::from_bytes(&values).ok_or("format pod")?];
    let mut flags = pw::stream::StreamFlags::MAP_BUFFERS;
    if app_links.is_none() {
        flags |= pw::stream::StreamFlags::AUTOCONNECT;
    }
    stream.connect(spa::utils::Direction::Input, None, flags, &mut params).map_err(|e| e.to_string())?;

    let _quit = quit.attach(mainloop.loop_(), {
        let mainloop = mainloop.clone();
        move |()| mainloop.quit()
    });
    let _ = ready.send(Ok(()));
    mainloop.run();
    drop(app_links);
    Ok(())
}

/// One link from an app's output port to one of Tyst's input ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct LinkSpec {
    out_node: u32,
    out_port: u32,
    in_node: u32,
    in_port: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NodeKind {
    /// Some app's playback stream (`Stream/Output/Audio`).
    Playback,
    /// Tyst's own capture stream.
    Own,
}

#[derive(Debug, Clone)]
struct NodeInfo {
    kind: NodeKind,
    client: u32,
    /// `application.name`, `application.process.binary`, `application.process.id` on the node
    /// (PulseAudio clients such as browsers set them there); empty when only the client has them.
    name: String,
    binary: String,
    pid: u32,
}

#[derive(Debug, Clone)]
struct PortInfo {
    node: u32,
    output: bool,
    /// `audio.channel`: FL, FR, MONO, ...
    channel: String,
}

/// The part of the PipeWire graph that decides which links Others needs.
#[derive(Debug, Default)]
struct AppGraph {
    own_pid: u32,
    own_node_name: String,
    /// client id -> (application.name, application.process.binary, pid)
    clients: BTreeMap<u32, (String, String, u32)>,
    nodes: BTreeMap<u32, NodeInfo>,
    ports: BTreeMap<u32, PortInfo>,
}

impl AppGraph {
    fn new(own_node_name: String) -> Self {
        Self { own_pid: std::process::id(), own_node_name, ..Default::default() }
    }

    fn add(&mut self, id: u32, type_: &pw::types::ObjectType, get: impl Fn(&str) -> Option<String>) {
        use pw::types::ObjectType;
        let text = |k: &str| get(k).unwrap_or_default();
        let number = |k: &str| get(k).and_then(|v| v.parse::<u32>().ok());
        match type_ {
            ObjectType::Client => {
                let pid = number("application.process.id").or_else(|| number("pipewire.sec.pid")).unwrap_or(0);
                self.clients.insert(id, (text("application.name"), text("application.process.binary"), pid));
            }
            ObjectType::Node => {
                let kind = if get("node.name").as_deref() == Some(self.own_node_name.as_str()) {
                    NodeKind::Own
                } else if get("media.class").as_deref() == Some("Stream/Output/Audio") {
                    NodeKind::Playback
                } else {
                    return;
                };
                self.nodes.insert(
                    id,
                    NodeInfo {
                        kind,
                        client: number("client.id").unwrap_or(u32::MAX),
                        name: text("application.name"),
                        binary: text("application.process.binary"),
                        pid: number("application.process.id").unwrap_or(0),
                    },
                );
            }
            ObjectType::Port => {
                // Monitor ports copy an input; only the stream's real outputs carry the app's sound.
                if get("port.monitor").as_deref() == Some("true") {
                    return;
                }
                let Some(node) = number("node.id") else { return };
                let output = match get("port.direction").as_deref() {
                    Some("out") => true,
                    Some("in") => false,
                    _ => return,
                };
                self.ports.insert(id, PortInfo { node, output, channel: text("audio.channel") });
            }
            _ => {}
        }
    }

    /// The full properties of a playback node, from its info (the registry only announces a few:
    /// `application.name`, but not the binary or pid).
    fn update_node(&mut self, id: u32, get: impl Fn(&str) -> Option<String>) {
        let Some(node) = self.nodes.get_mut(&id) else { return };
        if let Some(name) = get("application.name") {
            node.name = name;
        }
        if let Some(binary) = get("application.process.binary") {
            node.binary = binary;
        }
        if let Some(pid) = get("application.process.id").and_then(|v| v.parse().ok()) {
            node.pid = pid;
        }
    }

    fn remove(&mut self, id: u32) {
        self.clients.remove(&id);
        self.nodes.remove(&id);
        self.ports.remove(&id);
    }

    /// Name, binary and pid of a playback node, from the node or else its client.
    fn identity(&self, node: &NodeInfo) -> (String, String, u32) {
        let (c_name, c_binary, c_pid) = self.clients.get(&node.client).cloned().unwrap_or_default();
        let pick = |a: &str, b: String| if a.is_empty() { b } else { a.to_string() };
        (pick(&node.name, c_name), pick(&node.binary, c_binary), if node.pid != 0 { node.pid } else { c_pid })
    }

    /// Playback nodes of other processes that match `apps`, with the name to log.
    fn matching(&self, apps: &[String]) -> BTreeMap<u32, String> {
        self.nodes
            .iter()
            .filter(|(_, n)| n.kind == NodeKind::Playback)
            .filter_map(|(&id, n)| {
                let (name, binary, pid) = self.identity(n);
                let ours = pid == self.own_pid;
                if ours || !(app_matches(&name, apps) || app_matches(&binary, apps)) {
                    return None;
                }
                Some((id, if name.is_empty() { binary } else { name }))
            })
            .collect()
    }

    /// Every link Others needs now: each output port of a matching app to Tyst's input port of
    /// the same channel, or to all of them (a mono app, or a channel Tyst has no port for).
    fn wanted(&self, apps: &[String]) -> BTreeSet<LinkSpec> {
        let Some(own) = self.nodes.iter().find(|(_, n)| n.kind == NodeKind::Own).map(|(&id, _)| id) else {
            return BTreeSet::new();
        };
        let inputs: Vec<(u32, &PortInfo)> =
            self.ports.iter().filter(|(_, p)| p.node == own && !p.output).map(|(&id, p)| (id, p)).collect();
        let mut links = BTreeSet::new();
        for node in self.matching(apps).into_keys() {
            for (&out_port, port) in self.ports.iter().filter(|(_, p)| p.node == node && p.output) {
                let same: Vec<u32> =
                    inputs.iter().filter(|(_, p)| p.channel == port.channel).map(|(id, _)| *id).collect();
                let targets = if same.is_empty() { inputs.iter().map(|(id, _)| *id).collect() } else { same };
                for in_port in targets {
                    links.insert(LinkSpec { out_node: node, out_port, in_node: own, in_port });
                }
            }
        }
        links
    }
}

/// Keeps Tyst's meeting-apps stream linked to every matching app's playback stream.
///
/// The registry announces a playback node with its `application.name` only; the node is bound
/// to read its full properties (binary and pid) as well, since browsers and Electron apps all
/// reach PipeWire through `pipewire-pulse`, whose client objects say little about the app.
struct AppLinker<'l> {
    _listener: pw::registry::Listener,
    _registry: pw::registry::RegistryRc,
    state: Rc<RefCell<LinkerState>>,
    /// Runs a reconcile from the main loop after a link was refused or removed.
    _relink: pw::channel::AttachedReceiver<'l, ()>,
}

/// How often Tyst tries one link before giving up on it (until the app's ports change).
const LINK_ATTEMPTS: u32 = 3;

struct LinkerState {
    graph: AppGraph,
    apps: Vec<String>,
    /// Links Tyst asked for, with a listener that reports a refused or removed link to `lost`.
    links: BTreeMap<LinkSpec, (pw::link::Link, pw::proxy::ProxyListener)>,
    /// Links the server refused or removed, filled from their proxies' callbacks and handled by
    /// the next reconcile.
    lost: Rc<RefCell<Vec<LinkSpec>>>,
    /// Asks the main loop for that reconcile. A proxy callback must not reconcile itself: that
    /// would drop the link's listener, and with it the closure that is running.
    relink: pw::channel::Sender<()>,
    retries: Retries,
    /// Playback nodes bound for their full properties.
    bound: BTreeMap<u32, (pw::node::Node, pw::node::NodeListener)>,
    /// The apps linked last time, for the log.
    linked: Vec<String>,
}

impl<'l> AppLinker<'l> {
    fn start(
        loop_: &'l pw::loop_::Loop,
        core: &pw::core::CoreRc,
        apps: Vec<String>,
        own_node_name: String,
    ) -> Result<Self, String> {
        let registry = core.get_registry_rc().map_err(|e| e.to_string())?;
        let (relink_tx, relink_rx) = pw::channel::channel::<()>();
        let state = Rc::new(RefCell::new(LinkerState {
            graph: AppGraph::new(own_node_name),
            apps,
            links: BTreeMap::new(),
            lost: Rc::default(),
            relink: relink_tx,
            retries: Retries::default(),
            bound: BTreeMap::new(),
            linked: Vec::new(),
        }));
        let relink = relink_rx.attach(loop_, {
            let (weak, core) = (Rc::downgrade(&state), core.clone());
            move |()| {
                if let Some(state) = weak.upgrade() {
                    state.borrow_mut().reconcile(&core);
                }
            }
        });
        log::info!("system audio: only meeting apps; waiting for one to play");
        let (added, removed) = (state.clone(), state.clone());
        let (core_a, core_r) = (core.clone(), core.clone());
        let binder = registry.clone();
        let listener = registry
            .add_listener_local()
            .global(move |global| {
                let Some(props) = global.props else { return };
                let mut s = added.borrow_mut();
                s.graph.add(global.id, &global.type_, |k| props.get(k).map(str::to_string));
                if s.graph.nodes.get(&global.id).is_some_and(|n| n.kind == NodeKind::Playback) {
                    match binder.bind::<pw::node::Node, _>(global) {
                        Ok(node) => {
                            let (id, weak, core) = (global.id, Rc::downgrade(&added), core_a.clone());
                            let listener = node
                                .add_listener_local()
                                .info(move |info| {
                                    let (Some(state), Some(props)) = (weak.upgrade(), info.props()) else { return };
                                    let mut s = state.borrow_mut();
                                    s.graph.update_node(id, |k| props.get(k).map(str::to_string));
                                    s.reconcile(&core);
                                })
                                .register();
                            s.bound.insert(global.id, (node, listener));
                        }
                        Err(e) => log::warn!("system audio: reading a playback stream failed: {e}"),
                    }
                }
                s.reconcile(&core_a);
            })
            .global_remove(move |id| {
                let mut s = removed.borrow_mut();
                s.bound.remove(&id);
                s.graph.remove(id);
                s.reconcile(&core_r);
            })
            .register();
        Ok(Self { _listener: listener, _registry: registry, state, _relink: relink })
    }
}

impl Drop for AppLinker<'_> {
    fn drop(&mut self) {
        // Our links go when this client disconnects (they do not linger); drop the proxies first.
        let mut s = self.state.borrow_mut();
        s.lost.borrow_mut().clear();
        s.links.clear();
        s.bound.clear();
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Retry {
    /// Ask for the link again.
    Again,
    /// This failure used up the attempts.
    GiveUp,
    /// Already given up on.
    GaveUp,
}

/// Failed attempts per wanted link, so a link PipeWire keeps refusing is not asked for forever.
#[derive(Debug, Default)]
struct Retries(BTreeMap<LinkSpec, u32>);

impl Retries {
    fn failed(&mut self, spec: LinkSpec) -> Retry {
        let n = self.0.entry(spec).or_insert(0);
        *n += 1;
        match (*n).cmp(&LINK_ATTEMPTS) {
            std::cmp::Ordering::Less => Retry::Again,
            std::cmp::Ordering::Equal => Retry::GiveUp,
            std::cmp::Ordering::Greater => Retry::GaveUp,
        }
    }

    fn given_up(&self, spec: &LinkSpec) -> bool {
        self.0.get(spec).is_some_and(|&n| n >= LINK_ATTEMPTS)
    }

    /// Forgets links no longer wanted: when the app's ports come back, it starts afresh.
    fn keep_only(&mut self, wanted: &BTreeSet<LinkSpec>) {
        self.0.retain(|spec, _| wanted.contains(spec));
    }
}

impl LinkerState {
    fn reconcile(&mut self, core: &pw::core::CoreRc) {
        let wanted = self.graph.wanted(&self.apps);
        // Refused or removed links: forget them, so they are asked for again below.
        let lost: Vec<LinkSpec> = std::mem::take(&mut *self.lost.borrow_mut());
        for spec in lost {
            if self.links.remove(&spec).is_none() || !wanted.contains(&spec) {
                continue;
            }
            match self.retries.failed(spec) {
                Retry::Again => {
                    log::warn!("system audio: a meeting app's link was refused or removed, linking it again")
                }
                Retry::GiveUp => log::error!(
                    "system audio: PipeWire refused a meeting app's link {LINK_ATTEMPTS} times; its sound is missing \
                     from Others until it plays again"
                ),
                Retry::GaveUp => {}
            }
        }
        self.retries.keep_only(&wanted);
        let stale: Vec<LinkSpec> = self.links.keys().filter(|l| !wanted.contains(l)).copied().collect();
        for spec in stale {
            let Some((link, _listener)) = self.links.remove(&spec) else { continue };
            // A port that is gone took its links with it; otherwise remove ours on the server.
            if self.graph.ports.contains_key(&spec.out_port) && self.graph.ports.contains_key(&spec.in_port) {
                let _ = core.destroy_object(link);
            }
        }
        for spec in wanted {
            if self.links.contains_key(&spec) || self.retries.given_up(&spec) {
                continue;
            }
            let props = properties! {
                "link.output.node" => spec.out_node.to_string(),
                "link.output.port" => spec.out_port.to_string(),
                "link.input.node" => spec.in_node.to_string(),
                "link.input.port" => spec.in_port.to_string(),
                "object.linger" => "false",
            };
            match core.create_object::<pw::link::Link>("link-factory", &props) {
                Ok(link) => {
                    let listener = self.watch(spec, &link);
                    self.links.insert(spec, (link, listener));
                }
                // Not sent at all: tried again on the next change in the graph.
                Err(e) => log::warn!("system audio: linking a meeting app failed: {e}"),
            }
        }
        self.log_linked();
    }

    /// Reports a link the server refuses (an error on its proxy) or removes, and relinks.
    fn watch(&self, spec: LinkSpec, link: &pw::link::Link) -> pw::proxy::ProxyListener {
        let lose = {
            let (lost, relink) = (self.lost.clone(), self.relink.clone());
            move || {
                lost.borrow_mut().push(spec);
                let _ = relink.send(());
            }
        };
        let lose = Rc::new(lose);
        let on_error = lose.clone();
        pw::proxy::ProxyT::upcast_ref(link)
            .add_listener_local()
            .error(move |_, res, message| {
                log::warn!("system audio: PipeWire refused a link ({res}: {message})");
                on_error();
            })
            .removed(move || lose())
            .register()
    }

    fn log_linked(&mut self) {
        let mut linked: Vec<String> = self
            .graph
            .matching(&self.apps)
            .into_iter()
            .filter(|(id, _)| self.links.keys().any(|l| l.out_node == *id))
            .map(|(_, name)| name)
            .collect();
        linked.sort();
        linked.dedup();
        if linked != self.linked {
            if linked.is_empty() {
                log::info!("system audio: no meeting app is playing, Others is silent");
            } else {
                log::info!("system audio: recording {}", linked.join(", "));
            }
            self.linked = linked;
        }
    }
}

#[cfg(test)]
mod tests {
    use pw::types::ObjectType;

    use super::*;

    fn add(g: &mut AppGraph, id: u32, type_: ObjectType, props: &[(&str, &str)]) {
        g.add(id, &type_, |k| props.iter().find(|(key, _)| *key == k).map(|(_, v)| v.to_string()));
    }

    fn graph() -> AppGraph {
        let mut g = AppGraph::new("tyst-meeting-apps-1".into());
        g.own_pid = 1;
        // Tyst's own stereo capture stream.
        add(
            &mut g,
            10,
            ObjectType::Node,
            &[("node.name", "tyst-meeting-apps-1"), ("media.class", "Stream/Input/Audio")],
        );
        add(&mut g, 11, ObjectType::Port, &[("node.id", "10"), ("port.direction", "in"), ("audio.channel", "FL")]);
        add(&mut g, 12, ObjectType::Port, &[("node.id", "10"), ("port.direction", "in"), ("audio.channel", "FR")]);
        // Firefox (PulseAudio client: identity on the node), stereo, with monitor ports.
        add(
            &mut g,
            20,
            ObjectType::Node,
            &[
                ("media.class", "Stream/Output/Audio"),
                ("application.name", "Firefox"),
                ("application.process.binary", "firefox"),
                ("application.process.id", "300"),
            ],
        );
        add(&mut g, 21, ObjectType::Port, &[("node.id", "20"), ("port.direction", "out"), ("audio.channel", "FL")]);
        add(&mut g, 22, ObjectType::Port, &[("node.id", "20"), ("port.direction", "out"), ("audio.channel", "FR")]);
        add(
            &mut g,
            23,
            ObjectType::Port,
            &[("node.id", "20"), ("port.direction", "out"), ("audio.channel", "FL"), ("port.monitor", "true")],
        );
        // Spotify, not in the list.
        add(
            &mut g,
            30,
            ObjectType::Node,
            &[
                ("media.class", "Stream/Output/Audio"),
                ("application.name", "spotify"),
                ("application.process.id", "400"),
            ],
        );
        add(&mut g, 31, ObjectType::Port, &[("node.id", "30"), ("port.direction", "out"), ("audio.channel", "FL")]);
        // A native client with a mono stream: identity only on the client.
        add(
            &mut g,
            40,
            ObjectType::Client,
            &[("application.name", "Zoom"), ("application.process.binary", "zoom"), ("application.process.id", "500")],
        );
        add(&mut g, 41, ObjectType::Node, &[("media.class", "Stream/Output/Audio"), ("client.id", "40")]);
        add(&mut g, 42, ObjectType::Port, &[("node.id", "41"), ("port.direction", "out"), ("audio.channel", "MONO")]);
        // A sink: never linked.
        add(&mut g, 50, ObjectType::Node, &[("media.class", "Audio/Sink"), ("application.name", "zoom")]);
        g
    }

    fn apps(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn spec(out_node: u32, out_port: u32, in_port: u32) -> LinkSpec {
        LinkSpec { out_node, out_port, in_node: 10, in_port }
    }

    #[test]
    fn links_matching_apps_channel_by_channel() {
        let g = graph();
        let wanted: Vec<LinkSpec> = g.wanted(&apps(&["firefox", "zoom"])).into_iter().collect();
        assert_eq!(wanted, vec![spec(20, 21, 11), spec(20, 22, 12), spec(41, 42, 11), spec(41, 42, 12)]);
        assert_eq!(g.matching(&apps(&["zoom"])).into_values().collect::<Vec<_>>(), vec!["Zoom".to_string()]);
    }

    #[test]
    fn matches_pulse_streams_by_the_full_node_properties() {
        let mut g = graph();
        // pipewire-pulse: the registry shows the node's application.name only, and the client's
        // pid is pipewire-pulse's own.
        add(&mut g, 70, ObjectType::Client, &[("application.name", "WEBRTC VoiceEngine"), ("pipewire.sec.pid", "900")]);
        add(
            &mut g,
            71,
            ObjectType::Node,
            &[("media.class", "Stream/Output/Audio"), ("client.id", "70"), ("application.name", "WEBRTC VoiceEngine")],
        );
        add(&mut g, 72, ObjectType::Port, &[("node.id", "71"), ("port.direction", "out"), ("audio.channel", "MONO")]);
        assert!(g.matching(&apps(&["chrome"])).is_empty());
        let full = [("application.process.binary", "chrome"), ("application.process.id", "901")];
        g.update_node(71, |k| full.iter().find(|(key, _)| *key == k).map(|(_, v)| v.to_string()));
        assert_eq!(g.matching(&apps(&["chrome"])).into_keys().collect::<Vec<_>>(), vec![71]);
    }

    #[test]
    fn retries_a_refused_link_a_few_times_then_gives_up_until_the_app_returns() {
        let mut r = Retries::default();
        let (a, b) = (spec(20, 21, 11), spec(20, 22, 12));
        assert_eq!(r.failed(a), Retry::Again);
        assert_eq!(r.failed(a), Retry::Again);
        assert!(!r.given_up(&a));
        assert_eq!(r.failed(a), Retry::GiveUp);
        assert!(r.given_up(&a) && !r.given_up(&b));
        assert_eq!(r.failed(a), Retry::GaveUp);
        // Still wanted: still given up. Gone (the app stopped), then back: a fresh start.
        r.keep_only(&[a, b].into_iter().collect());
        assert!(r.given_up(&a));
        r.keep_only(&[b].into_iter().collect());
        assert!(!r.given_up(&a));
    }

    #[test]
    fn leaves_out_other_apps_our_own_streams_and_waits_for_our_node() {
        let mut g = graph();
        assert!(g.wanted(&apps(&["teams"])).is_empty());
        // A playback stream of Tyst itself is never recorded.
        add(
            &mut g,
            60,
            ObjectType::Node,
            &[("media.class", "Stream/Output/Audio"), ("application.name", "firefox"), ("application.process.id", "1")],
        );
        add(&mut g, 61, ObjectType::Port, &[("node.id", "60"), ("port.direction", "out"), ("audio.channel", "FL")]);
        assert!(g.wanted(&apps(&["firefox"])).iter().all(|l| l.out_node == 20));
        // Ports go away with their app; without our own node there is nothing to link to.
        g.remove(21);
        g.remove(22);
        assert!(g.wanted(&apps(&["firefox"])).is_empty());
        g.remove(10);
        assert!(g.wanted(&apps(&["zoom"])).is_empty());
    }
}
