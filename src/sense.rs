//! Two small models that listen to the sound itself, not the words. Both
//! are off unless the settings ask for them, and without them everything
//! works as before.
//!
//! - [`Hearer`] (Silero VAD) tells a voice from any other sound, so that a
//!   fan, music or typing does not keep a sentence open
//!   (`voice.detector = "neural"`).
//! - [`Turn`] (Smart Turn) tells at a short pause whether the user has
//!   finished or is only thinking (`voice.smart_turn`).
//!
//! They run in this process on `tract`, an ONNX engine written in Rust.
//! Each has a thread of its own ([`Worker`]), which the microphone waits for
//! only briefly: an answer that is late counts as none, and a model that
//! fails is left alone until the microphone is opened again.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};
use tokio::sync::mpsc::{UnboundedReceiver, error::TryRecvError, unbounded_channel};
use tract_onnx::prelude::*;

use crate::config::{self, Detector, Voice};
use crate::stt::{Expect, download};
use crate::voice::{FRAME, FRAME_MS, Manner, SAMPLE_RATE, Vad, VadEvent};

/// A probability from here on is a yes, as both models' makers have it.
const YES: f32 = 0.5;
/// The longest an answer is waited for.
const ANSWER_WITHIN: Duration = Duration::from_millis(150);
/// Frames a model may be behind the microphone, one second, before it is
/// taken to be too slow for this computer.
const MOST_BEHIND: u64 = 50;

// --- The files -------------------------------------------------------------

/// One fixed file of a model's makers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct File {
    /// What the model is called in messages.
    pub name: &'static str,
    /// The thread it runs on.
    thread: &'static str,
    file: &'static str,
    url: &'static str,
    pub bytes: u64,
    sha256: &'static str,
    /// How the file begins.
    magic: &'static [u8],
}

/// Silero VAD for 16 kHz, MIT. Of its makers' several files this is the one
/// without an `If`, which `tract` cannot translate, and the one it is known
/// to give the same answers on as ONNX Runtime does.
pub static HEARER: File = File {
    name: "Silero VAD",
    thread: "gesit-hearer",
    file: "silero_vad_openvino_16k.onnx",
    url: "https://raw.githubusercontent.com/snakers4/silero-vad/1a26f187f9dbc77d9dcaee0bfefafcc092ef7970/src/silero_vad/data/silero_vad_openvino_16k.onnx",
    bytes: 1_288_203,
    sha256: "7776b81ad1b0350c15d7f1555943b9232eb53e9ca5d989c6d0cea9ebc8664d87",
    magic: &[0x08, 0x08],
};

/// Smart Turn v3.2, BSD 2-Clause. The file its makers call the one for the
/// graphics card, because it is not quantized: the quantized one, a quarter
/// of the size, must not be used with this `tract`, which folds the
/// `Softmax` of quantized attention into a table and answers nonsense.
pub static TURN: File = File {
    name: "Smart Turn",
    thread: "gesit-turn",
    file: "smart-turn-v3.2-gpu.onnx",
    url: "https://huggingface.co/pipecat-ai/smart-turn-v3/resolve/f766f81d3cfdf7737ac64aad813d91bbfd56bf93/smart-turn-v3.2-gpu.onnx",
    bytes: 32_411_198,
    sha256: "ab8dc64b88713f90b571c15b714bd1330e6c883cad8763dacf65c9376dc539be",
    magic: &[0x08, 0x0a],
};

impl File {
    pub fn path(&self) -> PathBuf {
        config::data_dir().join("sense").join(self.file)
    }

    fn megabytes(&self) -> u64 {
        self.bytes.div_ceil(1_000_000)
    }
}

/// The model's file, downloaded the first time.
pub async fn fetch(http: &reqwest::Client, file: &File) -> Result<PathBuf> {
    // The microphone can be closed and opened again in the middle of a
    // download: whoever comes second waits for the first.
    static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = ONE_AT_A_TIME.lock().await;
    let path = file.path();
    if !path.is_file() {
        crate::log!("downloading {} ({} MB), once", file.name, file.megabytes());
        let expect = Expect::exactly(file.magic, file.sha256);
        download(http, file.url, &path, expect, |_, _| {})
            .await
            .with_context(|| format!("could not download {}", file.name))?;
    }
    Ok(path)
}

// --- Running a model -------------------------------------------------------

/// Gets a model ready to run. These are the steps of `into_optimized`, with
/// the names of the nodes made unique in between: spreading out the voice
/// detector's loop gives several the same name, which this `tract` refuses
/// in builds with its own checks on.
fn plan(mut model: InferenceModel) -> Result<Arc<TypedRunnableModel>> {
    unique_names(&mut model.nodes);
    let mut typed = model.into_typed()?;
    unique_names(&mut typed.nodes);
    but_for_names(typed.declutter())?;
    unique_names(&mut typed.nodes);
    but_for_names(typed.optimize())?;
    unique_names(&mut typed.nodes);
    typed.into_runnable()
}

