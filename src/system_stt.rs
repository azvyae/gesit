//! The speech recognition that comes with the system: macOS's
//! `SFSpeechRecognizer` and Windows's SAPI. Nothing to download. Linux has
//! none that an application can call, so the engine is not offered there.
//!
//! Windows has a newer recognizer, `Windows.Media.SpeechRecognition`. It
//! opens the microphone itself and takes no sound from anybody else, so it
//! can hear neither the stretch of speech Gesit cut out nor a recording.
//! SAPI reads a stream, which is why it is the one used.
//!
//! Gesit hears English, so both are asked for American English (`en-US`).
//! macOS is asked to recognise on the device where it can for the language;
//! where it cannot, Apple's servers do it, and the label says so.
//!
//! **Not yet run on a real machine**: written on Linux, where it is only
//! type-checked.
//!
//! This is the one file with `unsafe` in it. Both systems' interfaces are
//! reached through bindings that mark every call so, and there is no other
//! way to them.

use anyhow::Result;

/// This system has a recognizer Gesit can use.
pub const OFFERED: bool = cfg!(any(windows, target_os = "macos"));

/// What the engine is called.
pub const TITLE: &str = if cfg!(target_os = "macos") {
    "the speech recognition of macOS"
} else if cfg!(windows) {
    "the speech recognition of Windows"
} else {
    "the system's speech recognition"
};

/// The language the recognizers are asked for: Gesit hears English.
const LANGUAGE: &str = "en-US";

/// The system's recognizer, ready to be asked.
pub struct Recognizer {
    /// The language to expect.
    language: Option<String>,
    /// Names to expect. Windows takes none.
    names: Vec<String>,
    label: String,
}

impl Recognizer {
    /// Checks that the system can do it, and on macOS asks the user for
    /// permission the first time. Blocks until they have answered.
    pub fn open(hint: &str) -> Result<Self> {
        let language = Some(LANGUAGE.to_string());
        let remark = imp::open(language.as_deref())?;
        Ok(Self {
            language,
            names: names(hint),
            label: format!("{TITLE}{remark}"),
        })
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }

    /// Turns 16 kHz mono audio into text. Blocks while the system works.
    pub fn transcribe(&self, samples: &[i16]) -> Result<String> {
        imp::transcribe(samples, self.language.as_deref(), &self.names)
    }
}

/// The names in a hint, at most as many as Apple advises.
fn names(hint: &str) -> Vec<String> {
    const MOST: usize = 100;
    hint.trim()
        .trim_end_matches('.')
        .split(',')
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .take(MOST)
        .collect()
}

/// Whether a recognizer of Windows is for this language. `attribute` is how
/// it says so, language numbers in hexadecimal such as `409;9`; `wanted` is
/// such a number. The low ten bits are the language, the rest the country.
#[cfg(any(windows, test))]
fn speaks(attribute: &str, wanted: u32) -> bool {
    const LANGUAGE: u32 = 0x3ff;
    attribute
        .split(';')
        .filter_map(|id| u32::from_str_radix(id.trim(), 16).ok())
        .any(|id| id & LANGUAGE == wanted & LANGUAGE)
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use anyhow::{Result, bail};

    pub fn open(_language: Option<&str>) -> Result<&'static str> {
        bail!("this system has no speech recognition that Gesit can use")
    }

    pub fn transcribe(_: &[i16], _: Option<&str>, _: &[String]) -> Result<String> {
        bail!("this system has no speech recognition that Gesit can use")
    }
}

#[cfg(windows)]
mod imp {
    #![allow(unsafe_code)]

    use std::time::{Duration, Instant};

    use anyhow::{Context, Result, bail};
    use windows::Win32::Globalization::LocaleNameToLCID;
    use windows::Win32::Media::Audio::WAVEFORMATEX;
    use windows::Win32::Media::Speech::{
        IEnumSpObjectTokens, ISpObjectToken, ISpObjectTokenCategory, ISpRecoContext, ISpRecoResult,
        ISpRecognizer, ISpStream, SPCAT_RECOGNIZERS, SPEI_END_SR_STREAM, SPEI_RECOGNITION,
        SPEI_RESERVED1, SPEI_RESERVED2, SPEVENT, SPLO_STATIC, SPRS_ACTIVE, SpInprocRecognizer,
        SpObjectTokenCategory, SpStream,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    };
    use windows::Win32::UI::Shell::SHCreateMemStream;
    use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

    use crate::voice::SAMPLE_RATE;

