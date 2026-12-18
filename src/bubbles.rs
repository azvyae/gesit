//! The bubbles of Assist: the few kinds of help that fit the talk right
//! now, offered in the panel and worded only when one is clicked.
//!
//! Which ones fit is decided on this computer, from a short context (the
//! newest lines of the talk and the window in front): by the embedder's text
//! side, which compares it with a few sentences for each kind, and where
//! that cannot answer in time by plain rules on the words. Nothing here
//! calls a model, and nothing is decided from what a model wrote.

/// How near the context is to each of `ANCHORS`, in their order, and
/// whether CLAP2 said so (its numbers are its own).
#[derive(Debug, Clone, PartialEq)]
pub struct Near {
    pub scores: Vec<f32>,
    pub clap: bool,
}

impl Near {
    /// From the vectors of the anchors and of the context, as
    /// `memory::vectors::embed` gives them with the name of the model file.
    pub fn of(model: &str, anchors: &[Vec<f32>], context: &[f32]) -> Option<Self> {
        if anchors.len() != ANCHORS.len() || anchors.iter().any(|a| a.len() != context.len()) {
            return None;
        }
        Some(Self {
            scores: anchors
                .iter()
                .map(|anchor| crate::memory::vectors::cosine(anchor, context))
                .collect(),
            clap: !model.to_lowercase().contains("gemma"),
        })
    }
}

/// The most bubbles on show at once.
pub const MOST: usize = 4;
/// The newest lines of the talk the context is made of.
pub const CONTEXT_LINES: usize = 6;
/// How long the embedder may take before the rules decide instead.
pub const PATIENCE: std::time::Duration = std::time::Duration::from_millis(200);

/// One bubble: a kind of help the user can click.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Bubble {
    /// Words the user can say now.
    #[default]
    #[serde(alias = "best")]
    Reply,
    /// The idea and the code for the problem at hand.
    Code,
    /// Taking a side in what is being debated, or asking about it.
    Agree,
    Disagree,
    Neutral,
    Ask,
    /// The word or term the user is looking for.
    Word,
}

impl Bubble {
    pub const ALL: [Bubble; 7] = [
        Bubble::Reply,
        Bubble::Code,
        Bubble::Agree,
        Bubble::Disagree,
        Bubble::Neutral,
        Bubble::Ask,
        Bubble::Word,
    ];

    /// What the bubble says.
    pub fn label(self) -> &'static str {
        match self {
            Bubble::Reply => "Suggest a reply",
            Bubble::Code => "Show the code solution",
            Bubble::Agree => "Agree",
            Bubble::Disagree => "Disagree",
            Bubble::Neutral => "Neutral",
            Bubble::Ask => "Ask a question",
            Bubble::Word => "Find the word",
        }
    }

    /// The name of its job in `hearing::ASSIST`.
    pub fn job(self) -> &'static str {
        match self {
            Bubble::Reply => "REPLY",
            Bubble::Code => "CODE",
            Bubble::Agree => "AGREE",
            Bubble::Disagree => "DISAGREE",
            Bubble::Neutral => "NEUTRAL",
            Bubble::Ask => "ASK",
            Bubble::Word => "WORD",
        }
    }

    /// How it is named on the command line and over the socket.
    pub fn key(self) -> &'static str {
        match self {
            Bubble::Reply => "reply",
            Bubble::Code => "code",
            Bubble::Agree => "agree",
            Bubble::Disagree => "disagree",
            Bubble::Neutral => "neutral",
            Bubble::Ask => "ask",
            Bubble::Word => "word",
        }
    }

    pub fn named(word: &str) -> Option<Self> {
        let word = crate::agent::normalize(word);
        Self::ALL.into_iter().find(|bubble| bubble.key() == word)
    }
}

/// What the talk is about, as far as the bubbles go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Reply,
    Code,
    Stance,
    Word,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::Reply, Kind::Code, Kind::Stance, Kind::Word];
}