fn unique_names<F: Fact, O>(nodes: &mut [Node<F, O>]) {
    let mut seen = std::collections::HashSet::new();
    for (at, node) in nodes.iter_mut().enumerate() {
        if !seen.insert(node.name.clone()) {
            node.name = format!("{}#{at}", node.name);
            seen.insert(node.name.clone());
        }
    }
}

/// A complaint about names comes after the work is done.
fn but_for_names(done: TractResult<()>) -> Result<()> {
    match done {
        Err(e) if !format!("{e:#}").to_lowercase().contains("duplicate n") => Err(e),
        _ => Ok(()),
    }
}

/// The one number a model answers with.
fn probability(answer: Option<&TValue>) -> Result<f32> {
    let answer = answer.context("the model gave no answer")?;
    let value = answer.to_plain_array_view::<f32>()?.iter().copied().next();
    match value {
        Some(value) if (0.0..=1.0).contains(&value) => Ok(value),
        other => bail!("the model answered {other:?}, which is no probability"),
    }
}

fn to_float(samples: &[i16]) -> impl Iterator<Item = f32> {
    samples.iter().map(|&sample| f32::from(sample) / 32768.0)
}

// --- Is this a voice? ------------------------------------------------------

/// Tells a voice from any other sound, 32 ms at a time.
pub struct Hearer {
    plan: Arc<TypedRunnableModel>,
    /// What the model remembers of the sound so far.
    state: Tensor,
    /// The end of the last step, which goes in front of the next.
    context: [f32; Hearer::CONTEXT],
}

impl Hearer {
    /// The samples it takes at a time.
    pub const STEP: usize = 512;
    const CONTEXT: usize = 64;
    const INPUT: usize = Self::CONTEXT + Self::STEP;
    const STATE: [usize; 3] = [2, 1, 128];

    pub fn open(path: &Path) -> Result<Self> {
        let load = || -> Result<_> {
            let model = tract_onnx::onnx()
                .model_for_path(path)?
                .with_input_fact(0, f32::fact([1, Self::INPUT]).into())?
                .with_input_fact(1, f32::fact(Self::STATE).into())?;
            plan(model)
        };
        Ok(Self {
            plan: load().with_context(|| format!("could not load {}", path.display()))?,
            state: Tensor::zero::<f32>(&Self::STATE)?,
            context: [0.0; Self::CONTEXT],
        })
    }

    /// How likely it is that somebody speaks in this step of
    /// [`Hearer::STEP`] samples, 0 to 1.
    pub fn speech(&mut self, frame: &[i16]) -> Result<f32> {
        ensure!(
            frame.len() == Self::STEP,
            "the voice detector takes 512 samples"
        );
        let mut input = self.context.to_vec();
        input.extend(to_float(frame));
        let answer = self.plan.run(tvec!(
            Tensor::from_shape(&[1, Self::INPUT], &input)?.into(),
            self.state.clone().into(),
        ))?;
        let speech = probability(answer.first())?;
        let state = answer.get(1).context("the model kept no state")?;
        ensure!(
            state.shape() == Self::STATE,
            "the model's state changed shape"
        );
        self.state = state.clone().into_tensor();
        self.context.copy_from_slice(&input[Self::STEP..]);
        Ok(speech)
    }
}

/// Cuts the microphone's frames into the steps a model takes. Between two
/// steps the last answer stands.
#[derive(Default)]
struct Steps {
    waiting: Vec<i16>,
    last: f32,
}

impl Steps {
    fn hear(
        &mut self,
        frame: &[i16],
        size: usize,
        mut model: impl FnMut(&[i16]) -> Result<f32>,
    ) -> Result<f32> {
        self.waiting.extend_from_slice(frame);
        while self.waiting.len() >= size {
            self.last = model(&self.waiting[..size])?;
            self.waiting.drain(..size);
        }
        Ok(self.last)
    }
}

/// The voice detector for the microphone's own frames.
pub fn open_hearer(path: &Path) -> Result<impl FnMut(&[i16]) -> Result<f32> + use<>> {
    let (mut hearer, mut steps) = (Hearer::open(path)?, Steps::default());
    Ok(move |frame: &[i16]| steps.hear(frame, Hearer::STEP, |step| hearer.speech(step)))
}

// --- Has the user finished? ------------------------------------------------

/// Tells from how it was said whether somebody has finished.
pub struct Turn {
    plan: Arc<TypedRunnableModel>,
    features: Features,
}

impl Turn {
    /// The audio it looks at: the last 8 seconds.
    const WINDOW: usize = 8 * SAMPLE_RATE as usize;