    /// "The format is a WAVEFORMATEX", which the bindings leave out.
    const SPDFID_WAVE_FORMAT_EX: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);
    /// All words of a phrase.
    const WHOLE_PHRASE: u32 = u32::MAX;
    const PCM: u16 = 1;

    /// COM for this thread. One that has it already, in whatever way, will
    /// do: the recognizer works in both.
    fn com() {
        // SAFETY: no pointer is passed. It is never undone: the threads are
        // the runtime's, which are used again.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    }

    /// Reads a string COM gave and gives its memory back.
    fn take(text: PWSTR) -> String {
        if text.is_null() {
            return String::new();
        }
        // SAFETY: a string of COM's ends in a zero, is ours, and is not used
        // after this.
        unsafe {
            let read = text.to_string().unwrap_or_default();
            CoTaskMemFree(Some(text.0.cast_const().cast()));
            read
        }
    }

    /// The installed recognizer for a language.
    fn token(language: &str) -> Result<Option<ISpObjectToken>> {
        // SAFETY: each call gets live interfaces and strings that outlast it.
        unsafe {
            let wanted = LocaleNameToLCID(&HSTRING::from(language), 0);
            if wanted == 0 {
                return Ok(None);
            }
            let category: ISpObjectTokenCategory =
                CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL)?;
            category.SetId(SPCAT_RECOGNIZERS, false)?;
            let all: IEnumSpObjectTokens = category.EnumTokens(PCWSTR::null(), PCWSTR::null())?;
            loop {
                let mut token: Option<ISpObjectToken> = None;
                all.Next(1, &mut token, None)?;
                let Some(token) = token else {
                    return Ok(None);
                };
                let speaks = token
                    .OpenKey(w!("Attributes"))
                    .and_then(|key| key.GetStringValue(w!("Language")))
                    .is_ok_and(|said| super::speaks(&take(said), wanted));
                if speaks {
                    return Ok(Some(token));
                }
            }
        }
    }

    fn recognizer(language: Option<&str>) -> Result<ISpRecognizer> {
        com();
        // SAFETY: the interface asked for is the one this class has.
        let recognizer: ISpRecognizer =
            unsafe { CoCreateInstance(&SpInprocRecognizer, None, CLSCTX_ALL) }
                .context("Windows has no speech recognition installed")?;
        if let Some(language) = language {
            let Some(token) = token(language)? else {
                bail!(
                    "Windows has no speech recognition for \"{language}\": add it in the system's settings under Time & language, Language, or choose another speech engine in the settings, Voice"
                );
            };
            // SAFETY: both are live.
            unsafe { recognizer.SetRecognizer(&token) }
                .context("Windows's speech recognition did not take the language")?;
        }
        Ok(recognizer)
    }

    pub fn open(language: Option<&str>) -> Result<&'static str> {
        recognizer(language).map(|_| "")
    }

    pub fn transcribe(
        samples: &[i16],
        language: Option<&str>,
        _names: &[String],
    ) -> Result<String> {
        let recognizer = recognizer(language)?;
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let format = WAVEFORMATEX {
            wFormatTag: PCM,
            nChannels: 1,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        // SPFEI in the headers: the event's bit, and two that are always set.
        let bit = |event: i32| 1u64 << event;
        let interest = bit(SPEI_RECOGNITION.0)
            | bit(SPEI_END_SR_STREAM.0)
            | bit(SPEI_RESERVED1.0)
            | bit(SPEI_RESERVED2.0);
        let time = Duration::from_secs(10 + samples.len() as u64 / u64::from(SAMPLE_RATE) * 3);
        let deadline = Instant::now() + time;
        let mut said: Vec<String> = Vec::new();

        // SAFETY: the interfaces are live for the whole block and the
        // structures outlast the calls they are passed to. SHCreateMemStream
        // copies the bytes.
        unsafe {
            let sound = SHCreateMemStream(Some(&bytes)).context("out of memory")?;
            let stream: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL)?;
            stream.SetBaseStream(&sound, &SPDFID_WAVE_FORMAT_EX, &format)?;
            recognizer.SetInput(&stream, true)?;
            let context: ISpRecoContext = recognizer.CreateRecoContext()?;
            context.SetNotifyWin32Event()?;
            context.SetInterest(interest, interest)?;
            let grammar = context.CreateGrammar(1)?;
            grammar.LoadDictation(PCWSTR::null(), SPLO_STATIC)?;
            grammar.SetDictationState(SPRS_ACTIVE)?;
            loop {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    bail!("Windows's speech recognition did not finish in time");
                }
                // Running out of time here is seen at the top.
                let _ = context.WaitForNotifyEvent(left.as_millis().min(500) as u32);
                loop {
                    let (mut event, mut count) = (SPEVENT::default(), 0);
                    context.GetEvents(1, &mut event, &mut count)?;
                    if count == 0 {
                        break;
                    }
                    // The low half names the event, the high half says what
                    // its lParam is.
                    let kind = event._bitfield & 0xffff;
                    if kind == SPEI_END_SR_STREAM.0 {
                        grammar.SetDictationState(windows::Win32::Media::Speech::SPRS_INACTIVE)?;
                        return Ok(said.join(" "));
                    }
                    if kind == SPEI_RECOGNITION.0 && event.lParam.0 != 0 {
                        // The event hands over a result that is ours from
                        // here on, and is given back when this is dropped.
                        let result = ISpRecoResult::from_raw(event.lParam.0 as *mut _);
                        let mut text = PWSTR::null();
                        result.GetText(WHOLE_PHRASE, WHOLE_PHRASE, true, &mut text, None)?;
                        said.push(take(text).trim().to_string());
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    #![allow(unsafe_code)]

    use std::sync::mpsc;
    use std::time::Duration;

    use anyhow::{Context, Result, bail};
    use block2::RcBlock;
    use objc2::AnyThread;
    use objc2::rc::{Retained, autoreleasepool};
    use objc2_avf_audio::{AVAudioCommonFormat, AVAudioFormat, AVAudioPCMBuffer};
    use objc2_foundation::{
        NSArray, NSBundle, NSError, NSLocale, NSOperationQueue, NSString, ns_string,
    };
    use objc2_speech::{
        SFSpeechAudioBufferRecognitionRequest, SFSpeechRecognitionResult, SFSpeechRecognizer,
        SFSpeechRecognizerAuthorizationStatus as Allowed,
    };

    use crate::voice::SAMPLE_RATE;

    /// How long the user may take to answer the system's question.
    const ANSWER: Duration = Duration::from_secs(120);
    /// The error for a recording in which nobody speaks.
    const NOBODY_SPOKE: isize = 1110;

    /// Makes sure the user allows it, asking the first time.
    fn permission() -> Result<()> {
        const REFUSED: &str = "macOS does not let Gesit recognise speech: allow it in System Settings, Privacy & Security, Speech Recognition, then open Gesit again";
        // SAFETY: takes nothing and changes nothing.
        let mut allowed = unsafe { SFSpeechRecognizer::authorizationStatus() };
        if allowed == Allowed::NotDetermined {
            // macOS ends a program that asks without saying why.
            if NSBundle::mainBundle()
                .objectForInfoDictionaryKey(ns_string!("NSSpeechRecognitionUsageDescription"))
                .is_none()
            {
                bail!(
                    "macOS lets only an application recognise speech, not a program from a terminal: run `gesit setup`, then open Gesit from your Applications folder"
                );
            }
            let (told, answer) = mpsc::channel();
            let handler = RcBlock::new(move |status| {
                let _ = told.send(status);
            });
            // SAFETY: the block takes what the interface passes it, keeps
            // nothing borrowed, and may be called on any thread.
            unsafe { SFSpeechRecognizer::requestAuthorization(&handler) };
            allowed = answer
                .recv_timeout(ANSWER)
                .context("macOS asked whether Gesit may recognise speech, and nobody answered")?;
        }
        if allowed != Allowed::Authorized {
            bail!(REFUSED);
        }
        Ok(())
    }

    fn recognizer(language: Option<&str>) -> Result<Retained<SFSpeechRecognizer>> {
        // SAFETY: plain constructors with live arguments.
        let made = unsafe {
            match language {
                Some(code) => {
                    let locale = NSLocale::initWithLocaleIdentifier(
                        NSLocale::alloc(),
                        &NSString::from_str(code),
                    );
                    SFSpeechRecognizer::initWithLocale(SFSpeechRecognizer::alloc(), &locale)
                }
                None => SFSpeechRecognizer::init(SFSpeechRecognizer::alloc()),
            }
        };
        made.with_context(|| {
            format!(
                "macOS has no speech recognition for {}: choose another speech engine in the settings, Voice",
                language.map_or("this computer's language".to_string(), |code| format!("\"{code}\""))
            )
        })
    }

    pub fn open(language: Option<&str>) -> Result<&'static str> {
        autoreleasepool(|_| {
            permission()?;
            let recognizer = recognizer(language)?;
            // SAFETY: reads a property.
            let here = unsafe { recognizer.supportsOnDeviceRecognition() };
            Ok(if here {
                ""
            } else {
                ", which sends your voice to Apple for this language"
            })
        })
    }

    pub fn transcribe(samples: &[i16], language: Option<&str>, names: &[String]) -> Result<String> {
        autoreleasepool(|_| recognise(samples, language, names))
    }

    /// The samples as the kind of buffer the recognizer takes.
    fn buffer(samples: &[i16]) -> Result<Retained<AVAudioPCMBuffer>> {
        let length = u32::try_from(samples.len()).context("the recording is too long")?;
        // SAFETY: the buffer is made for `length` samples of one channel, so
        // that many may be written to it, and nothing else holds it yet.
        unsafe {
            let format = AVAudioFormat::initWithCommonFormat_sampleRate_channels_interleaved(
                AVAudioFormat::alloc(),
                AVAudioCommonFormat::PCMFormatFloat32,
                f64::from(SAMPLE_RATE),
                1,
                false,
            )
            .context("macOS did not take the sound's format")?;
            let buffer = AVAudioPCMBuffer::initWithPCMFormat_frameCapacity(
                AVAudioPCMBuffer::alloc(),
                &format,
                length,
            )
            .context("out of memory")?;
            let channels = buffer.floatChannelData();
            if channels.is_null() {
                bail!("macOS gave no room for the sound");
            }
            let channel = (*channels).as_ptr();
            for (at, sample) in samples.iter().enumerate() {
                channel.add(at).write(f32::from(*sample) / 32768.0);
            }
            buffer.setFrameLength(length);
            Ok(buffer)
        }
    }

    fn recognise(samples: &[i16], language: Option<&str>, names: &[String]) -> Result<String> {
        let recognizer = recognizer(language)?;
        let sound = buffer(samples)?;
        let names: Vec<Retained<NSString>> =
            names.iter().map(|name| NSString::from_str(name)).collect();
        let (told, answer) = mpsc::channel::<Result<String, (isize, String)>>();
        let handler = RcBlock::new(
            move |result: *mut SFSpeechRecognitionResult, error: *mut NSError| {
                // SAFETY: each is either null or alive for this call.
                let (result, error) = unsafe { (result.as_ref(), error.as_ref()) };
                if let Some(error) = error {
                    let why = error.localizedDescription().to_string();
                    let _ = told.send(Err((error.code(), why)));
                } else if let Some(result) = result {
                    // SAFETY: reads properties of a live object.
                    unsafe {
                        if result.isFinal() {
                            let text = result.bestTranscription().formattedString();
                            let _ = told.send(Ok(text.to_string()));
                        }
                    }
                }
            },
        );
        // SAFETY: every object is alive until the answer is here; the block
        // takes what the interface passes it and may run on any thread.
        let task = unsafe {
            // Answers go to the main thread otherwise, which Gesit's
            // background process does not run a loop on.
            recognizer.setQueue(&NSOperationQueue::new());
            let request = SFSpeechAudioBufferRecognitionRequest::new();
            request.setShouldReportPartialResults(false);
            request.setRequiresOnDeviceRecognition(recognizer.supportsOnDeviceRecognition());
            request.setAddsPunctuation(true);
            request.setContextualStrings(&NSArray::from_retained_slice(&names));
            request.appendAudioPCMBuffer(&sound);
            request.endAudio();
            recognizer.recognitionTaskWithRequest_resultHandler(&request, &handler)
        };
        let time = Duration::from_secs(10 + samples.len() as u64 / u64::from(SAMPLE_RATE) * 3);
        match answer.recv_timeout(time) {
            Ok(Ok(text)) => Ok(text),
            Ok(Err((NOBODY_SPOKE, _))) => Ok(String::new()),
            Ok(Err((_, why))) => bail!("macOS's speech recognition failed: {why}"),
            Err(_) => {
                // SAFETY: the task is alive.
                unsafe { task.cancel() };
                bail!("macOS's speech recognition did not finish in time")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_to_expect_are_a_short_list() {
        assert_eq!(
            names("Azvya, Gesit, Google Chrome."),
            ["Azvya", "Gesit", "Google Chrome"]
        );
        assert!(names(" . ").is_empty());
        assert_eq!(names(&"name, ".repeat(300)).len(), 100);
    }

    #[test]
    fn a_recognizer_of_windows_is_known_by_its_language_number() {
        // English of the United States and of Great Britain, and Japanese.
        assert!(speaks("409;9", 0x0409));
        assert!(speaks("809", 0x0409));
        assert!(speaks("409", 0x0009));
        assert!(!speaks("411", 0x0409));
        assert!(!speaks("", 0x0409));
        assert!(!speaks("english", 0x0409));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn linux_has_none_and_says_so() {
        let error = Recognizer::open("").err().unwrap();
        assert!(error.to_string().contains("no speech recognition"));
        let voice = crate::config::Voice {
            engine: crate::config::EngineChoice::System,
            ..Default::default()
        };
        assert!(crate::stt::Stt::check(&voice).is_err());
    }
}