/// The sentences each kind is compared by. A few for each, so that one
/// wording does not decide.
pub const ANCHORS: [(Kind, &str); 11] = [
    (
        Kind::Reply,
        "someone asked me a question and is waiting for my answer",
    ),
    (
        Kind::Reply,
        "they want to hear what I think, it is my turn to speak",
    ),
    (
        Kind::Reply,
        "can you tell us about yourself and your experience",
    ),
    (
        Kind::Code,
        "we are solving a programming problem, writing code or an algorithm",
    ),
    (
        Kind::Code,
        "a coding interview question about arrays, strings, time complexity",
    ),
    (
        Kind::Code,
        "the program throws an error and we are debugging the function",
    ),
    (
        Kind::Stance,
        "people are debating and giving opinions, do you agree",
    ),
    (
        Kind::Stance,
        "I think we should do it the other way, I disagree with that plan",
    ),
    (
        Kind::Stance,
        "should we choose this option or that one, what is better",
    ),
    (
        Kind::Word,
        "I am trying to remember a word, what is it called, um",
    ),
    (
        Kind::Word,
        "how do you say it in English, the term for that thing",
    ),
];

/// The anchor sentences, in the order of `ANCHORS`.
pub fn anchor_sentences() -> Vec<String> {
    ANCHORS.iter().map(|(_, text)| text.to_string()).collect()
}

/// From what similarity a kind counts, and how far behind the best one it
/// may be. Not measured on recordings yet: a first guess for each runner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub least: f32,
    pub margin: f32,
}

/// CLAP2's text side was taught on descriptions of sounds, not of talk:
/// its numbers are lower and closer together.
pub const CLAP_LIMITS: Limits = Limits {
    least: 0.30,
    margin: 0.03,
};
pub const GEMMA_LIMITS: Limits = Limits {
    least: 0.45,
    margin: 0.05,
};

pub fn limits(clap: bool) -> Limits {
    if clap { CLAP_LIMITS } else { GEMMA_LIMITS }
}

/// The context the bubbles are chosen by: the newest lines of `talk`
/// ("Them: ..." and "Me: ..." lines, oldest first) and the window in front.
pub fn context(talk: &str, app: &str, title: &str) -> String {
    let lines: Vec<&str> = talk
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(CONTEXT_LINES);
    let mut text = lines[start..].join("\n");
    let front = match (app.trim(), title.trim()) {
        ("", "") => String::new(),
        (app, "") => format!("In front: {app}"),
        ("", title) => format!("In front: {title}"),
        (app, title) => format!("In front: {app}, {title}"),
    };
    if !front.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&crate::actions::shorten(&front, 160));
    }
    text
}

/// The kinds the embedder found near the context, best first: each one's
/// nearest sentence counts, it has to reach `least`, and be no further than
/// `margin` behind the best kind. Empty when nothing is near enough.
pub fn by_scores(near: &Near) -> Vec<Kind> {
    let limits = limits(near.clap);
    let mut best: Vec<(Kind, f32)> = Kind::ALL
        .into_iter()
        .filter_map(|kind| {
            ANCHORS
                .iter()
                .zip(&near.scores)
                .filter(|((of, _), _)| *of == kind)
                .map(|(_, score)| *score)
                .max_by(f32::total_cmp)
                .map(|score| (kind, score))
        })
        .collect();
    best.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some(&(_, top)) = best.first() else {
        return Vec::new();
    };
    best.into_iter()
        .filter(|(_, score)| *score >= limits.least && top - score <= limits.margin)
        .map(|(kind, _)| kind)
        .collect()
}