    pub fn open(path: &Path) -> Result<Self> {
        let load = || -> Result<_> {
            let model = tract_onnx::onnx()
                // The file writes down the shapes in between for any number
                // of recordings at once. Here it is always one.
                .with_ignore_value_info(true)
                .model_for_path(path)?
                .with_input_fact(0, f32::fact([1, MELS, Self::WINDOW / HOP]).into())?;
            plan(model)
        };
        Ok(Self {
            plan: load().with_context(|| format!("could not load {}", path.display()))?,
            features: Features::new(),
        })
    }

    /// How likely it is that the user has finished, 0 to 1. `audio` is
    /// everything they said since they began, the pause at its end included.
    pub fn finished(&self, audio: &[i16]) -> Result<f32> {
        let features = self.features.of(&last(audio, Self::WINDOW));
        let input = Tensor::from_shape(&[1, MELS, Self::WINDOW / HOP], &features)?;
        probability(self.plan.run(tvec!(input.into()))?.first())
    }
}

/// The last `length` samples, with silence in front where there are fewer.
fn last(audio: &[i16], length: usize) -> Vec<f32> {
    let kept = &audio[audio.len().saturating_sub(length)..];
    let mut out = vec![0.0; length - kept.len()];
    out.extend(to_float(kept));
    out
}

/// The sound as Whisper's models see it: how loud each of 80 pitches is,
/// every 10 ms.
struct Features {
    window: Vec<f64>,
    fft: Arc<dyn Fft<f64>>,
    filters: Vec<Filter>,
}

const FFT: usize = 400;
const HOP: usize = 160;
const MELS: usize = 80;

/// What one pitch takes from the spectrum: the weights, from this bin on.
#[derive(Debug, PartialEq)]
struct Filter {
    from: usize,
    weights: Vec<f64>,
}

impl Features {
    fn new() -> Self {
        Self {
            window: hann(FFT),
            fft: FftPlanner::new().plan_fft_forward(FFT),
            filters: filters(FFT / 2 + 1, MELS, f64::from(SAMPLE_RATE) / 2.0),
        }
    }

    /// One row for each pitch, one column for each [`HOP`] samples.
    fn of(&self, audio: &[f32]) -> Vec<f32> {
        let sound = mirrored(&levelled(audio), FFT / 2);
        // The last frame, centred on the very end, is left out.
        let columns = audio.len() / HOP;
        let mut loudness = vec![0.0; MELS * columns];
        for column in 0..columns {
            let power = self.power(&sound[column * HOP..][..FFT]);
            for (row, filter) in self.filters.iter().enumerate() {
                loudness[row * columns + column] = filter
                    .weights
                    .iter()
                    .zip(&power[filter.from..])
                    .map(|(weight, power)| weight * power)
                    .sum();
            }
        }
        scaled(&loudness)
    }

    /// How much of each frequency is in one window of sound.
    fn power(&self, sound: &[f64]) -> Vec<f64> {
        let mut bins: Vec<Complex<f64>> = sound
            .iter()
            .zip(&self.window)
            .map(|(sample, weight)| Complex::new(sample * weight, 0.0))
            .collect();
        self.fft.process(&mut bins);
        bins[..=FFT / 2].iter().map(Complex::norm_sqr).collect()
    }
}

/// The periodic Hann window.
fn hann(length: usize) -> Vec<f64> {
    (0..length)
        .map(|at| 0.5 - 0.5 * (std::f64::consts::TAU * at as f64 / length as f64).cos())
        .collect()
}

/// Around zero and always as loud, however the microphone is set.
fn levelled(audio: &[f32]) -> Vec<f64> {
    let count = audio.len().max(1) as f64;
    let mean = audio.iter().map(|&s| f64::from(s)).sum::<f64>() / count;
    let variance = audio
        .iter()
        .map(|&s| (f64::from(s) - mean).powi(2))
        .sum::<f64>()
        / count;
    let scale = (variance + 1e-7).sqrt();
    audio
        .iter()
        .map(|&s| (f64::from(s) - mean) / scale)
        .collect()
}

/// The sound with `by` samples more on each side, mirrored at its ends.
fn mirrored(sound: &[f64], by: usize) -> Vec<f64> {
    let before = sound[1..=by].iter().rev();
    let after = sound[sound.len() - 1 - by..sound.len() - 1].iter().rev();
    before.chain(sound).chain(after).copied().collect()
}

/// Loudness as ears hear it, nothing more than 80 dB below the loudest.
fn scaled(loudness: &[f64]) -> Vec<f32> {
    let logs: Vec<f64> = loudness.iter().map(|&l| l.max(1e-10).log10()).collect();
    let loudest = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    logs.iter()
        .map(|&log| ((log.max(loudest - 8.0) + 4.0) / 4.0) as f32)
        .collect()
}

/// Slaney's mel scale: even steps up to 1000 Hz, even ratios above.
fn to_mel(hertz: f64) -> f64 {
    if hertz < 1000.0 {
        hertz * 3.0 / 200.0
    } else {
        15.0 + (hertz / 1000.0).ln() * 27.0 / 6.4f64.ln()
    }
}

