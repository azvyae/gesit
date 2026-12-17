//! Fun-ASR-MLT-Nano (FunAudioLLM, 2512) on this machine: a speech-to-text
//! engine for 31 languages, English and Indonesian among them. It runs in
//! CrispASR's server (`crisp.rs`), the one Parakeet runs in.
//!
//! The file is CrispASR's own conversion in Q8_0. Measured on 2026-12-17 on
//! 40 clips of one speaker (16 English, 16 Indonesian, 8 of both), on the
//! processor: 8.2% of the words wrong, 1.9% in English, 0.7 s a clip at the
//! median. The smaller Q4_K file took 0.3 s and got 18.4% wrong (7.5% in
//! English), so it is not offered.
//!
//! Language: naming one to the model changed little on those clips and made
//! none of them better, so it is asked without. On sound that is not speech
//! it invents a sentence, mostly in Korean; text in letters none of the
//! user's languages is written in is therefore thrown away
//! ([`in_their_letters`]).

use crate::crisp::Model;

pub const MODEL: Model = Model {
    name: "Fun-ASR",
    id: "fun-asr",
    folder: "funasr",
    url: "https://huggingface.co/cstr/funasr-mlt-nano-GGUF/resolve/5ba2e21029b7d88eceb6e4214530eca8e00b9fc6/funasr-mlt-nano-2512-q8_0.gguf",
    bytes: 1_272_658_784,
    sha256: "29d9ccaea032650bc747a33947f65f940bcbcf019d9f11471e4e8e0d7bab1b04",
};

/// The languages the model knows, by their ISO 639-1 codes where they have
/// one, as its makers list them.
pub const LANGUAGES: [&str; 31] = [
    "zh", "en", "yue", "ja", "ko", "vi", "id", "th", "ms", "tl", "ar", "hi", "bg", "hr", "cs",
    "da", "nl", "et", "fi", "el", "hu", "ga", "lv", "lt", "mt", "pl", "pt", "ro", "sk", "sl", "sv",
];

/// What this engine adds to the server's arguments.
pub fn own_args() -> Vec<String> {
    [
        "--backend",
        "funasr",
        // Otherwise the server looks for a model of its own to tell the
        // language with, and names English when it finds none.
        "--lid-backend",
        "off",
        // On noise the model can repeat itself until it runs out of room.
        // 30 seconds of quick speech stay well under this.
        "--max-new-tokens",
        "200",
    ]
    .map(String::from)
    .to_vec()
}

/// A way of writing, as far as telling languages apart needs it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Script {
    Latin,
    Greek,
    Cyrillic,
    Arabic,
    Devanagari,
    Thai,
    Kana,
    Han,
    Hangul,
    Other,
}

fn script(c: char) -> Script {
    match u32::from(c) {
        0x0041..=0x024f | 0x1e00..=0x1eff => Script::Latin,
        0x0370..=0x03ff | 0x1f00..=0x1fff => Script::Greek,
        0x0400..=0x052f => Script::Cyrillic,
        0x0600..=0x077f | 0x08a0..=0x08ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff => Script::Arabic,
        0x0900..=0x097f => Script::Devanagari,
        0x0e00..=0x0e7f => Script::Thai,
        0x3040..=0x30ff => Script::Kana,
        0x3400..=0x4dbf | 0x4e00..=0x9fff => Script::Han,
        0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af => Script::Hangul,
        _ => Script::Other,
    }
}

/// What a language is written in, for the languages the model knows.
fn scripts(code: &str) -> &'static [Script] {
    match code {
        "zh" | "yue" => &[Script::Han],
        "ja" => &[Script::Kana, Script::Han],
        "ko" => &[Script::Hangul, Script::Han],
        "th" => &[Script::Thai],
        "ar" => &[Script::Arabic],
        "hi" => &[Script::Devanagari],
        "bg" => &[Script::Cyrillic],
        "el" => &[Script::Greek],
        _ => &[Script::Latin],
    }
}

/// At least half of the letters are ones a language the user speaks is
/// written in. A word of another language inside a sentence is nothing odd,
/// a sentence of it is something the model made up. With no languages named,
/// or one the model does not know, nothing can be told and all is well.
pub fn in_their_letters(text: &str, spoken: &[String]) -> bool {
    if spoken.is_empty()
        || spoken
            .iter()
            .any(|code| !LANGUAGES.contains(&code.as_str()))
    {
        return true;
    }
    let (mut theirs, mut all) = (0, 0);
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        all += 1;
        let written = script(c);
        if spoken.iter().any(|code| scripts(code).contains(&written)) {
            theirs += 1;
        }
    }
    theirs * 2 >= all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::languages;

    #[test]
    fn the_model_is_one_fixed_file() {
        assert_eq!(MODEL.file(), "funasr-mlt-nano-2512-q8_0.gguf");
        assert_eq!(MODEL.sha256.len(), 64);
        assert!(MODEL.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!MODEL.url.contains("/main/"));
    }

    #[test]
    fn a_sentence_made_up_out_of_noise_is_told_by_its_letters() {
        // What the model wrote for silence and for a hiss.
        for invented in ["아!", "아, 그거는 뭐야?", "музыка."] {
            assert!(!in_their_letters(invented, &languages("en,id")));
            assert!(in_their_letters(invented, &languages("")));
        }
        assert!(in_their_letters("아!", &languages("en,ko")));
    }

    #[test]
    fn what_was_said_stays() {
        for (said, spoken) in [
            ("Open the browser.", "en"),
            ("Buka tab baru, lalu search \"東京\".", "en,id"),
            ("Mở trình duyệt", "vi"),
            ("ブラウザを開いて", "ja"),
            ("打开浏览器", "zh"),
            ("Отвори браузъра", "bg"),
            // Nothing to judge by.
            ("15, 20.", "en"),
            ("", "en"),
            // A language the model is not known to write.
            ("Открой браузер", "ru"),
        ] {
            assert!(in_their_letters(said, &languages(spoken)), "{said}");
        }
    }
}