/// What is said to the user that asks for an answer from them.
const ASKED: [&str; 12] = [
    "what do you think",
    "can you",
    "could you",
    "would you",
    "do you",
    "are you",
    "have you",
    "tell us",
    "tell me",
    "how about you",
    "what about you",
    "your thoughts",
];
const CODE_WORDS: [&str; 24] = [
    "algorithm",
    "array",
    "function",
    "complexity",
    "big o",
    "o n",
    "linked list",
    "hash map",
    "hashmap",
    "binary tree",
    "recursion",
    "compile",
    "stack trace",
    "exception",
    "null pointer",
    "unit test",
    "sql query",
    "regex",
    "leetcode",
    "python",
    "javascript",
    "typescript",
    "debug",
    "refactor",
];
/// Applications and sites where code is written or practised.
const CODE_PLACES: [&str; 22] = [
    "visual studio",
    "vscode",
    "vs code",
    "code oss",
    "vscodium",
    "cursor",
    "zed",
    "intellij",
    "pycharm",
    "webstorm",
    "goland",
    "rustrover",
    "android studio",
    "xcode",
    "terminal",
    "konsole",
    "alacritty",
    "kitty",
    "leetcode",
    "hackerrank",
    "coderpad",
    "codesignal",
];
const OPINION: [&str; 14] = [
    "i think",
    "i believe",
    "in my opinion",
    "i disagree",
    "i agree",
    "should we",
    "we should",
    "what if we",
    "on the other hand",
    "i would rather",
    "i d rather",
    "the problem is",
    "pros and cons",
    "versus",
];
/// The user looking for a word.
const SEARCHING: [&str; 12] = [
    "what s the word",
    "what is the word",
    "how do you say",
    "what do you call",
    "what s it called",
    "what is it called",
    "the term for",
    "apa ya",
    "apa namanya",
    "apa sih",
    "apa itu namanya",
    "lupa",
];
const FILLERS: [&str; 5] = ["um", "uh", "umm", "uhm", "hmm"];

/// Whether `phrase` stands in `text` as whole words. Both are normalized.
fn has(text: &str, phrase: &str) -> bool {
    format!(" {text} ").contains(&format!(" {phrase} "))
}

/// The kinds the words alone point to, for when the embedder cannot say.
/// Cheap and narrow: each rule wants words that leave little doubt.
pub fn by_rules(talk: &str, app: &str, title: &str) -> Vec<Kind> {
    let lines = spoken(talk);
    let start = lines.len().saturating_sub(CONTEXT_LINES);
    let recent = &lines[start..];
    let mut kinds = Vec::new();

    // What they said since the user last spoke asks something of the user:
    // a question is often finished in a line of its own ("... and how you
    // overcame it.").
    let waiting = waiting_for_me(recent);
    let words = crate::agent::normalize(&waiting);
    if waiting.contains('?') || ASKED.iter().any(|phrase| has(&words, phrase)) {
        kinds.push(Kind::Reply);
    }

    let all = crate::agent::normalize(
        &recent
            .iter()
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join(" "),
    );
    let place = crate::agent::normalize(&format!("{app} {title}"));
    if CODE_WORDS.iter().any(|word| has(&all, word))
        || CODE_PLACES.iter().any(|word| has(&place, word))
    {
        kinds.push(Kind::Code);
    }
    if OPINION.iter().any(|phrase| has(&all, phrase)) {
        kinds.push(Kind::Stance);
    }
    // The user's own newest line trails off or asks for a word.
    if let Some((_, mine)) = recent.iter().rev().find(|(mine, _)| *mine) {
        let words = crate::agent::normalize(mine);
        let searching = SEARCHING.iter().any(|phrase| has(&words, phrase));
        let fillers = words
            .split(' ')
            .filter(|word| FILLERS.contains(word))
            .count();
        if searching || fillers >= 2 {
            kinds.push(Kind::Word);
        }
    }
    kinds
}

/// Questions that ask the user to take a side, where a debate fits even
/// though the question is put to them.
const TAKE_A_SIDE: [&str; 9] = [
    "do you agree",
    "do you disagree",
    "what do you think about",
    "what is your opinion",
    "what s your opinion",
    "your take",
    "which is better",
    "which one would you",
    "would you rather",
];