fn to_hertz(mel: f64) -> f64 {
    if mel < 15.0 {
        mel * 200.0 / 3.0
    } else {
        1000.0 * ((mel - 15.0) * 6.4f64.ln() / 27.0).exp()
    }
}

/// Triangles side by side on the mel scale from 0 to `highest` Hz, over a
/// spectrum of `bins` even steps to the same frequency. Each has the same
/// area.
fn filters(bins: usize, count: usize, highest: f64) -> Vec<Filter> {
    let step = to_mel(highest) / (count + 1) as f64;
    let edges: Vec<f64> = (0..count + 2)
        .map(|at| to_hertz(step * at as f64))
        .collect();
    edges
        .windows(3)
        .map(|edge| {
            let weight = |bin: usize| {
                let hertz = highest * bin as f64 / (bins - 1) as f64;
                let up = (hertz - edge[0]) / (edge[1] - edge[0]);
                let down = (edge[2] - hertz) / (edge[2] - edge[1]);
                up.min(down).max(0.0) * 2.0 / (edge[2] - edge[0])
            };
            let from = (0..bins).find(|&bin| weight(bin) > 0.0).unwrap_or(0);
            let weights = (from..bins).map(weight).take_while(|&w| w > 0.0).collect();
            Filter { from, weights }
        })
        .collect()
}

// --- Beside the microphone -------------------------------------------------

/// A model on a thread of its own, which ends when this is gone.
struct Worker {
    name: &'static str,
    questions: Sender<Vec<i16>>,
    answers: UnboundedReceiver<Result<f32>>,
    /// The model is loaded. Until then nothing is asked.
    ready: bool,
    asked: u64,
    answered: u64,
    newest: f32,
}

impl Worker {
    /// `open` loads the model, on the new thread.
    fn start<M>(
        name: &'static str,
        thread: &str,
        open: impl FnOnce() -> Result<M> + Send + 'static,
    ) -> Result<Self>
    where
        M: FnMut(&[i16]) -> Result<f32> + 'static,
    {
        let (questions, asked) = std::sync::mpsc::channel::<Vec<i16>>();
        let (out, answers) = unbounded_channel();
        std::thread::Builder::new()
            .name(thread.into())
            .spawn(move || {
                let mut model = match open() {
                    Ok(model) => model,
                    Err(e) => {
                        let _ = out.send(Err(e));
                        return;
                    }
                };
                // The first answer only says that the model is loaded.
                if out.send(Ok(0.0)).is_err() {
                    return;
                }
                while let Ok(audio) = asked.recv() {
                    let answer = model(&audio);
                    let failed = answer.is_err();
                    if out.send(answer).is_err() || failed {
                        return;
                    }
                }
            })
            .with_context(|| format!("could not start {name}"))?;
        Ok(Self {
            name,
            questions,
            answers,
            ready: false,
            asked: 0,
            answered: 0,
            newest: 0.0,
        })
    }

    fn behind(&self) -> u64 {
        self.asked - self.answered
    }

    fn note(&mut self, answer: f32) {
        if self.ready {
            self.answered += 1;
            self.newest = answer;
        } else {
            self.ready = true;
            crate::log!("{} is on", self.name);
        }
    }

    /// Takes the answers that are there.
    fn catch_up(&mut self) -> Result<()> {
        loop {
            match self.answers.try_recv() {
                Ok(answer) => self.note(answer?),
                Err(TryRecvError::Empty) => return Ok(()),
                Err(TryRecvError::Disconnected) => bail!("its thread stopped"),
            }
        }
    }

    fn ask(&mut self, audio: &[i16]) -> Result<()> {
        if self.questions.send(audio.to_vec()).is_err() {
            bail!("its thread stopped");
        }
        self.asked += 1;
        Ok(())
    }

    /// What the model says about this frame, or nothing when it is not
    /// loaded, or late. One that is still busy with earlier frames is not
    /// waited for, so that the microphone never falls behind with it.
    async fn about(&mut self, frame: &[i16]) -> Result<Option<f32>> {
        self.catch_up()?;
        if !self.ready {
            return Ok(None);
        }
        let behind = self.behind();
        if behind > MOST_BEHIND {
            bail!("it is too slow on this computer");
        }
        self.ask(frame)?;
        if behind > 0 {
            return Ok(None);
        }
        let answer = tokio::time::timeout(ANSWER_WITHIN, self.answers.recv()).await;
        match answer {
            Ok(Some(answer)) => {
                self.note(answer?);
                Ok(Some(self.newest))
            }
            Ok(None) => bail!("its thread stopped"),
            Err(_) => Ok(None),
        }
    }
}

/// Smart Turn's thread and what it was asked last.
struct Judge {
    worker: Worker,
    /// When the question of the pause in progress was put.
    waiting: Option<Instant>,
    /// The log was told that it is slow.
    told: bool,
}