/// The kinds that fit. The words decide what the talk is doing: a question
/// put to the user, a debate, the user searching for a word. The embedder
/// can only add a reply or code, and only EmbeddingGemma 2: CLAP2's text
/// side was taught on descriptions of sounds and put an interview down as a
/// debate. A question put to the user that does not ask them to take a side
/// leaves the debate out: an interview is answered, not argued.
pub fn kinds(near: Option<&Near>, talk: &str, app: &str, title: &str) -> Vec<Kind> {
    let mut found = by_rules(talk, app, title);
    if found.contains(&Kind::Reply) && found.contains(&Kind::Stance) {
        let asked = crate::agent::normalize(&waiting_for_me(&spoken(talk)));
        let side = TAKE_A_SIDE.iter().any(|phrase| has(&asked, phrase));
        if !side {
            found.retain(|kind| *kind != Kind::Stance);
        }
    }
    if let Some(near) = near.filter(|near| !near.clap) {
        for kind in by_scores(near) {
            if matches!(kind, Kind::Reply | Kind::Code) && !found.contains(&kind) {
                found.push(kind);
            }
        }
    }
    // A question waiting for the user comes first.
    found.sort_by_key(|kind| *kind != Kind::Reply);
    found
}

/// What the other side said since the user last spoke, oldest first.
fn waiting_for_me(lines: &[(bool, &str)]) -> String {
    let start = lines
        .iter()
        .rposition(|(mine, _)| *mine)
        .map_or(0, |at| at + 1);
    lines[start..]
        .iter()
        .map(|(_, text)| *text)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The talk as (said by the user, words) pairs.
fn spoken(talk: &str) -> Vec<(bool, &str)> {
    talk.lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("Me:")
                .map(|rest| (true, rest.trim()))
                .or_else(|| line.strip_prefix("Them:").map(|rest| (false, rest.trim())))
        })
        .collect()
}