impl Judge {
    fn ask(&mut self, audio: &[i16]) -> Result<()> {
        self.worker.catch_up()?;
        self.waiting = None;
        // It may still be busy with a pause that is over.
        if self.worker.ready && self.worker.behind() == 0 {
            // More than it looks at need not be copied.
            let from = audio.len().saturating_sub(Turn::WINDOW);
            self.worker.ask(&audio[from..])?;
            self.waiting = Some(Instant::now());
        }
        Ok(())
    }

    /// Its answer about the pause in progress, once. Never waited for.
    fn answer(&mut self) -> Result<Option<bool>> {
        self.worker.catch_up()?;
        let Some(asked) = self.waiting else {
            return Ok(None);
        };
        if asked.elapsed() > ANSWER_WITHIN {
            self.waiting = None;
            if !self.told {
                self.told = true;
                crate::log!(
                    "{} took longer than {} ms at a pause: the silence decides there",
                    self.worker.name,
                    ANSWER_WITHIN.as_millis()
                );
            }
            return Ok(None);
        }
        if self.worker.behind() > 0 {
            return Ok(None);
        }
        self.waiting = None;
        Ok(Some(self.worker.newest >= YES))
    }
}

/// The models the settings ask for, around the speech detector. Without any
/// it is the detector alone.
pub struct Senses {
    hearer: Option<Worker>,
    turn: Option<Judge>,
}

impl Senses {
    /// Returns at once. The models are fetched and loaded meanwhile, and
    /// used from the moment they are there.
    pub fn start(voice: &Voice, http: &reqwest::Client) -> Self {
        let hearer = (voice.detector == Detector::Neural)
            .then(|| beside(&HEARER, http, open_hearer))
            .transpose();
        let turn = voice
            .smart_turn
            .then(|| {
                beside(&TURN, http, |path| {
                    let turn = Turn::open(path)?;
                    Ok(move |audio: &[i16]| turn.finished(audio))
                })
            })
            .transpose();
        Self {
            hearer: hearer.unwrap_or_else(|e| off(&HEARER, &e)),
            turn: turn.unwrap_or_else(|e| off(&TURN, &e)).map(|worker| Judge {
                worker,
                waiting: None,
                told: false,
            }),
        }
    }

    /// Feeds the detector one frame, with what the models make of it.
    pub async fn feed(&mut self, vad: &mut Vad, frame: &[i16; FRAME]) -> Option<VadEvent> {
        let voiced = match &mut self.hearer {
            Some(hearer) => {
                let answer = hearer.about(frame).await;
                answer.unwrap_or_else(|e| {
                    self.hearer = off(&HEARER, &e);
                    None
                })
            }
            None => None,
        };
        let event = vad.hear(frame, voiced.map(|speech| speech >= YES));
        let Some(judge) = &mut self.turn else {
            return event;
        };
        let verdict = match &event {
            // Live commands have their own, shorter pauses.
            Some(VadEvent::Paused(audio)) if vad.manner() != Manner::Words => {
                judge.ask(audio).map(|()| None)
            }
            Some(_) => {
                judge.waiting = None;
                Ok(None)
            }
            None => judge.answer(),
        };
        match verdict {
            Ok(Some(finished)) => vad.judged(finished),
            Ok(None) => event,
            Err(e) => {
                self.turn = off(&TURN, &e);
                event
            }
        }
    }
}

/// A model on its thread, as soon as its file is there.
fn beside<M>(
    file: &'static File,
    http: &reqwest::Client,
    open: impl FnOnce(&Path) -> Result<M> + Send + 'static,
) -> Result<Worker>
where
    M: FnMut(&[i16]) -> Result<f32> + 'static,
{
    let (found, path) = tokio::sync::oneshot::channel();
    let http = http.clone();
    tokio::spawn(async move {
        let _ = found.send(fetch(&http, file).await);
    });
    Worker::start(file.name, file.thread, move || {
        let path = path
            .blocking_recv()
            .context("the download was interrupted")??;
        open(&path)
    })
}

/// Says once that a model is left out from here on.
fn off<T>(file: &File, why: &anyhow::Error) -> Option<T> {
    crate::log!("{} is off, Gesit listens without it: {why:#}", file.name);
    None
}

// --- Without a microphone --------------------------------------------------

/// A model as [`cut`] asks it.
pub type Ask<'a> = &'a mut dyn FnMut(&[i16]) -> Result<f32>;

/// A stretch of a recording that would have been taken for a request.
#[derive(Debug, PartialEq)]
pub struct Cut {
    /// Where it begins and where it was held to be over, in samples.
    pub from: u64,
    pub to: u64,
    pub audio: Vec<i16>,
}