/// The bubbles for these kinds, at most `MOST`, in their order. Every kind
/// but a debate is one bubble; a debate takes the room that is left, at
/// least Agree and Disagree, so the others give way to it from the last.
pub fn bubbles(kinds: &[Kind]) -> Vec<Bubble> {
    const STANCE: [Bubble; 4] = [
        Bubble::Agree,
        Bubble::Disagree,
        Bubble::Ask,
        Bubble::Neutral,
    ];
    let mut ordered: Vec<Kind> = Vec::new();
    for kind in kinds {
        if !ordered.contains(kind) {
            ordered.push(*kind);
        }
    }
    let debate = ordered.contains(&Kind::Stance);
    let mut singles: Vec<Kind> = ordered
        .iter()
        .copied()
        .filter(|kind| *kind != Kind::Stance)
        .collect();
    let room = if debate { MOST - 2 } else { MOST };
    singles.truncate(room);
    let stance_room = MOST - singles.len();
    let mut shown = Vec::new();
    for kind in ordered {
        match kind {
            Kind::Stance => shown.extend(STANCE.iter().take(stance_room)),
            kind if singles.contains(&kind) => shown.push(match kind {
                Kind::Reply => Bubble::Reply,
                Kind::Code => Bubble::Code,
                Kind::Word => Bubble::Word,
                Kind::Stance => unreachable!(),
            }),
            _ => {}
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_context_is_the_newest_talk_and_the_window_in_front() {
        let talk = (1..=9)
            .map(|n| format!("Them: line {n}\n"))
            .collect::<String>();
        let context = context(&talk, "Google Chrome", "Meet - Weekly");
        assert!(context.starts_with("Them: line 4\n"), "{context}");
        assert!(
            context.ends_with("Them: line 9\nIn front: Google Chrome, Meet - Weekly"),
            "{context}"
        );
        assert_eq!(context.lines().count(), CONTEXT_LINES + 1);
        assert_eq!(super::context("", "", ""), "");
        assert_eq!(super::context("Me: hi\n", "", " "), "Me: hi");
        assert_eq!(super::context("", "Slack", ""), "In front: Slack");
    }

    fn near(clap: bool, by_kind: &[(Kind, f32)]) -> Near {
        Near {
            scores: ANCHORS
                .iter()
                .map(|(kind, _)| {
                    by_kind
                        .iter()
                        .find(|(of, _)| of == kind)
                        .map_or(0.0, |(_, score)| *score)
                })
                .collect(),
            clap,
        }
    }

    #[test]
    fn the_kinds_near_the_best_one_are_chosen() {
        let gemma = near(
            false,
            &[
                (Kind::Code, 0.62),
                (Kind::Reply, 0.60),
                (Kind::Stance, 0.40),
            ],
        );
        assert_eq!(by_scores(&gemma), vec![Kind::Code, Kind::Reply]);
        // Nothing near enough: nothing chosen.
        let far = near(false, &[(Kind::Code, 0.40)]);
        assert!(by_scores(&far).is_empty());
        // CLAP2's numbers are lower.
        let clap = near(true, &[(Kind::Word, 0.33)]);
        assert_eq!(by_scores(&clap), vec![Kind::Word]);
        // The nearest sentence of a kind counts, not the first.
        let mut one = near(false, &[]);
        let last_reply = ANCHORS
            .iter()
            .rposition(|(kind, _)| *kind == Kind::Reply)
            .unwrap();
        one.scores[last_reply] = 0.7;
        assert_eq!(by_scores(&one), vec![Kind::Reply]);
        // An answer of another length is no answer.
        let short = Near {
            scores: vec![0.9],
            clap: false,
        };
        assert!(by_scores(&short).len() <= 1);
        // Vectors that do not fit make no answer at all.
        let anchors = vec![vec![1.0, 0.0]; ANCHORS.len()];
        assert!(Near::of("clap2-xs.gguf", &anchors, &[1.0]).is_none());
        assert!(Near::of("x.gguf", &anchors[1..], &[1.0, 0.0]).is_none());
        let made = Near::of("embeddinggemma-2-Q8_0.gguf", &anchors, &[2.0, 0.0]).unwrap();
        assert!(!made.clap && made.scores.iter().all(|s| (s - 1.0).abs() < 1e-6));
        assert!(
            Near::of("clap2-xs.gguf", &anchors, &[0.0, 3.0])
                .unwrap()
                .clap
        );
        assert_eq!(anchor_sentences().len(), ANCHORS.len());
    }

    #[test]
    fn the_rules_read_the_words_when_the_embedder_cannot() {
        let asked = "Them: Thanks for coming.\nThem: So where does the migration stand?\n";
        assert_eq!(by_rules(asked, "", ""), vec![Kind::Reply]);
        // Answered already: nothing waits for the user.
        let answered = format!("{asked}Me: Almost done.\n");
        assert!(by_rules(&answered, "", "").is_empty());
        assert_eq!(
            by_rules("Them: Could you walk us through it\n", "", ""),
            vec![Kind::Reply]
        );
        let code = "Them: Write a function that reverses a linked list.\n";
        assert_eq!(by_rules(code, "", ""), vec![Kind::Code]);
        assert_eq!(
            by_rules("Me: ok\n", "Code - OSS", "main.rs - gesit"),
            vec![Kind::Code]
        );
        assert_eq!(
            by_rules("Me: ok\n", "Google Chrome", "Two Sum - LeetCode"),
            vec![Kind::Code]
        );
        // "code" in a word does not count, nor "zed" in "organized".
        assert!(by_rules("Them: we organized the codebook\n", "", "").is_empty());
        let debate = "Them: I think we should move to Postgres.\nMe: hmm\n";
        assert_eq!(by_rules(debate, "", ""), vec![Kind::Stance]);
        let stuck = "Them: And the results?\nMe: They were, um, uh, how do you say\n";
        assert_eq!(by_rules(stuck, "", ""), vec![Kind::Word]);
        assert_eq!(
            by_rules("Me: itu lho, apa ya namanya\n", "", ""),
            vec![Kind::Word]
        );
        // One "um" is how people talk.
        assert!(by_rules("Me: um yes, that works\n", "", "").is_empty());
        // Their fillers are not the user's search.
        assert!(by_rules("Them: um, uh, well\n", "", "").is_empty());
        assert!(by_rules("", "", "").is_empty());
    }

    #[test]
    fn the_words_decide_and_the_embedder_only_adds() {
        let talk = "Them: What do you think?\n";
        let code = near(false, &[(Kind::Code, 0.8)]);
        assert_eq!(
            kinds(Some(&code), talk, "", ""),
            vec![Kind::Reply, Kind::Code]
        );
        let nothing = near(false, &[]);
        assert_eq!(kinds(Some(&nothing), talk, "", ""), vec![Kind::Reply]);
        assert_eq!(kinds(None, talk, "", ""), vec![Kind::Reply]);
        // The embedder never starts a debate or a search for a word.
        let wrong = near(false, &[(Kind::Stance, 0.9), (Kind::Word, 0.9)]);
        assert!(kinds(Some(&wrong), "Them: Nice to meet you.\n", "", "").is_empty());
        // CLAP2 is not asked about talk at all.
        let clap = near(true, &[(Kind::Code, 0.9)]);
        assert!(kinds(Some(&clap), "Them: Nice to meet you.\n", "", "").is_empty());
    }

    #[test]
    fn an_interview_question_is_answered_not_debated() {
        // What the user saw: an interview became a debate.
        let interview = "Them: How would your colleagues describe you?\nMe: I think they would say dependable.\nThem: That's great. Can you tell me about a challenge you faced at work?\nThem: and how you overcame it.\n";
        let clap = near(true, &[(Kind::Stance, 0.5), (Kind::Word, 0.5)]);
        assert_eq!(kinds(Some(&clap), interview, "", ""), vec![Kind::Reply]);
        assert_eq!(
            bubbles(&kinds(None, interview, "", "")),
            vec![Bubble::Reply]
        );
        // Asked to take a side, both fit.
        let side = "Them: I think we should move to Postgres. Do you agree?\n";
        assert_eq!(kinds(None, side, "", ""), vec![Kind::Reply, Kind::Stance]);
    }

    #[test]
    fn at_most_four_bubbles_and_a_debate_keeps_two_sides() {
        assert_eq!(
            bubbles(&[Kind::Stance]),
            vec![
                Bubble::Agree,
                Bubble::Disagree,
                Bubble::Ask,
                Bubble::Neutral
            ]
        );
        assert_eq!(
            bubbles(&[Kind::Reply, Kind::Stance]),
            vec![Bubble::Reply, Bubble::Agree, Bubble::Disagree, Bubble::Ask]
        );
        assert_eq!(
            bubbles(&[Kind::Code, Kind::Stance, Kind::Reply, Kind::Word]),
            vec![Bubble::Code, Bubble::Agree, Bubble::Disagree, Bubble::Reply]
        );
        assert_eq!(
            bubbles(&[Kind::Word, Kind::Reply, Kind::Code, Kind::Word]),
            vec![Bubble::Word, Bubble::Reply, Bubble::Code]
        );
        assert!(bubbles(&[]).is_empty());
        for kinds in [
            vec![Kind::Stance, Kind::Reply, Kind::Code, Kind::Word],
            vec![Kind::Reply, Kind::Code, Kind::Word, Kind::Stance],
        ] {
            assert!(bubbles(&kinds).len() <= MOST, "{kinds:?}");
        }
    }

    #[test]
    fn a_bubble_has_a_label_a_job_and_a_name() {
        for bubble in Bubble::ALL {
            assert!(!bubble.label().is_empty());
            assert_eq!(Bubble::named(bubble.key()), Some(bubble));
            assert!(
                crate::hearing::ASSIST.contains(&format!("\"{}\"", bubble.job())),
                "{bubble:?}"
            );
        }
        assert_eq!(Bubble::named("dance"), None);
        // The click of an older panel still means a reply.
        assert_eq!(
            serde_json::from_str::<Bubble>("\"best\"").unwrap(),
            Bubble::Reply
        );
    }
}