/// Finds the requests in a recording as the microphone's would be found.
/// `say` is told what Smart Turn makes of each pause. Its answer counts as
/// much later as it took, and not at all when it took too long.
pub fn cut(
    vad: &mut Vad,
    samples: &[i16],
    mut hearer: Option<Ask>,
    mut turn: Option<Ask>,
    mut say: impl FnMut(String),
) -> Result<Vec<Cut>> {
    let mut cuts = Vec::new();
    // The answer on its way, and the frame it arrives with.
    let mut coming: Option<(usize, bool)> = None;
    for (at, frame) in samples.as_chunks::<FRAME>().0.iter().enumerate() {
        let voiced = match hearer.as_deref_mut() {
            Some(hearer) => Some(hearer(frame)? >= YES),
            None => None,
        };
        let mut event = vad.hear(frame, voiced);
        if event.is_some() {
            coming = None;
        } else if let Some((_, finished)) = coming.take_if(|(when, _)| *when <= at) {
            event = vad.judged(finished);
        }
        match event {
            Some(VadEvent::Paused(audio)) => {
                if let Some(turn) = turn.as_deref_mut() {
                    let started = Instant::now();
                    let score = turn(&audio)?;
                    let took = started.elapsed();
                    let late = took > ANSWER_WITHIN;
                    if !late {
                        coming = Some((at + frames_in(took), score >= YES));
                    }
                    say(format!(
                        "pause at {:.2} s: {} says {score:.2}, {}, after {} ms{}",
                        seconds(vad.place()),
                        TURN.name,
                        if score >= YES {
                            "finished"
                        } else {
                            "not finished"
                        },
                        took.as_millis(),
                        if late { " (too late, not used)" } else { "" },
                    ));
                }
            }
            Some(VadEvent::Ended { audio, .. }) => cuts.push(Cut {
                from: vad.place().saturating_sub(audio.len() as u64),
                to: vad.place(),
                audio,
            }),
            _ => {}
        }
    }
    Ok(cuts)
}

pub fn seconds(samples: u64) -> f64 {
    samples as f64 / f64::from(SAMPLE_RATE)
}

/// The frames that go by in this time, one at least.
fn frames_in(time: Duration) -> usize {
    (time.as_millis() as usize)
        .div_ceil(FRAME_MS as usize)
        .max(1)
}

/// What `gesit doctor` says about the models that are switched on.
pub fn doctor(voice: &Voice) {
    let check = |file: &File, open: fn(&Path) -> Result<()>| {
        let path = file.path();
        if !path.is_file() {
            println!("skipped  {}: not downloaded yet", file.name);
            println!(
                "         -> Gesit downloads it ({} MB) the next time it listens",
                file.megabytes()
            );
        } else if let Err(e) = open(&path) {
            println!("skipped  {}: {e:#}", file.name);
            println!(
                "         -> Gesit listens without it; delete {} to download it again",
                path.display()
            );
        } else {
            println!("ok       {}: {}", file.name, path.display());
        }
    };
    if voice.detector == Detector::Neural {
        check(&HEARER, |path| Hearer::open(path).map(drop));
    }
    if voice.smart_turn {
        check(&TURN, |path| Turn::open(path).map(drop));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)
    }

    #[test]
    fn the_mel_scale_is_even_below_1000_hz_and_a_ratio_above() {
        assert_eq!(to_mel(0.0), 0.0);
        assert_eq!(to_mel(200.0), 3.0);
        assert_eq!(to_mel(1000.0), 15.0);
        // 27 steps for each factor of 6.4.
        assert!((to_mel(6400.0) - 42.0).abs() < 1e-9);
        for hertz in [0.0, 150.0, 999.0, 1000.0, 5000.0, 8000.0] {
            assert!((to_hertz(to_mel(hertz)) - hertz).abs() < 1e-6);
        }
    }

    #[test]
    fn two_filters_worked_out_by_hand() {
        // 800 Hz are 12 mels: the edges lie at 0, 4, 8 and 12 mels, which is
        // every 266.67 Hz, and seven bins are 133.33 Hz apart. Each triangle
        // is 533.33 Hz wide, so 2 / 533.33 high.
        let high = 2.0 / (1600.0 / 3.0);
        let whole = |filter: &Filter| {
            let mut bins = vec![0.0; 7];
            bins[filter.from..][..filter.weights.len()].copy_from_slice(&filter.weights);
            bins
        };
        let made = filters(7, 2, 800.0);
        assert_eq!(made.len(), 2);
        let half = high / 2.0;
        let (low, upper) = (
            [0.0, half, high, half, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, half, high, half, 0.0],
        );
        assert!(close(&whole(&made[0]), &low), "{made:?}");
        assert!(close(&whole(&made[1]), &upper), "{made:?}");
    }

    #[test]
    fn every_pitch_whisper_looks_at_has_a_filter() {
        let made = filters(FFT / 2 + 1, MELS, 8000.0);
        assert_eq!(made.len(), MELS);
        for filter in &made {
            assert!(!filter.weights.is_empty());
            assert!(filter.from + filter.weights.len() <= FFT / 2 + 1);
        }
    }

    #[test]
    fn the_window_and_the_ends_of_the_sound() {
        assert!(close(&hann(4), &[0.0, 0.5, 1.0, 0.5]));
        assert_eq!(
            mirrored(&[1.0, 2.0, 3.0, 4.0], 2),
            [3.0, 2.0, 1.0, 2.0, 3.0, 4.0, 3.0, 2.0]
        );
    }

    #[test]
    fn a_steady_sound_is_only_in_the_lowest_bins() {
        let features = Features::new();
        // The window adds up to half its length, 200, and spills half of
        // that into the bin beside it.
        let power = features.power(&[1.0; FFT]);
        assert_eq!(power.len(), FFT / 2 + 1);
        assert!((power[0] - 40_000.0).abs() < 1e-6);
        assert!((power[1] - 10_000.0).abs() < 1e-6);
        assert!(power[2..].iter().all(|&p| p < 1e-9));
    }

    #[test]
    fn the_sound_is_made_as_loud_as_any_other() {
        assert!(close(&levelled(&[0.5, 0.5]), &[0.0, 0.0]));
        let one = 1.0 / (0.25f64 + 1e-7).sqrt() * 0.5;
        assert!(close(&levelled(&[0.75, -0.25]), &[one, -one]));
    }

    #[test]
    fn loudness_is_kept_within_80_decibels() {
        // log10: 0, -4, and -10 lifted to -8.
        for (made, wanted) in scaled(&[1.0, 1e-4, 0.0]).iter().zip([1.0, 0.0, -1.0]) {
            assert!((made - wanted).abs() < 1e-6, "{made}");
        }
        // Nothing but silence: -10 everywhere.
        assert_eq!(scaled(&[0.0, 0.0]), [-1.5, -1.5]);
    }

    #[test]
    fn eight_seconds_are_800_columns_and_silence_has_no_pitch() {
        let features = Features::new().of(&last(&[], Turn::WINDOW));
        assert_eq!(features.len(), MELS * 800);
        assert!(features.iter().all(|&value| value == -1.5));
    }

    #[test]
    fn a_tone_is_loudest_at_its_own_pitch() {
        let tone: Vec<f32> = (0..16_000)
            .map(|at| (std::f32::consts::TAU * 1000.0 * at as f32 / 16_000.0).sin())
            .collect();
        let features = Features::new().of(&tone);
        let columns = tone.len() / HOP;
        let row = (0..MELS)
            .max_by(|&a, &b| {
                let at = |row: usize| features[row * columns + columns / 2];
                at(a).total_cmp(&at(b))
            })
            .unwrap();
        // The filters' tops lie at even steps of the scale.
        let top = to_hertz(to_mel(8000.0) / 81.0 * (row + 1) as f64);
        assert!((top - 1000.0).abs() < 50.0, "{top}");
    }

    #[test]
    fn short_audio_gets_silence_in_front_and_long_audio_keeps_its_end() {
        assert_eq!(last(&[16_384, -32_768], 4), [0.0, 0.0, 0.5, -1.0]);
        assert_eq!(last(&[1, 2, 16_384], 1), [0.5]);
    }

    #[test]
    fn frames_are_cut_into_the_steps_of_the_model() {
        let mut steps = Steps::default();
        let mut asked = Vec::new();
        let mut answers = Vec::new();
        for at in 0..5i16 {
            let frame = [at * 3, at * 3 + 1, at * 3 + 2];
            let answer = steps.hear(&frame, 5, |step| {
                asked.push(step.to_vec());
                Ok(asked.len() as f32)
            });
            answers.push(answer.unwrap());
        }
        assert_eq!(
            asked,
            [
                vec![0, 1, 2, 3, 4],
                vec![5, 6, 7, 8, 9],
                vec![10, 11, 12, 13, 14]
            ]
        );
        // Between two steps the last answer stands.
        assert_eq!(answers, [0.0, 1.0, 1.0, 2.0, 3.0]);
    }

    #[test]
    fn an_answer_is_a_probability_or_an_error() {
        let answer = |values: &[f32]| -> Result<f32> {
            let tensor = Tensor::from_shape(&[values.len()], values)?;
            probability(Some(&tensor.into()))
        };
        assert_eq!(answer(&[0.25]).unwrap(), 0.25);
        assert!(answer(&[f32::NAN]).is_err());
        assert!(answer(&[1.5]).is_err());
        assert!(answer(&[]).is_err());
        assert!(probability(None).is_err());
    }

    #[test]
    fn both_files_are_pinned() {
        for file in [HEARER, TURN] {
            assert_eq!(file.sha256.len(), 64);
            assert!(file.url.ends_with(file.file), "{}", file.url);
            assert!(!file.url.contains("/main/") && !file.url.contains("/master/"));
        }
    }

    /// Waits until the model on the thread is loaded.
    async fn loaded(worker: &mut Worker) {
        while !worker.ready {
            worker.catch_up().unwrap();
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    #[tokio::test]
    async fn the_microphone_gets_its_answer_from_the_thread() {
        let mut worker = Worker::start("a model", "test", || {
            Ok(|audio: &[i16]| Ok(f32::from(audio[0]) / 10.0))
        })
        .unwrap();
        loaded(&mut worker).await;
        assert_eq!(worker.about(&[5]).await.unwrap(), Some(0.5));
        assert_eq!(worker.about(&[9]).await.unwrap(), Some(0.9));
        assert_eq!(worker.behind(), 0);
    }

    #[tokio::test]
    async fn a_busy_model_is_not_waited_for_and_one_too_slow_is_given_up() {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let mut worker = Worker::start("a model", "test", move || {
            Ok(move |_: &[i16]| {
                let _ = wait.recv();
                Ok(1.0)
            })
        })
        .unwrap();
        loaded(&mut worker).await;
        assert_eq!(worker.about(&[0]).await.unwrap(), None);
        let started = Instant::now();
        for _ in 0..MOST_BEHIND {
            assert_eq!(worker.about(&[0]).await.unwrap(), None);
        }
        assert!(started.elapsed() < ANSWER_WITHIN);
        assert!(worker.about(&[0]).await.is_err());
        drop(go);
    }

    #[tokio::test]
    async fn a_model_that_fails_says_so() {
        let mut broken = Worker::start("a model", "test", || {
            let nothing = |_: &[i16]| Ok(0.0);
            if true {
                bail!("no such file")
            } else {
                Ok(nothing)
            }
        })
        .unwrap();
        let error = loop {
            match broken.about(&[0]).await {
                Ok(_) => tokio::time::sleep(Duration::from_millis(1)).await,
                Err(e) => break e,
            }
        };
        assert_eq!(error.to_string(), "no such file");
    }

    #[tokio::test]
    async fn a_pause_is_judged_once_and_only_in_time() {
        let worker = Worker::start("a model", "test", || Ok(|_: &[i16]| Ok(0.8))).unwrap();
        let mut judge = Judge {
            worker,
            waiting: None,
            told: false,
        };
        loaded(&mut judge.worker).await;
        assert_eq!(judge.answer().unwrap(), None);
        judge.ask(&[0; 4]).unwrap();
        while judge.worker.behind() > 0 {
            judge.worker.catch_up().unwrap();
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        judge.waiting = Some(Instant::now());
        assert_eq!(judge.answer().unwrap(), Some(true));
        assert_eq!(judge.answer().unwrap(), None);
        // The answer is there, but too late.
        judge.waiting = Instant::now().checked_sub(ANSWER_WITHIN * 2);
        assert_eq!(judge.answer().unwrap(), None);
        assert!(judge.waiting.is_none());
    }

    /// Half a second of nothing, a second of voice, then nothing.
    fn recording() -> Vec<i16> {
        let voice = (0..50 * FRAME).map(|at| if at % 40 < 20 { 6000 } else { -6000 });
        let mut samples = vec![30; 25 * FRAME];
        samples.extend(voice);
        samples.extend(vec![30; 200 * FRAME]);
        samples
    }

    /// How long after the last sound each request in it was over, in ms.
    fn over_after(hearer: Option<Ask>, turn: Option<Ask>) -> Vec<u64> {
        let spoken = 75 * FRAME as u64;
        let mut vad = Vad::new(&Voice::default());
        let cuts = cut(&mut vad, &recording(), hearer, turn, |_| {}).unwrap();
        cuts.iter()
            .map(|cut| (cut.to - spoken) / FRAME as u64 * FRAME_MS)
            .collect()
    }

    #[test]
    fn a_recording_is_cut_where_the_models_say() {
        // The silence of the settings, 700 ms.
        assert_eq!(over_after(None, None), [700]);
        // Finished: right after the short pause.
        let mut yes = |_: &[i16]| Ok(0.9);
        let sooner = over_after(None, Some(&mut yes));
        assert!((250..500).contains(&sooner[0]), "{sooner:?}");
        // Not finished: twice as long.
        let mut no = |_: &[i16]| Ok(0.1);
        assert_eq!(over_after(None, Some(&mut no)), [1400]);
        // The voice detector heard no voice in it.
        let mut deaf = |_: &[i16]| Ok(0.1);
        assert!(over_after(Some(&mut deaf), None).is_empty());
    }

    #[test]
    fn an_answer_arrives_with_a_later_frame() {
        assert_eq!(frames_in(Duration::ZERO), 1);
        assert_eq!(frames_in(Duration::from_millis(20)), 1);
        assert_eq!(frames_in(Duration::from_millis(64)), 4);
    }
}
