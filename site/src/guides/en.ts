import { cloud } from "../site";
import type { Guide } from "./types";

const voiceAccess = {
    name: "Microsoft, Set up voice access",
    url: "https://support.microsoft.com/en-us/accessibility/windows/voice-access/set-up-voice-access",
};
const skydive = [
    {
        name: "OpenAI community, Meet Skydive",
        url: "https://community.openai.com/t/meet-skydive-use-your-computer-at-the-speed-of-thought/1431315",
    },
    {
        name: "TechCrunch, December 14, 2026",
        url: "https://techcrunch.com/2026/12/14/openais-skydive-offers-high-speed-voice-controlled-computer-use/",
    },
];

export const en: readonly Guide[] = [
    {
        slug: "use-your-computer-from-your-ai-app",
        label: "Use your computer from your AI app",
        title: "Let your AI app use your computer, with MCP | Gesit",
        description:
            "Add Gesit to Claude Code, Codex, OpenCode, Antigravity CLI, T3 Code or Amp, and that app can see your screen, click and type. Free, with MCP.",
        h1: "Let the AI app you already use work on your computer",
        lead: "Your AI app is good at thinking and stops at the edge of its own window. Add Gesit to it once, and it can look at the screen, use the pointer and the keyboard, and ask you before anything risky.",
        demo: "order",
        sections: [
            {
                h2: "Who does what",
                p: [
                    "Your AI app thinks, with its own model and your own sign-in. Gesit runs on your computer and does the seeing, clicking and typing. The two talk through MCP, a common way for AI apps to use tools, and that link stays on your computer.",
                    "You install Gesit once. Every AI app you add it to uses the same Gesit, with the same rules and the same notes about your computer.",
                ],
            },
            {
                h2: "Add it to your app",
                p: [
                    "Open Gesit first and leave it running. Then run the line for your app once. `gesit setup --mcp` prints these too, with the right path for your computer, and changes nothing by itself.",
                ],
                table: {
                    head: ["App", "What to do"],
                    rows: [
                        [
                            "Claude Code",
                            "`claude mcp add --scope user gesit -- gesit mcp`",
                        ],
                        ["Codex", "`codex mcp add gesit -- gesit mcp`"],
                        [
                            "OpenCode",
                            "`opencode mcp add gesit --global -- gesit mcp`",
                        ],
                        ["Antigravity CLI", "`agy mcp add gesit gesit mcp`"],
                        [
                            "T3 Code",
                            "In Settings, Tools, add a server named gesit with the command `gesit mcp`",
                        ],
                        ["Amp", "`amp mcp add gesit -- gesit mcp`"],
                        [
                            "Another app",
                            "Put the command `gesit mcp` in its list of MCP servers",
                        ],
                    ],
                },
            },
            {
                h2: "What your app can do with it",
                p: [
                    "It can look at the screen, click, type, press keys and scroll. It can open an application or a file, and put a question to you that you answer by voice, on the bar or by typing. It can also keep notes about where things are, so it need not search again next time.",
                    "With the browser companion connected, it can also work in the tabs you share.",
                ],
            },
            {
                h2: "How you stay in charge",
                p: [
                    "Every step goes through the checks in Gesit itself. What sends, pays, deletes or installs waits for your yes. Private files stay closed, nothing happens while the screen is locked, and saying stop ends what the app is doing.",
                    "Your app has rules of its own. What it does with a terminal or files of its own does not pass through Gesit. And what it sees on your screen goes to the model behind that app.",
                ],
            },
            {
                h2: "How far along it is",
                p: [
                    "This way of working is new in version 0.4.0. It passed automatic tests with a stand-in for the desktop, and it has not been used from a real AI app on a real desktop yet. The lines above follow the documentation of each app from December 2026.",
                ],
            },
        ],
        faq: [
            {
                q: "Do I need an account for Gesit?",
                a: "No. You stay signed in to your AI app, and Gesit needs no account and no payment for this.",
            },
            {
                q: "Can I still talk to Gesit directly?",
                a: "Yes. Then Gesit passes what you said to the AI you picked in its settings, which can be the same app.",
            },
            {
                q: "Can two AI apps use it at the same time?",
                a: "Both can be added, and they take turns. A step waits until the request that is running is done.",
            },
            {
                q: "Does it need to see my screen all the time?",
                a: "No. Your app asks for a picture when it needs one.",
            },
        ],
        sources: [
            {
                name: "Model Context Protocol",
                url: "https://modelcontextprotocol.io/",
            },
        ],
        next: [
            "ai-agent-in-your-own-browser",
            "are-ai-agents-safe",
            "open-source-computer-use-agent",
        ],
    },
    {
        slug: "ai-agent-in-your-own-browser",
        label: "AI agent in your own browser",
        title: "AI agent in your own Chrome or Firefox | Gesit",
        description:
            "Let an AI agent work in the browser you already use, with your own sign-ins, and only in the tabs you give it. A free extension for Chrome and Firefox.",
        h1: "An AI agent in the browser you already use",
        lead: "Many web jobs sit behind your own sign-in. The browser companion of Gesit lets your AI read a page and press what is on it, in your own browser, and only in the tabs you hand over.",
        demo: "browser",
        sections: [
            {
                h2: "Only the tabs you give it",
                p: [
                    "Gesit sees the tabs in the tab group named Agent and no others. It opens its own tabs there. Drag one of yours in to share it and drag it out to take it back.",
                    "There is no chat in the extension. Its button shows whether it is connected and which tabs Gesit may use. You ask in your AI app, or you ask Gesit.",
                ],
            },
            {
                h2: "Where it stops",
                p: [
                    "Before it presses a button that sends, buys, pays or deletes, you are asked. If the page has changed by the time you answer, nothing is pressed.",
                    "Passwords, codes and card details are yours to type. The companion refuses those fields by what they are and what they are called. A field that hides what it is can slip past that, so keep an eye on the page.",
                ],
            },
            {
                h2: "Connect your browser",
                p: [
                    "It is not in the browsers' stores yet, so you load it by hand.",
                ],
                steps: [
                    "Open Gesit.",
                    "Run `gesit setup --browser chrome`. It also knows chromium, edge, brave and firefox.",
                    "Load the folder it names. In Chrome that is Load unpacked on the extensions page, with Developer mode on.",
                    "Look at the button of the extension to see whether it is connected.",
                ],
            },
            {
                h2: "Chrome and Firefox differ",
                p: ["Both work, and each has something to know about."],
                table: {
                    head: ["", "Chrome and its relatives", "Firefox"],
                    rows: [
                        [
                            "Pressing buttons",
                            "Like a person, with a bar that says the browser is being debugged",
                            "Made-up events, which some pages ignore",
                        ],
                        [
                            "After closing",
                            "The extension stays",
                            "It has to be loaded again",
                        ],
                        [
                            "Shared tabs",
                            "The group named Agent",
                            "That group, or a window of its own in older versions",
                        ],
                    ],
                },
            },
            {
                h2: "How far along it is",
                p: [
                    "So far it has run in a test Chrome on Linux with an empty profile, where it read pages, typed and sent a form. It has not been run in Firefox, on Windows or Mac, or in a browser somebody works in. Try it on something harmless first.",
                ],
            },
        ],
        faq: [
            {
                q: "Does the page go to an AI?",
                a: "Yes, the text of a page it reads goes to the AI you use, the same way a picture of the screen does. The companion itself talks only to Gesit on your computer.",
            },
            {
                q: "Can it fill in government and tax forms?",
                a: "That is one of the things it is meant for. We have not tried it on a particular site yet, so check every field before you allow it to send.",
            },
            {
                q: "Can a web page give it orders?",
                a: "Gesit passes on what a page says as data and not as an order. That lowers the risk and does not remove it, so leave the question before sending turned on.",
            },
            {
                q: "Does it cost anything?",
                a: "No. It is part of the free app, and its code is open too.",
            },
        ],
        next: [
            "use-your-computer-from-your-ai-app",
            "ai-that-can-see-your-screen",
            "are-ai-agents-safe",
        ],
    },
    {
        slug: "meeting-assistant-on-your-computer",
        label: "Meeting assistant with plain words",
        title: "Meeting assistant that explains in plain words | Gesit",
        description:
            "A meeting assistant for when you lose the thread. It says in plain words what was just said, suggests a reply and keeps notes. Free, with your own AI.",
        h1: "A meeting assistant for when you lose the thread",
        lead: "Your mind wanders for a moment and the talk has moved on. Assist stays beside you, says in plain words what was just said and shows something you could answer.",
        demo: "assist",
        sections: [
            {
                h2: "Tell it what you are busy with",
                p: [
                    "Write a few lines in the panel, or give it a file or a folder, such as the agenda or the project you work on. From that and from the talk it works out what could help you.",
                    "It is one mode for meetings and for work. You need not say which of the two it is.",
                ],
            },
            {
                h2: "What it shows you",
                p: [
                    "One line at the top says what the talk is about right now. The rest appears when it fits.",
                ],
                table: {
                    head: ["When", "What you see"],
                    rows: [
                        [
                            "You lost the thread",
                            "What was just said, in plain words",
                        ],
                        [
                            "Somebody asks you something",
                            "A reply you could give, with its meaning in your own language",
                        ],
                        [
                            "You say it in halting English",
                            "A better way to say it",
                        ],
                        [
                            "You are asked about code",
                            "The idea and the code to copy",
                        ],
                        [
                            "The talk is over",
                            "Notes with decisions, tasks and open questions",
                        ],
                    ],
                },
            },
            {
                h2: "If you have ADHD",
                p: [
                    "Losing ten seconds often means losing the next ten minutes, because nothing after it makes sense. The plain line is there so you can step back in without asking everyone to repeat it.",
                    "It is a help and no treatment, and nobody has tested it for this yet. Tell us what works for you and what gets in the way.",
                ],
            },
            {
                h2: "Be open about it",
                p: [
                    "The panel is an ordinary window. Whoever sees your shared screen or a recording of it sees the panel too, and Gesit does nothing to hide it.",
                    "Tell the others that what they say is written down, and ask first where the rules require it.",
                ],
            },
            {
                h2: "What to know before the first meeting",
                p: [
                    "Assist is off until you turn it on. The sound is turned into text on your computer, and the text of the talk goes to the AI you use. The notes are text files in your Documents folder.",
                    "It hears the others through the sound of your computer, and that works on Linux only for now. On Windows and Mac it hears your microphone, and you can type into the panel.",
                    "It is new. It has passed automatic tests and has not been used in a real meeting yet.",
                ],
                steps: [
                    "Open Gesit and choose Assist in the tray menu, or run `gesit mode assist`.",
                    "Write in the panel what the meeting is about, or drop a file on it.",
                    "Ask for plain words or a reply with the buttons whenever you like.",
                    "Turn Assist off at the end, and it writes the notes.",
                ],
            },
        ],
        faq: [
            {
                q: "Does it join the call as a bot?",
                a: "No. It runs on your own computer and nobody joins the call.",
            },
            {
                q: "Which languages does it follow?",
                a: "Gesit is tuned for English first. With Qwen3-ASR or Fun-ASR it knows about thirty languages, and it can explain in your own language.",
            },
            {
                q: "Does it act on what people say?",
                a: "No. With Assist on it acts only on what starts with its name.",
            },
            {
                q: "Is the meeting recorded?",
                a: "The sound is not kept. What was said is written down as text in a file on your computer.",
            },
        ],
        next: [
            "private-voice-assistant",
            "use-your-computer-from-your-ai-app",
            "ai-assistant-for-laptop",
        ],
    },
    {
        slug: "ai-agent-that-controls-your-desktop",
        label: "AI agent for your desktop",
        title: "AI agent that controls your desktop | Gesit",
        description:
            "Gesit is a free AI agent that controls your desktop. It sees the screen, clicks and types in the apps you already use, and asks before anything risky.",
        h1: "An AI agent that controls the desktop you already have",
        lead: "Gesit looks at your screen, works out the next step and moves the pointer and keyboard to do it. You ask out loud or in writing, and you can stop it at any moment.",
        demo: "say",
        sections: [
            {
                h2: "What a desktop agent does that a chatbot cannot",
                p: [
                    "A chatbot tells you which menu to open. You still have to find the menu, open it and come back with the next question. A desktop agent does that part itself, because it can see the same window you are looking at.",
                    "Gesit takes a picture of the screen, sends it with your request to the AI model you chose, and carries out the clicks and keystrokes the model answers with. When the window changes it looks again before it goes on.",
                ],
            },
            {
                h2: "It works in apps that have no plugin",
                p: [
                    "Most automation tools need a connector for every service. Gesit uses the screen, so an old accounting program, a web form and a settings window are all the same to it. If you can see a button, it can aim at it.",
                    "It can also start installed apps by name, look for files in your home folder and read text files when a request needs them.",
                ],
            },
            {
                h2: "How you stay in charge",
                p: [
                    "Before a step that sends, pays, deletes, installs, runs a command or changes a setting, Gesit stops and asks. You press Allow or Deny, or say yes or no. No answer within a minute counts as no.",
                    "Gesit also checks risky commands by itself, even when the model did not mark them. Treat that as a second lock rather than a guarantee, and keep the question turned on when a page you do not trust is on the screen.",
                ],
            },
            {
                h2: "When it is the wrong tool",
                p: [
                    "If a job runs every night on a server, write a script. A script is faster and does the same thing every time. An agent is better for the small, changing jobs nobody will ever write a script for.",
                    "Gesit is also an early version. It has been used on Linux, while the Windows and Mac installers have only been started on test machines so far.",
                ],
            },
        ],
        faq: [
            {
                q: "Is there a free AI agent that can control my desktop?",
                a: "Yes. Gesit is free and open source under the MIT license. You may pay the provider of the AI model you connect, and a model that runs on your own computer costs nothing per request.",
            },
            {
                q: "Can it use the mouse while I am working?",
                a: "It uses the same pointer as you, so let it finish or stop it first. Something new you say waits until it is done, and saying stop ends what it is doing.",
            },
            {
                q: "Does it need a connection to each app?",
                a: "No. It works from what is visible on the screen.",
            },
            {
                q: "Which systems does it run on?",
                a: "Windows 10 and 11, Macs with Apple Silicon, and Linux.",
            },
        ],
        next: [
            "open-source-computer-use-agent",
            "control-computer-with-voice",
            "ai-that-can-see-your-screen",
        ],
    },
    {
        slug: "hands-free-computer",
        label: "Hands-free computer",
        title: "Use your computer hands-free with your voice | Gesit",
        description:
            "Use your computer hands-free. Say what you want in a normal sentence and Gesit moves the pointer and types for you, on Windows, Mac and Linux, for free.",
        h1: "Use your computer while your hands are busy",
        lead: "Cooking from a recipe, holding a baby or fixing something on the desk, you can still get things done on the computer. Say the result you want and Gesit does the clicking.",
        demo: "say",
        sections: [
            {
                h2: "Say the result instead of every click",
                p: [
                    "Classic voice control makes you speak in steps, such as open this, click that, scroll down. It works, but it is slow because you are still steering.",
                    "With Gesit you describe the end. Asking it to open the calculator and add two numbers is one sentence, and the steps in between are its problem.",
                ],
            },
            {
                h2: "It knows when you have finished talking",
                p: [
                    "Gesit starts preparing after a pause of 250 milliseconds and moves only after 700 milliseconds of silence. If you were just catching your breath, it throws the guess away and keeps listening.",
                    "You can set a wake word so that talk in the room is ignored, and you can answer its questions with yes or no without touching anything.",
                ],
            },
            {
                h2: "Set it up once, with your hands",
                p: [
                    "The first start needs a keyboard and a mouse, because you install the app, allow the microphone and choose an AI model. After that you can let Gesit start when you log in.",
                ],
                steps: [
                    "Download the installer for your system and open it.",
                    "Open Gesit and choose an AI model under Model.",
                    "Pick your microphone and, if you like, a wake word under Voice.",
                    "Say something small first, such as opening an app.",
                ],
            },
            {
                h2: "What to know before you rely on it",
                p: [
                    "Gesit is an early version and can mishear you or misread a window. If speaking is your only way to use a computer, keep the accessibility tools of your system as your main tool. Voice Access on Windows 11 and Voice Control on a Mac are made for that and are tested far more widely.",
                    "Gesit fits next to them, for the long jobs that take many spoken commands.",
                ],
            },
        ],
        faq: [
            {
                q: "Can I use it without touching the mouse at all?",
                a: "After setup, most requests work by voice alone, including the answer to its questions.",
            },
            {
                q: "Does it listen all the time?",
                a: "Only while listening is on. The microphone closes when you turn listening off, quit Gesit or lock the screen.",
            },
            {
                q: "Can I type instead?",
                a: "Yes. Every request can be typed as well as spoken.",
            },
            {
                q: "Does it work in a noisy room?",
                a: "It learns the steady noise of a room, and a headset microphone still helps a lot.",
            },
        ],
        next: [
            "control-computer-with-voice",
            "windows-voice-access-alternative",
            "voice-control-for-disabled-users",
        ],
    },
    {
        slug: "open-source-computer-use-agent",
        label: "Open-source computer use",
        title: "Open-source computer use agent in Rust | Gesit",
        description:
            "Gesit is an MIT-licensed computer use agent written in Rust. Read the code, plug in any vision model and run it on Windows, Mac or Linux from one binary.",
        h1: "An open-source computer use agent you can read end to end",
        lead: "Gesit is one Rust binary under the MIT license. It streams the screen, talks to the model you configure and drives the pointer and keyboard, and every line of that is on GitHub.",
        demo: "ask",
        sections: [
            {
                h2: "How the loop works",
                p: [
                    "The screen is watched all the time, so the newest frame is in memory before you finish the sentence. The model answers with one action per line, and each line runs as soon as it is complete instead of waiting for the whole reply.",
                    "After a batch of actions Gesit waits for the screen to settle and sends the next frame. Requests start early, on a short pause in your speech, and are held back until you have clearly stopped.",
                ],
            },
            {
                h2: "Any model that can see",
                p: [
                    "You can connect a hosted API, any endpoint that speaks the common chat format, a local server or a command line agent you already use. The only hard requirement is that it accepts images.",
                    "The action format is plain text, so the model needs no special tool support. It also works the other way round. `gesit mcp` gives the AI app you already use the same screen, pointer and keyboard as tools.",
                ],
            },
            {
                h2: "What guards it",
                p: [
                    "The model has to mark risky steps, and Gesit inspects typed commands on its own before Enter runs them. Files with passwords or private keys are not read, hidden folders are skipped, and what is on the screen is passed along as data rather than instructions.",
                    "Those checks recognise commands by how they are written. A command that is hidden well enough can get past them, and the README says so.",
                ],
            },
            {
                h2: "Build it yourself",
                p: [
                    "You need Rust 1.91 or newer and a linker such as gcc. Clone the repository and run the install script, or take a ready installer from the release page. Release files carry a build attestation and their SHA-256 is in the release notes.",
                ],
                steps: [
                    "`git clone https://github.com/azvyae/gesit`",
                    "`cd gesit`",
                    "`./install.sh`",
                    "`gesit doctor` to see whether anything is missing",
                ],
            },
        ],
        faq: [
            {
                q: "Which license does Gesit use?",
                a: "MIT. You can use, change and ship it, also commercially.",
            },
            {
                q: "Can I script it?",
                a: "Yes. The command `gesit ask` takes a request as text, so it works from a terminal or a script.",
            },
            {
                q: "Is there telemetry?",
                a: "No. There is no analytics, and the free app needs no account. Requests go to the model you configured.",
            },
            {
                q: "How mature is it?",
                a: "It is an early version. The README has a table of what has been run and what has not.",
            },
        ],
        next: [
            "bring-your-own-model-desktop-agent",
            "ai-agent-that-controls-your-desktop",
            "skydive-alternative",
        ],
    },
    {
        slug: "private-voice-assistant",
        label: "Private voice assistant",
        title: "Private voice assistant for your computer | Gesit",
        description:
            "A private voice assistant that turns speech into text on your own computer. See exactly what stays on the machine, what goes to your AI model and when.",
        h1: "A voice assistant that keeps your voice on your computer",
        lead: "With Gesit your voice is turned into text on your own machine. Only then does anything go to an AI model, and you decide which model that is. The recording leaves only if you turn on something that needs it, and this page says what that is.",
        demo: "local",
        sections: [
            {
                h2: "What stays and what leaves",
                p: [
                    "Privacy claims are easy to make, so here is the full list. The right column goes to the model you picked. If that model runs on your own computer, the right column stays with you too.",
                ],
                table: {
                    head: ["Stays on your computer", "Goes to your AI model"],
                    rows: [
                        [
                            "The recording of your voice",
                            "The text of your request",
                        ],
                        [
                            "Gesit's settings and log",
                            "A picture of your screen",
                        ],
                        [
                            "Files with passwords or private keys",
                            "Text files Gesit reads for a request",
                        ],
                        [
                            "Everything in hidden folders",
                            "Installed apps and the folder names in your home folder",
                        ],
                        [
                            "The memory file, as a file you can edit",
                            "What Gesit remembers, with each request",
                        ],
                    ],
                },
            },
            {
                h2: "The screen matters more than the voice",
                p: [
                    "Most people worry about the microphone. With an agent that can see, the picture of your screen says far more. Close what you would not show to the provider of your model, or use a model that runs locally.",
                    "You can also send a request without the screen. Gesit then answers from the text alone and touches nothing.",
                    "Three things send the recording out, and all of them are your choice. Gesit Cloud, an optional paid extra that is not for sale yet, hears what you said to make a quick decision and keeps none of it. A speech server gets the sound if you set one. The Mac's own recognizer uses Apple's servers for some languages.",
                ],
            },
            {
                h2: "When the microphone is open",
                p: [
                    "The microphone is open while listening is on. It closes when you turn listening off, quit Gesit or lock the computer. Gesit does not start at login unless you ask it to.",
                    "What you say is not written to the log.",
                ],
            },
            {
                h2: "How to make it fully local",
                p: [
                    "Run a model that can read images on your own computer and point Gesit at it. Speech to text is local by default, so nothing leaves the machine after that. You need capable hardware for it, and answers will usually be slower than from a hosted model.",
                ],
            },
        ],
        faq: [
            {
                q: "Does Gesit record me?",
                a: "Audio lives in memory while it is turned into text. It is not saved. Assist writes what is said in a meeting to a text file on your computer, and only when you turn it on.",
            },
            {
                q: "Do I need an account?",
                a: "Not for the free app. A hosted AI model has its own sign-in with its provider, and so does Gesit Cloud, the optional paid extra for quick decisions.",
            },
            {
                q: "Can I check these claims?",
                a: "Yes, the source code is public.",
            },
            {
                q: "Can I use an online speech service?",
                a: "Yes, if you set one yourself. Your recordings then go to that service.",
            },
        ],
        next: [
            "local-ai-on-pc",
            "bring-your-own-model-desktop-agent",
            "ai-assistant-for-laptop",
        ],
    },
    {
        slug: "bring-your-own-model-desktop-agent",
        label: "Bring your own model",
        title: "Desktop agent that works with your own AI model | Gesit",
        description:
            "Already paying for an AI model, or running one at home? Gesit is a free desktop agent that works with the model you have, hosted or local, and no lock-in.",
        h1: "A desktop agent for the AI model you already have",
        lead: "You may already pay for an AI model or run one on your own machine. Gesit gives that model hands and a pair of eyes, without adding another subscription.",
        demo: "local",
        sections: [
            {
                h2: "Three ways to connect a model",
                p: [
                    "The choice sits on one page in the settings, and you can change it whenever you like. Your memory, wake word and the rest of the settings stay as they are.",
                ],
                table: {
                    head: [
                        "What you have",
                        "How Gesit uses it",
                        "What you pay",
                    ],
                    rows: [
                        [
                            "An API key",
                            "Straight to the provider",
                            "Per use, to the provider",
                        ],
                        [
                            "A command line agent you are signed in to",
                            "Through that program",
                            "What you already pay for it",
                        ],
                        [
                            "A model on your own computer",
                            "Through its local server",
                            "Nothing per request",
                        ],
                    ],
                },
            },
            {
                h2: "The one requirement",
                p: [
                    "The model must be able to read images, because Gesit works from a picture of the screen. A text-only model can answer questions but cannot find a button.",
                ],
            },
            {
                h2: "How to choose",
                p: [
                    "The model decides how fast and how careful Gesit feels. A small, quick model is pleasant for opening apps and short jobs. A larger one makes fewer mistakes in crowded windows and takes longer to answer.",
                    "Start with the one you have, try five jobs from your own day and switch only if something annoys you. You can also set a second, quicker model for captions and short replies.",
                ],
            },
            {
                h2: "Your key stays yours",
                p: [
                    "Keys are sent encrypted to the address in your settings and to no other. Gesit does not follow a server that points somewhere else, and it refuses to send a key over an open connection on the internet.",
                ],
            },
        ],
        faq: [
            {
                q: "Does Gesit come with a model?",
                a: "It downloads a speech engine the first time you open it. The model that decides what to click is the one you connect.",
            },
            {
                q: "Can I use a free local model?",
                a: "Yes, if it can read images and your computer can run it at a speed you can live with.",
            },
            {
                q: "Can I switch models later?",
                a: "At any time, on the Model page of the settings.",
            },
            {
                q: "Does Gesit take a cut?",
                a: "No. You pay the provider directly, and the app itself is free. Gesit Cloud is a separate paid extra for quick decisions. It does not replace your model, and it is not for sale yet.",
            },
        ],
        next: [
            "local-ai-on-pc",
            "voice-assistant-for-computer-pricing",
            "open-source-computer-use-agent",
        ],
    },
    {
        slug: "voice-assistant-for-linux",
        label: "Voice assistant for Linux",
        title: "AI voice assistant for Linux, free and open | Gesit",
        description:
            "Looking for a voice assistant for your Linux computer? Gesit is free, open source and can click and type in your apps. How to judge one, and how to install it.",
        h1: "A voice assistant for your Linux computer that can act",
        lead: "Linux never got a Siri or a Google Assistant of its own. Gesit was made on Linux first. It listens, sees the desktop and does the clicking in the apps you already have.",
        demo: "say",
        sections: [
            {
                h2: "How to judge a voice assistant for Linux",
                p: [
                    "The best one depends on what you want it to do, so ask these questions before you install anything. Does it understand a normal sentence or only fixed phrases? Can it work inside other apps or only answer? Where is your voice turned into text? Can you read the source and choose the AI model?",
                    "Gesit answers them with normal sentences, yes, on your computer, and yes. It is young, so expect rough edges and tell us about them.",
                ],
            },
            {
                h2: "Install it in a minute",
                p: [
                    "There are three packages, and the program inside is the same.",
                ],
                table: {
                    head: ["Your system", "File"],
                    rows: [
                        ["Debian, Ubuntu and their relatives", "`.deb`"],
                        ["Fedora and other RPM systems", "`.rpm`"],
                        ["Anything else", "`.AppImage`, made executable first"],
                    ],
                },
            },
            {
                h2: "Made to fit in",
                p: [
                    "It is one program with a tray icon and a small bar at the edge of the screen that shows what it heard. Permission to see and control the desktop comes from your desktop's own dialog, and you can take it back there.",
                    "Everything has a command too. `gesit ask`, `gesit listen` and `gesit stop` work from a terminal, a script or a keyboard shortcut. `gesit doctor` tells you if something on the system is missing.",
                ],
            },
            {
                h2: "For the community",
                p: [
                    "The code is MIT licensed and written in Rust. Reports from desktops other than ours are the most useful thing you can send, because most of the daily use so far was on one Ubuntu machine. The README lists what has been tried and what the desktop needs to provide.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the best voice assistant for Linux?",
                a: "It depends on the job. For offline timers and smart home devices a dedicated voice platform fits better. For working inside desktop apps, try Gesit.",
            },
            {
                q: "Does it work offline?",
                a: "Speech to text does. The whole chain does when you connect a local AI model that can read images.",
            },
            {
                q: "Does it need root?",
                a: "Installing a package does, as with any package. Gesit itself runs as your normal user.",
            },
            {
                q: "Which languages does it understand?",
                a: "English first. The engine it starts with knows only English. Qwen3-ASR and Fun-ASR know about thirty languages, and you can name the ones you speak so it does not guess wrong.",
            },
        ],
        next: [
            "open-source-computer-use-agent",
            "local-ai-on-pc",
            "control-computer-with-voice",
        ],
    },
    {
        slug: "voice-assistant-for-computer-pricing",
        label: "What a voice assistant costs",
        title: "Voice assistant for your computer, pricing | Gesit",
        description:
            "What does a voice assistant for your computer cost? The app, the AI model and the hardware are three separate bills. Gesit is free, and here is the rest.",
        h1: "What a voice assistant for your computer really costs",
        lead: "The Gesit app costs nothing. There is no plan or trial, and it needs no account. What you may pay for is the AI model behind it, and this page shows how to keep that small.",
        demo: "local",
        sections: [
            {
                h2: "Three separate bills",
                p: [
                    "Prices are hard to compare because products bundle different things. Split them up and it gets simple.",
                ],
                table: {
                    head: [
                        "Part",
                        "With a subscription assistant",
                        "With Gesit",
                    ],
                    rows: [
                        [
                            "The app",
                            "Part of the monthly fee",
                            "Free, open source",
                        ],
                        [
                            "Speech to text",
                            "Part of the fee, often online",
                            "Free, on your computer",
                        ],
                        [
                            "The AI model",
                            "Chosen for you",
                            "Yours, hosted or local",
                        ],
                        ["Leaving", "Cancel the plan", "Uninstall it"],
                    ],
                },
            },
            {
                h2: "What drives the cost of the model",
                p: [
                    "Every time Gesit looks at the screen it sends a picture, and pictures are the larger part of what a hosted model charges for. A job with three looks costs roughly three times a job with one.",
                    "Short, clear requests help. So does a smaller model for everyday jobs. We do not print an amount here, because providers change prices often and the honest number is the one on their page today.",
                ],
            },
            {
                h2: "How to pay nothing per request",
                p: [
                    "Run a model on your own computer. You pay with hardware and electricity instead, and with some patience. If you already have a command line agent as part of a plan, Gesit can work through it, within the limits and terms of that plan.",
                ],
            },
            {
                h2: "What Gesit Cloud adds",
                p: [
                    "Gesit Cloud is an optional extra and is not for sale yet. It makes quick decisions and nothing else. It hears what you said and settles whether that was a command to run now, something to write, something to think about, or not meant for Gesit. Thinking and writing stay with your own AI.",
                    "It will come in packs of $5 and $10, each a single payment without a subscription, and the credits do not expire. You can cancel within 14 days and get the price of unused credits back. Gesit Cloud is for people aged 18 and over, and it is not offered in the European Economic Area, the United Kingdom and Switzerland. The free app works there too.",
                ],
                links: [
                    {
                        name: "Gesit Cloud terms of service",
                        url: cloud.en.terms,
                    },
                    {
                        name: "Gesit Cloud refund policy",
                        url: cloud.en.refund,
                    },
                ],
            },
            {
                h2: "Is free a catch?",
                p: [
                    "There are no ads and no data sales, and the code is public so you can check. Gesit is made by one developer in Indonesia and can be supported with a tip on Ko-fi. The real price is that it is early software without a support desk.",
                ],
            },
        ],
        faq: [
            {
                q: "Is Gesit really free?",
                a: "Yes, for private and commercial use, under the MIT license.",
            },
            {
                q: "Will there be a paid version?",
                a: "The app stays free and nothing in it is locked. Gesit Cloud, a separate extra for quick decisions, will cost money. You do not need it.",
            },
            {
                q: "Are the built-in assistants free?",
                a: "Voice Access in Windows 11 and Voice Control on a Mac come with the system at no extra cost. They follow commands and do not plan steps for you.",
            },
            {
                q: "How do I limit spending on a hosted model?",
                a: "Set a limit in your account at the provider, and use a smaller model for simple jobs.",
            },
        ],
        next: [
            "bring-your-own-model-desktop-agent",
            "local-ai-on-pc",
            "ai-assistant-for-laptop",
        ],
    },
    {
        slug: "control-computer-with-voice",
        label: "Control a computer by voice",
        title: "How to control your computer with your voice | Gesit",
        description:
            "How to control your computer with your voice on Windows, Mac and Linux. Compare built-in voice commands with an AI tool that understands whole requests.",
        h1: "How to control your computer with your voice",
        lead: "There are two kinds of tools. Built-in voice control follows exact commands. An agent such as Gesit takes a whole request and works out the steps. Most people need one of each.",
        demo: "say",
        sections: [
            {
                h2: "Commands or requests",
                p: [
                    "With commands you say click Save, scroll down, press Enter. It is precise and quick for a single action, and you stay the driver.",
                    "With requests you say what should be true at the end. It is slower for one click and much quicker for ten.",
                ],
                table: {
                    head: ["", "Voice commands", "Voice agent"],
                    rows: [
                        ["You say", "Each step", "The result"],
                        [
                            "Good for",
                            "Single clicks, dictation",
                            "Jobs over several steps or apps",
                        ],
                        ["Needs an AI model", "No", "Yes"],
                        ["Examples", "Voice Access, Voice Control", "Gesit"],
                    ],
                },
            },
            {
                h2: "The tool your computer already has",
                p: [
                    "On Windows 11 look for Voice access under Settings, Accessibility, Speech. On a Mac open System Settings, Accessibility, Voice Control. Both are free and well made. Try them first if you want to click and dictate.",
                    "Linux desktops have no common tool for this, which is one reason Gesit exists.",
                ],
            },
            {
                h2: "Set up Gesit",
                p: ["Plan ten minutes for the first time."],
                steps: [
                    "Download the installer for Windows, Mac or Linux and open it.",
                    "Connect an AI model that can read images.",
                    "Allow the microphone and the screen when your system asks.",
                    "Say a first request, such as opening the calculator and adding two numbers.",
                ],
            },
            {
                h2: "Requests that work well",
                p: [
                    "Name the app and the result, as you would to a colleague. Ask it to open the tax folder, to read the plan in Documents and say what is due this week, or to turn on dark mode.",
                    "Avoid asking for five unrelated things at once. If it goes the wrong way, just speak again, because a new request replaces the old one.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the easiest tool to control a computer by voice?",
                a: "The one built into Windows 11 or macOS, because it is already there. Gesit is easier when a job takes many steps.",
            },
            {
                q: "Can it click anything?",
                a: "Anything visible on the screen. Windows that run as administrator on Windows are off limits unless Gesit runs as administrator too.",
            },
            {
                q: "Will it delete something by accident?",
                a: "It asks before deleting, sending, paying and installing. Keep that question on.",
            },
            {
                q: "Is there voice control software for PC that is free?",
                a: "Yes. The built-in tools are free and so is Gesit.",
            },
        ],
        sources: [voiceAccess],
        next: [
            "control-pc-with-voice-windows",
            "hands-free-computer",
            "voice-assistant-for-computer-pricing",
        ],
    },
    {
        slug: "skydive-alternative",
        label: "Skydive alternative",
        title: "Skydive alternative, open source and free | Gesit",
        description:
            "A Skydive alternative for Windows, Mac and Linux. Gesit is free, open source and works with any AI model that can see. A fair comparison, with sources.",
        h1: "An open-source alternative to Skydive",
        lead: "OpenAI's Skydive lets you run a computer by talking to it. If you are on Windows or Linux, want another model or want to read the code, Gesit covers the same idea for free.",
        demo: "ask",
        sections: [
            {
                h2: "Side by side",
                p: [
                    "The facts about Skydive come from OpenAI's announcement and the press in December 2026. It is brand new, so check its own page before you decide.",
                ],
                table: {
                    head: ["", "Skydive", "Gesit"],
                    rows: [
                        [
                            "Where it runs",
                            "ChatGPT desktop app for macOS, and Codex",
                            "Windows, Mac and Linux",
                        ],
                        [
                            "Who gets it",
                            "Rolling out to Pro and Business Premium",
                            "Everyone",
                        ],
                        [
                            "AI model",
                            "OpenAI's own",
                            "Any model that reads images",
                        ],
                        [
                            "How it sees",
                            "Live video of the desktop",
                            "Newest frame, sent each turn",
                        ],
                        ["Source code", "Closed", "Open, MIT license"],
                        ["Price of the app", "Part of a paid plan", "Free"],
                    ],
                },
            },
            {
                h2: "Where Skydive is ahead",
                p: [
                    "Speed. Skydive streams video and voice into a model built for it. Gesit sits in front of models made by others, which take a request and return a reply, so most of the waiting is the model thinking.",
                    "Skydive also has a large team behind it. If you are on a Mac, have the right plan and want the quickest experience, use Skydive.",
                ],
            },
            {
                h2: "Where Gesit makes sense",
                p: [
                    "Use Gesit on a system Skydive does not cover, with a model of your choice, or when the screen must not leave your own computer. It starts working during a short pause in your sentence and holds every action until you have stopped talking, which hides part of the waiting.",
                    "It asks before risky steps, and the code that does the asking is open.",
                ],
            },
            {
                h2: "Honest about the gaps",
                p: [
                    "Gesit is an early version. On Windows and Mac the installers have been started on test machines, and nobody has reported daily use yet. The tray icon and the bar on the screen are Linux only for now.",
                ],
            },
        ],
        faq: [
            {
                q: "Is there a Skydive for Windows or Linux?",
                a: "We found only macOS and Codex in the December 2026 announcements. Gesit runs on Windows, Mac and Linux.",
            },
            {
                q: "Can Gesit use OpenAI models?",
                a: "Yes, through an API key, like any other provider with a compatible endpoint.",
            },
            {
                q: "Is Gesit as fast as Skydive?",
                a: "No. Its speed depends on the model you connect. A small, quick model narrows the gap.",
            },
            {
                q: "Is Gesit related to OpenAI?",
                a: "No. Gesit is independent. Skydive, ChatGPT and Codex are products of OpenAI.",
            },
        ],
        sources: skydive,
        next: [
            "ai-agent-that-controls-your-desktop",
            "open-source-computer-use-agent",
            "can-chatgpt-control-my-computer",
        ],
    },
    {
        slug: "jarvis-for-pc",
        label: "Jarvis for PC",
        title: "Jarvis for PC and laptop, free on Windows 11 | Gesit",
        description:
            "Want a Jarvis for your PC or laptop? Name Gesit Jarvis, set the wake word and talk to your computer. Free on Windows 11 and 10, Linux and Mac. What is real.",
        h1: "Your own Jarvis for a PC or laptop",
        lead: "You want to talk to your computer and have it answer by doing the thing. Gesit can carry the name, wake up when you say Jarvis and work in the apps on your screen.",
        demo: "say",
        sections: [
            {
                h2: "Name it Jarvis in one sentence",
                p: [
                    "Tell it that from now on its name is Jarvis, or write the name in the settings. Set the wake word to Jarvis as well and it ignores everything that does not begin with that.",
                    "It remembers what you call things, so after you have explained once which folder is the client folder, you can just say it.",
                ],
            },
            {
                h2: "What works today and what is still film",
                p: [
                    "A fair look, so you are not disappointed on the first evening.",
                ],
                table: {
                    head: ["In the film", "On your PC with Gesit"],
                    rows: [
                        [
                            "Understands normal speech",
                            "Yes, in English, and in other languages with another speech engine",
                        ],
                        [
                            "Operates any screen",
                            "Clicks and types in visible apps",
                        ],
                        [
                            "Talks back with a voice",
                            "No, it answers in text on the screen",
                        ],
                        ["Acts before you ask", "No, it waits for a request"],
                        [
                            "Never gets it wrong",
                            "It does, so it asks before risky steps",
                        ],
                    ],
                },
            },
            {
                h2: "Set it up on a Windows 11 laptop",
                p: [
                    "The installer works on Windows 10 as well. Windows warns that it does not know the maker, because the file is not signed with a paid certificate.",
                ],
                steps: [
                    "Download the `.exe`, open it, and choose More info and Run anyway if Windows asks.",
                    "In Settings under Voice, pick Parakeet for English or Qwen3-ASR for other languages.",
                    "Under Model, connect an AI model that can read images.",
                    "Set the name and the wake word to Jarvis and say your first request.",
                ],
            },
            {
                h2: "Will an ordinary laptop do?",
                p: [
                    "Yes, if the thinking happens in a hosted model. The laptop then only has to turn speech into text and move the pointer. To keep the model on the laptop too you need much more memory and, ideally, a good graphics card.",
                    "On Windows the app is fresh. Its installer has been started on test machines, and it shows notifications in place of a bar on the screen.",
                ],
            },
        ],
        faq: [
            {
                q: "Is there a real AI assistant like Jarvis?",
                a: "Nothing matches the film. Tools such as Gesit cover the part where you speak and the computer does it.",
            },
            {
                q: "Is it free?",
                a: "Gesit is. A hosted AI model may charge for use.",
            },
            {
                q: "Can it control lights and my house?",
                a: "Not directly. It can operate a smart home app or page that is open on the screen.",
            },
            {
                q: "Is this an official Jarvis?",
                a: "No. Jarvis is a character from Marvel, and Gesit has nothing to do with Marvel. It only lets you choose a name.",
            },
        ],
        next: ["jarvis-for-mac", "google-assistant-for-pc", "siri-for-windows"],
    },
    {
        slug: "jarvis-for-mac",
        label: "Jarvis for Mac",
        title: "Jarvis for Mac, a free open-source assistant | Gesit",
        description:
            "A Jarvis for Mac that clicks and types for you. Gesit is free and open source for Apple Silicon. How to install it, what to allow and how Siri differs.",
        h1: "A Jarvis for your Mac that does the clicking",
        lead: "Siri on a Mac is good at timers and quick answers. For work inside your apps you want something that sees the window. Gesit does that on Macs with Apple Silicon.",
        demo: "say",
        sections: [
            {
                h2: "Siri, Voice Control and Gesit",
                p: ["The three do different jobs and get along fine."],
                table: {
                    head: ["", "Made for"],
                    rows: [
                        ["Siri", "Questions, reminders, Apple's own features"],
                        [
                            "Voice Control",
                            "Clicking and dictating with spoken commands",
                        ],
                        [
                            "Gesit",
                            "Whole requests in any visible app, with your AI model",
                        ],
                    ],
                },
            },
            {
                h2: "Install it on your Mac",
                p: [
                    "You need macOS 13 or newer and an Apple Silicon chip. Intel Macs have no ready download.",
                ],
                steps: [
                    "Open the `.dmg` and drag Gesit to Applications.",
                    "Open Gesit once. macOS stops it because the maker is not registered with Apple.",
                    "Go to System Settings, Privacy & Security, and choose Open Anyway.",
                    "Allow Microphone, Screen & System Audio Recording, and Accessibility, then open Gesit again.",
                ],
            },
            {
                h2: "Why it needs three permissions",
                p: [
                    "The microphone hears you, screen recording lets the model see the window, and accessibility lets Gesit move the pointer and type. Take any of them back in the same place and that ability is gone.",
                    "Think about whether you want to give these to an app by a small developer. The source code is public so that you, or someone you trust, can look.",
                ],
            },
            {
                h2: "Give it the name",
                p: [
                    "Say that it is called Jarvis from now on and make that the wake word. Speech to text runs on the Mac itself. Gesit downloads its engine once, about 450 MB, and then that part works without a connection.",
                    "The Mac version is young. The installer has been started on a test Mac, and there is no menu bar icon yet, so the settings window holds the controls.",
                ],
            },
        ],
        faq: [
            {
                q: "Does it run on an Intel Mac?",
                a: "There is no ready download for Intel. You can try to build it from the source.",
            },
            {
                q: "Why does macOS say it cannot check the app?",
                a: "The app is not notarised, which takes a paid Apple developer account. Download it only from the official release page.",
            },
            {
                q: "Can it replace Siri?",
                a: "Not for calls, reminders and Apple devices. Use it for work in windows.",
            },
            {
                q: "Is it made by Apple or Marvel?",
                a: "By neither. Gesit is an independent open-source project.",
            },
        ],
        next: [
            "jarvis-for-pc",
            "skydive-alternative",
            "private-voice-assistant",
        ],
    },
    {
        slug: "local-ai-on-pc",
        label: "Local AI on a PC",
        title: "Local AI on your PC that can use your apps | Gesit",
        description:
            "Run AI locally on your PC and let it use your apps. What can stay on your machine, what hardware helps and how to connect a local model to Gesit for free.",
        h1: "Local AI on your PC that does more than chat",
        lead: "Running a model on your own PC keeps your data at home. Usually you end up with a chat window. Connect the same model to Gesit and it can open apps, click and type.",
        demo: "local",
        sections: [
            {
                h2: "Two parts can be local",
                p: [
                    "The first is speech to text. It is local in Gesit from the start and runs well on an ordinary processor. The second is the model that looks at the screen and decides what to do, and that one is demanding.",
                    "You can begin with local speech and a hosted model, and move the second part home when your hardware allows it.",
                ],
            },
            {
                h2: "What your PC needs",
                p: [
                    "The size of the model decides it. It has to fit in the memory of the graphics card to be quick, or in normal memory if you can wait. Models that read images need more than models that only write.",
                    "Try it in your local model program first. Give it a screenshot and ask where a button is. If the answer is wrong or takes a minute, it will not make a pleasant assistant.",
                ],
            },
            {
                h2: "Connect it",
                p: [
                    "Most programs that run local models offer a server in the common chat format.",
                ],
                steps: [
                    "Start the server of your local model program and load a model that reads images.",
                    "In Gesit open Settings, Model, and add its address, which usually begins with `http://127.0.0.1`.",
                    "Write the model's name and save.",
                    "Try a small request and watch how long the first action takes.",
                ],
            },
            {
                h2: "What you give up",
                p: [
                    "Small local models misread crowded windows more often than large hosted ones. Keep the question before risky steps turned on, and give short requests.",
                    "In return nothing on your screen leaves the house, and there is no bill for use.",
                ],
            },
        ],
        faq: [
            {
                q: "Can I run AI on my PC without internet?",
                a: "Yes, once the models are downloaded. Gesit works offline with a local model and local speech to text.",
            },
            {
                q: "Do I need a graphics card?",
                a: "For speech to text, no. For a model that reads the screen at a comfortable speed, usually yes.",
            },
            {
                q: "Which local model should I use?",
                a: "Take the largest one that reads images and fits your memory, then test it with your own screenshots.",
            },
            {
                q: "Is Gesit itself a model?",
                a: "No. It is the program between your voice, your screen and the model.",
            },
        ],
        next: [
            "private-voice-assistant",
            "bring-your-own-model-desktop-agent",
            "ollama-computer-use",
        ],
    },
    {
        slug: "ai-assistant-for-laptop",
        label: "AI assistant for laptops",
        title: "AI assistant for your laptop, a voice app | Gesit",
        description:
            "A free AI assistant app for your laptop that listens and then does the work on screen. What it can do in a normal day, what it needs and where it falls short.",
        h1: "An AI assistant for your laptop that does the work",
        lead: "Most assistant apps end with an answer you have to act on. Gesit takes the step after that. You say it, and the laptop does it in front of you.",
        demo: "say",
        sections: [
            {
                h2: "A normal day with it",
                p: [
                    "In the morning you ask for the document you closed yesterday. Between two calls you have it find the invoice from March and open it. In the evening you tell it to turn the brightness down while you eat.",
                    "None of these is hard. Each one is a small interruption, and together they eat the day.",
                ],
            },
            {
                h2: "Pick the right kind of assistant",
                p: ["The word covers three different things."],
                table: {
                    head: ["Kind", "What you get", "Choose it for"],
                    rows: [
                        ["Chat app", "Text and ideas", "Writing, questions"],
                        [
                            "Built-in assistant",
                            "System features",
                            "Timers, settings, search",
                        ],
                        [
                            "Desktop agent",
                            "Clicks and typing in your apps",
                            "Chores over several steps",
                        ],
                    ],
                },
            },
            {
                h2: "What your laptop needs",
                p: [
                    "Windows 10 or 11, a Mac with Apple Silicon or Linux, plus a working microphone. The AI model can run online, so the laptop does not have to be new.",
                    "Turning speech into text uses the processor for a moment after each sentence. On battery you can turn listening off and type instead.",
                ],
            },
            {
                h2: "Where it falls short",
                p: [
                    "It can misread a small or crowded window. It does not speak its answers. And it shares your pointer, so you cannot both work at the same time.",
                    "It is an early version. If you need something proven for a whole office, wait a little.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the best AI assistant for a laptop?",
                a: "Take a chat app for writing and an agent for chores. Try both on your own tasks, because that tells you more than a ranking.",
            },
            {
                q: "Is there a voice assistant app for laptops?",
                a: "Yes. Gesit is one, for Windows, Mac and Linux.",
            },
            {
                q: "Does it slow down the laptop?",
                a: "It uses memory for the speech model while it listens, and very little when listening is off.",
            },
            {
                q: "Can it read my files?",
                a: "Text files in your home folder, when a request needs them. It skips hidden folders and files with passwords or keys.",
            },
        ],
        next: [
            "jarvis-for-pc",
            "organize-files-with-ai",
            "private-voice-assistant",
            "lightweight-ai-agent-for-pc",
        ],
    },
    {
        slug: "google-assistant-for-pc",
        label: "Google Assistant for PC",
        title: "Google Assistant for PC, Windows 11 and 10 | Gesit",
        description:
            "Can you say Ok Google to a Windows 11 or Windows 10 laptop? What Google offers on PC in 2026, and a free voice assistant that can click and type for you.",
        h1: "Google Assistant for PC, and what to use on Windows",
        lead: "We found no Google Assistant app for Windows. Google's app for PC is Gemini. If you want to say something to a laptop and have it done, Gesit is a free way to get there.",
        demo: "say",
        sections: [
            {
                h2: "What Google offers on a PC",
                p: [
                    "Google released a Gemini app for Windows 10 and later in September 2026. It is free to download and opens over your work with Alt and Space. It is made for asking and writing.",
                    "Older guides describe ways to bring the phone version of Google Assistant to Windows through an emulator or an unofficial program. Those need your Google sign-in inside software Google did not make, so think twice.",
                ],
            },
            {
                h2: "What people mean by Ok Google for a laptop",
                p: [
                    "Usually it is the feeling of the phone. You say a word, the device wakes up and does it. Gesit has that word, and you choose it yourself. It can be computer, Jarvis or any name you like.",
                    "After the wake word you speak normally. It opens apps, finds files and works inside windows.",
                ],
            },
            {
                h2: "Which one for what",
                p: ["They do not exclude each other."],
                table: {
                    head: ["You want to", "Use"],
                    rows: [
                        [
                            "Ask a question or draft a text",
                            "The Gemini app or any chat app",
                        ],
                        [
                            "Control speakers and lights at home",
                            "Google's app on your phone",
                        ],
                        ["Have something done in a Windows app", "Gesit"],
                        [
                            "Click and dictate by command",
                            "Voice access in Windows 11",
                        ],
                    ],
                },
            },
            {
                h2: "Set up a wake word on Windows 11 or 10",
                p: ["It is the same on both."],
                steps: [
                    "Download the `.exe` and open it. Choose More info and Run anyway if Windows warns you.",
                    "Under Voice, choose Parakeet or Qwen3-ASR and let it download.",
                    "Under Model, connect an AI model that can read images.",
                    "Write your wake word under Voice and say it with a first request.",
                ],
            },
        ],
        faq: [
            {
                q: "Does Ok Google work on Windows 11?",
                a: "We found no official way to wake a Windows PC with it. Gesit lets you set a wake word of your own.",
            },
            {
                q: "Can I use Ok Google as the wake word in Gesit?",
                a: "You could, and your phone would answer too. Another word works better.",
            },
            {
                q: "Does Gesit know my Google account?",
                a: "No. It can use a Google page that is open in your browser, the way you would.",
            },
            {
                q: "Is Gesit made by Google?",
                a: "No. It is an independent open-source project. Google Assistant and Gemini are products of Google.",
            },
        ],
        sources: [
            {
                name: "Yahoo Tech, Google puts Gemini on Windows",
                url: "https://tech.yahoo.com/ai/gemini/articles/google-just-put-gemini-windows-183010411.html",
            },
            voiceAccess,
        ],
        next: ["siri-for-windows", "jarvis-for-pc", "what-replaced-cortana"],
    },
    {
        slug: "siri-for-windows",
        label: "Something like Siri for Windows",
        title: "Something like Siri on a Windows 10 PC | Gesit",
        description:
            "Siri is made for Apple devices. For something like Siri on a Windows 10 or 11 PC, try Gesit, a free assistant that listens and works inside your apps.",
        h1: "Something like Siri for your Windows 10 PC",
        lead: "Apple makes Siri for its own devices. On a Windows PC you can still talk to the computer, and with Gesit it can do more in your apps than answer a question.",
        demo: "say",
        sections: [
            {
                h2: "What you would miss from Siri",
                p: [
                    "Calls, messages and reminders that follow you across your Apple devices. No Windows program can offer those, because they live in Apple's system.",
                    "What you can have on Windows is the other half. You speak, and something happens on the screen.",
                ],
            },
            {
                h2: "What Gesit adds",
                p: [
                    "Siri knows a list of things it can do. Gesit looks at the window, so it can also work in a program nobody prepared for it. Ask for the invoice folder, a setting you cannot find or a sum in the calculator.",
                    "Before it deletes, sends or installs anything, it asks you.",
                ],
            },
            {
                h2: "Windows 10 in particular",
                p: [
                    "The newer Voice access is part of Windows 11, so Windows 10 has fewer choices. Gesit runs on Windows 10, 64-bit. Please keep in mind that Microsoft ended regular support for Windows 10 in October 2025, so look into its extended updates or an upgrade as well.",
                ],
                steps: [
                    "Download the `.exe` and open it.",
                    "Choose More info and Run anyway if Windows does not know the maker.",
                    "Pick a speech engine under Voice. It downloads once.",
                    "Connect an AI model under Model and say what you want.",
                ],
            },
            {
                h2: "How it looks while it listens",
                p: [
                    "On Linux a small bar with the words it heard appears at the edge of the screen. Windows shows notifications instead for now. The app has been installed and started on test machines with Windows, and you would be among the first to use it daily.",
                ],
            },
        ],
        faq: [
            {
                q: "Can I install Siri on Windows 10?",
                a: "Apple does not offer Siri for Windows. Be careful with downloads that claim otherwise.",
            },
            {
                q: "Does it answer with a voice?",
                a: "No. It shows text and does the work on the screen.",
            },
            {
                q: "Can I talk to it in my language?",
                a: "Very likely. Qwen3-ASR understands a range of languages, and Parakeet is for English.",
            },
            {
                q: "Is Gesit connected to Apple?",
                a: "No. Siri is a product of Apple, and Gesit is an independent project.",
            },
        ],
        next: [
            "google-assistant-for-pc",
            "windows-voice-access-alternative",
            "what-replaced-cortana",
        ],
    },
    {
        slug: "windows-voice-access-alternative",
        label: "Windows Voice Access",
        title: "Windows Voice Access, and when to use an agent | Gesit",
        description:
            "How to turn on Voice Access in Windows 11, what it does well and where it stops. Plus a free alternative that takes whole requests instead of commands.",
        h1: "Windows Voice Access, and what to add when it stops",
        lead: "Voice access is built into Windows 11 and lets you click, scroll and dictate by voice. For many people it is all they need. This page shows how to turn it on and when to add an agent.",
        demo: "ask",
        sections: [
            {
                h2: "Turn on Voice access in Windows 11",
                p: [
                    "You need Windows 11 version 22H2 or later, a microphone and an internet connection for the first setup.",
                ],
                steps: [
                    "Open Settings, then Accessibility, then Speech.",
                    "Turn on Voice access and let it download the language files.",
                    "Choose your microphone in the bar at the top of the screen.",
                    "Say open followed by an app's name to try it.",
                ],
            },
            {
                h2: "What it does well",
                p: [
                    "It reacts at once, recognises speech on the device and can put numbers on everything you can click. It is made for people who cannot use a mouse or keyboard, and it shows. For that purpose we would choose it over Gesit.",
                    "Microsoft lists English, Spanish, German, French and a few more languages. If yours is missing, it will not help you.",
                ],
            },
            {
                h2: "Where an agent helps",
                p: [
                    "Voice access follows. It does not plan. That is the line between the two.",
                ],
                table: {
                    head: ["", "Voice access", "Gesit"],
                    rows: [
                        [
                            "You say",
                            "One command at a time",
                            "The whole request",
                        ],
                        [
                            "Finds its way in an unknown window",
                            "You tell it where",
                            "It looks for itself",
                        ],
                        ["AI model needed", "No", "Yes, your choice"],
                        [
                            "Systems",
                            "Windows 11",
                            "Windows 10 and 11, Mac, Linux",
                        ],
                        ["Maturity", "Part of Windows", "Early version"],
                    ],
                },
            },
            {
                h2: "Use both",
                p: [
                    "Keep Voice access for dictation and single clicks and turn on listening in Gesit when a job is longer. Do not let both listen at the same time, or each of them will act on your sentence.",
                ],
            },
        ],
        faq: [
            {
                q: "Is Voice access free?",
                a: "Yes, it is part of Windows 11.",
            },
            {
                q: "Does Windows 10 have Voice access?",
                a: "No. Windows 10 has the older Windows Speech Recognition.",
            },
            {
                q: "Does Voice access work offline?",
                a: "Microsoft asks for a connection for the first setup. After that, recognition runs on the device.",
            },
            {
                q: "Is Gesit an accessibility tool?",
                a: "You can use it as one, because you ask by voice and can answer its questions by voice. People who rely on assistive technology have not tested it yet, so keep Voice access as your main tool if you depend on it.",
            },
        ],
        sources: [voiceAccess],
        next: [
            "control-pc-with-voice-windows",
            "hands-free-computer",
            "voice-control-for-disabled-users",
        ],
    },
    {
        slug: "control-pc-with-voice-windows",
        label: "Control a Windows PC by voice",
        title: "Control your PC by voice, Windows 11 and 10 | Gesit",
        description:
            "Step by step ways to control a PC with your voice on Windows 11 and Windows 10, from the built-in tools to a free AI agent that handles whole tasks.",
        h1: "Control your PC by voice on Windows 11 and Windows 10",
        lead: "Which way is right depends on your version of Windows. Windows 11 has Voice access, Windows 10 has the older Speech Recognition, and Gesit runs on both.",
        demo: "say",
        sections: [
            {
                h2: "First, see which Windows you have",
                p: [
                    "Press the Windows key and R, type `winver` and press Enter. A small window names the version. On Windows 11 you want 22H2 or later.",
                ],
            },
            {
                h2: "On Windows 11",
                p: [
                    "Open Settings, Accessibility, Speech and turn on Voice access. Good first commands are open Edge, scroll down, click followed by a button's name, and show numbers.",
                    "To only write by voice, press the Windows key and H in any text field.",
                ],
            },
            {
                h2: "On Windows 10",
                p: [
                    "Search for Windows Speech Recognition in the Start menu and follow the setup. It understands a fixed set of commands and wants a quiet room. Dictation with the Windows key and H works here as well.",
                ],
            },
            {
                h2: "On both, with Gesit",
                p: [
                    "Use this when you would rather say the result. It needs an AI model that can read images, which the built-in tools do not.",
                ],
                steps: [
                    "Download the `.exe` from this site and open it. No administrator password is needed.",
                    "Choose More info and Run anyway if Windows does not recognise the maker.",
                    "Pick a speech engine under Voice and connect your model under Model.",
                    "Ask for something harmless first, such as opening the calculator.",
                ],
            },
            {
                h2: "If it does not react",
                p: [
                    "Look at the microphone first. In Settings under Privacy, desktop apps must be allowed to use it. Then see whether the right microphone is chosen in Gesit.",
                    "If Gesit hears you and nothing moves, the window may be running as administrator. Windows does not let a normal program control those.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the easiest way to control Windows 11 by voice?",
                a: "Voice access, because it is already installed.",
            },
            {
                q: "Can I control a Windows 10 PC with my voice for free?",
                a: "Yes, with Windows Speech Recognition or with Gesit. Gesit needs an AI model, which may cost money if it is hosted.",
            },
            {
                q: "Can I shut down the PC by voice?",
                a: "Voice tools can open the power menu. Gesit asks before it shuts anything down.",
            },
            {
                q: "Do I need a headset?",
                a: "No, though it makes recognition better in a loud room.",
            },
        ],
        sources: [voiceAccess],
        next: [
            "windows-voice-access-alternative",
            "google-assistant-for-pc",
            "jarvis-for-pc",
        ],
    },
    {
        slug: "use-computer-without-mouse",
        label: "Use a computer without a mouse",
        title: "How to use a computer without a mouse | Gesit",
        description:
            "How to use a computer without a mouse on Windows and Mac. The keys that matter, how to move the pointer from the keyboard, and when to use your voice.",
        h1: "How to use a computer without a mouse",
        lead: "You can do almost everything from the keyboard, including moving the pointer. Learn six keys for now, turn on Mouse Keys if you need to click, and use your voice for the long jobs.",
        demo: "ask",
        sections: [
            {
                h2: "The keys that get you through the day",
                p: ["These work in nearly every app."],
                table: {
                    head: ["To do this", "Windows", "Mac"],
                    rows: [
                        ["Switch apps", "Alt and Tab", "Command and Tab"],
                        [
                            "Find and open anything",
                            "Windows key, then type",
                            "Command and Space, then type",
                        ],
                        ["Move to the next field or button", "Tab", "Tab"],
                        [
                            "Press the button you are on",
                            "Space or Enter",
                            "Space",
                        ],
                        [
                            "Open the right-click menu",
                            "Shift and F10",
                            "Set a key under Pointer Control",
                        ],
                        ["Close the window", "Alt and F4", "Command and W"],
                    ],
                },
            },
            {
                h2: "Move the pointer with the keyboard",
                p: [
                    "On Windows, open Settings, Accessibility, Mouse and turn on Mouse keys. The number pad then moves the pointer, 5 clicks and the plus sign double-clicks. It needs a number pad, which many small laptops lack.",
                    "On a Mac, open System Settings, Accessibility, Pointer Control and turn on Mouse Keys. It works without a number pad. The keys around K move the pointer and I clicks. You cannot type while it is on.",
                ],
            },
            {
                h2: "Use your voice when there are many steps",
                p: [
                    "Keys are fine for one or two steps. Finding a file, opening it and copying a number into another window can take fifty presses of Tab. Windows 11 has Voice access and the Mac has Voice Control, both free, for clicking by command.",
                    "With Gesit you say the result and it works out the steps. It moves the system pointer itself, so no mouse has to be plugged in.",
                ],
            },
            {
                h2: "If the touchpad just died",
                p: ["Check these before you order a mouse."],
                steps: [
                    "Press the key with a touchpad symbol in the F row, alone or with Fn.",
                    "Press Windows and I, go to Bluetooth & devices, then Touchpad, and turn it on with Space.",
                    "Restart the laptop.",
                    "Run Windows Update, since Microsoft names an old driver as a common cause.",
                ],
            },
        ],
        faq: [
            {
                q: "How do I right-click without a mouse?",
                a: "On Windows press Shift and F10, or the menu key if your keyboard has one. On a Mac, turn on Alternate pointer actions under Accessibility, Pointer Control, and give a key to the right click.",
            },
            {
                q: "How do I scroll without a mouse?",
                a: "Page Up, Page Down and the arrow keys. Space scrolls down in most browsers.",
            },
            {
                q: "Can I use a computer with neither mouse nor keyboard?",
                a: "Yes, once voice control is set up. Voice access and Voice Control are made for that and are the safer choice if you depend on it.",
            },
            {
                q: "Can I use my phone as a mouse?",
                a: "There are apps for it. Pick a known maker, because such an app can control your computer.",
            },
        ],
        sources: [
            {
                name: "Microsoft, Use Mouse keys",
                url: "https://support.microsoft.com/en-us/accessibility/windows/use-mouse-keys-to-move-the-mouse-pointer",
            },
            {
                name: "Apple, Use your keyboard like a mouse",
                url: "https://support.apple.com/guide/mac-help/use-your-keyboard-like-a-mouse-mh27469/mac",
            },
            {
                name: "Microsoft, Fix touchpad problems",
                url: "https://support.microsoft.com/en-us/windows/hardware/input-devices/fix-touchpad-problems-in-windows",
            },
        ],
        next: [
            "hands-free-computer",
            "voice-control-on-mac",
            "windows-voice-access-alternative",
        ],
    },
    {
        slug: "can-chatgpt-control-my-computer",
        label: "Can ChatGPT control my computer?",
        title: "Can ChatGPT control my computer? Yes, with limits | Gesit",
        description:
            "ChatGPT can control your computer through Computer Use in its desktop app for Mac and Windows. How to turn it on, what it cannot do, and an open option.",
        h1: "Can ChatGPT control my computer?",
        lead: "Yes. The ChatGPT desktop app has a feature called Computer Use that sees your screen, clicks and types on macOS and Windows. The website in your browser cannot do that.",
        demo: "ask",
        sections: [
            {
                h2: "How to turn it on",
                p: [
                    "OpenAI offers it in supported regions. These steps are from its documentation in December 2026.",
                ],
                steps: [
                    "Install the ChatGPT desktop app from `chatgpt.com/download`.",
                    "Open a chat and pick a thinking effort above Instant.",
                    "Go to Settings, Computer use, and turn on Any App under Control.",
                    "On a Mac, allow Screen Recording and Accessibility.",
                    "Mention `@Computer` in your request and say which app to use.",
                ],
            },
            {
                h2: "Mac and Windows are not the same",
                p: [
                    "The difference matters if you want to keep working meanwhile.",
                ],
                table: {
                    head: ["", "Mac", "Windows"],
                    rows: [
                        ["Computer Use", "Yes", "Yes"],
                        [
                            "Works in the background",
                            "Yes",
                            "No, it takes over the pointer",
                        ],
                        [
                            "Skydive, the fast voice version",
                            "Rolling out to some paid plans",
                            "Announced for later",
                        ],
                    ],
                },
            },
            {
                h2: "What it can reach",
                p: [
                    "ChatGPT asks before it uses an app, and you can keep a list of apps that are always allowed. System permissions are separate from those approvals. In a company workspace an administrator can limit both.",
                    "It sees what is on the screen in the apps you allow. Close anything private before you start a task.",
                ],
            },
            {
                h2: "If you want another model, Linux or open code",
                p: [
                    "Gesit does the same kind of job with the AI you choose. That can be Codex signed in with your OpenAI account, another maker's agent or a model on your own machine. You speak, and it clicks and types.",
                    "It is an early version and OpenAI's feature is further along. Choose Gesit when the choice of model, Linux or readable source code matters more to you.",
                ],
            },
        ],
        faq: [
            {
                q: "Can ChatGPT access the files on my computer?",
                a: "Only what you give it or allow. In the desktop app, reading and changing files follows the approval settings of the task.",
            },
            {
                q: "Can it control my computer by voice?",
                a: "Skydive does that in the Mac app for the plans that have it. Gesit takes spoken requests on Windows, Mac and Linux.",
            },
            {
                q: "Is it safe?",
                a: "Treat it like a helper at your desk. Give it small jobs, read what it asks and keep banking out of sight.",
            },
            {
                q: "Is Gesit related to OpenAI?",
                a: "No. Gesit is independent. ChatGPT, Codex and Skydive are products of OpenAI.",
            },
        ],
        sources: [
            {
                name: "OpenAI, Computer Use",
                url: "https://learn.chatgpt.com/docs/computer-use",
            },
            ...skydive.slice(0, 1),
        ],
        next: [
            "skydive-alternative",
            "can-claude-control-my-computer",
            "are-ai-agents-safe",
        ],
    },
    {
        slug: "can-claude-control-my-computer",
        label: "Can Claude control my computer?",
        title: "Can Claude control my computer? Plans and setup | Gesit",
        description:
            "Claude can control your computer on paid plans, in its desktop app for Mac and Windows. Which plans, how to enable it, what is blocked, and Linux options.",
        h1: "Can Claude control my computer?",
        lead: "Yes, on a paid plan. Claude can click, type and open apps through computer use in the Claude Desktop app for macOS and Windows. It asks before it touches each app.",
        demo: "say",
        sections: [
            {
                h2: "Where it works",
                p: ["From Anthropic's help pages, checked in December 2026."],
                table: {
                    head: ["Where", "Computer use"],
                    rows: [
                        [
                            "Claude Desktop, Mac and Windows",
                            "Pro, Max and Ultra",
                        ],
                        [
                            "Claude Code in the terminal",
                            "Mac only, macOS 14 or later",
                        ],
                        ["Team and Enterprise", "Beta, an owner turns it on"],
                        ["Free plan", "Not listed"],
                    ],
                },
            },
            {
                h2: "Turn it on",
                p: [
                    "Look first, because on some paid accounts it is already on.",
                ],
                steps: [
                    "Open Claude Desktop and go to Settings, Capabilities.",
                    "Turn on Enable computer use.",
                    "On a Mac, allow Accessibility and Screen Recording.",
                    "Give it a task and approve the app it asks for.",
                    "Press Stop whenever you want it to end.",
                ],
            },
            {
                h2: "What it will not do",
                p: [
                    "Claude tries a connector or the browser first and uses the screen last, since the screen is the slowest way. Through computer use it can look at browsers but not click in them, and it can click in terminals but not type.",
                    "Anthropic also advises against using it for banking, health and legal matters. The help page says plainly that the safeguards are not perfect.",
                ],
            },
            {
                h2: "Claude with Gesit, on Linux too",
                p: [
                    "Gesit can use the Claude Code you are signed in to as its brain. You talk, Claude decides and Gesit does the clicking, with its own question before risky steps. This is the pair we have used most, on Linux. You can also add Gesit to Claude Code and ask from there.",
                    "It counts against your own Claude plan. Anthropic's own feature is more mature on a Mac or a Windows PC, so start there if you have one of those.",
                ],
            },
        ],
        faq: [
            {
                q: "Can Claude control my computer on the free plan?",
                a: "The help page names only paid plans. Gesit is free, but it needs a model, and that can be one that runs on your own computer.",
            },
            {
                q: "Can I keep working while Claude does?",
                a: "On macOS 15 or later it works in background windows. Otherwise it needs the screen for itself.",
            },
            {
                q: "Does it take screenshots?",
                a: "Yes, that is how it sees. They are saved with the chat and can contain anything that was visible.",
            },
            {
                q: "Is Gesit made by Anthropic?",
                a: "No. Gesit is independent. Claude and Claude Code are products of Anthropic.",
            },
        ],
        sources: [
            {
                name: "Anthropic, Let Claude use your computer",
                url: "https://support.claude.com/en/articles/14128542-let-claude-use-your-computer-in-cowork",
            },
            {
                name: "Anthropic, Computer use from the CLI",
                url: "https://code.claude.com/docs/en/computer-use",
            },
        ],
        next: [
            "can-chatgpt-control-my-computer",
            "are-ai-agents-safe",
            "bring-your-own-model-desktop-agent",
        ],
    },
    {
        slug: "what-replaced-cortana",
        label: "What replaced Cortana",
        title: "What replaced Cortana in Windows, and what to use | Gesit",
        description:
            "Microsoft retired Cortana in Windows in 2023. Copilot answers questions and Voice access controls the PC. What each does, and what to use to get jobs done.",
        h1: "What replaced Cortana in Windows?",
        lead: "Two things did. Microsoft points to Copilot for questions and to Voice access for controlling the PC. Neither is a full copy of Cortana, so pick by what you used it for.",
        demo: "say",
        sections: [
            {
                h2: "What happened to it",
                p: [
                    "The Cortana app in Windows was retired in the spring of 2023. The versions in Teams mobile, Outlook mobile and Microsoft 365 mobile followed that autumn. The last pieces in Outlook mobile ended in June 2024.",
                    "Programs that promise to bring Cortana back cannot restore the service behind it. Leave those alone.",
                ],
            },
            {
                h2: "Pick by what you miss",
                p: [
                    "The old assistant did a bit of everything. Its heirs each do one part.",
                ],
                table: {
                    head: ["You used Cortana to", "Use now"],
                    rows: [
                        ["Ask questions", "Copilot"],
                        [
                            "Wake the PC with a phrase",
                            "Hey Copilot in Windows 11",
                        ],
                        [
                            "Open apps and click by voice",
                            "Voice access in Windows 11",
                        ],
                        ["Dictate", "Windows and H"],
                        ["Have a job done in an app", "Gesit"],
                    ],
                },
            },
            {
                h2: "Turn on Hey Copilot",
                p: [
                    "It is off by default. Open the Copilot app, go to its settings and turn on the option to listen for Hey Copilot. The phrase is recognized in English, the app has to be running and the PC has to be unlocked.",
                ],
            },
            {
                h2: "An assistant with your own wake word",
                p: [
                    "Gesit works on Windows 10 as well, where Voice access is missing.",
                ],
                steps: [
                    "Download the `.exe` and open it.",
                    "Choose Parakeet or Qwen3-ASR under Voice.",
                    "Connect an AI model that can read images under Model.",
                    "Set a wake word. Cortana works, if you miss the name.",
                    "Ask for something small, such as opening the calculator.",
                ],
            },
        ],
        faq: [
            {
                q: "Can I still install Cortana?",
                a: "No. Microsoft ended it and the service behind it is gone.",
            },
            {
                q: "Is Copilot the new Cortana?",
                a: "For questions, yes. For controlling the PC by voice, Microsoft points to Voice access.",
            },
            {
                q: "What works on Windows 10?",
                a: "Windows Speech Recognition is built in, and Gesit runs there too. Voice access needs Windows 11.",
            },
            {
                q: "How tested is Gesit on Windows?",
                a: "The installer has been started on test machines. Nobody has reported daily use yet, so treat it as early.",
            },
        ],
        sources: [
            {
                name: "Microsoft, End of support for Cortana",
                url: "https://support.microsoft.com/en-us/cortana/end-of-support-for-cortana",
            },
            {
                name: "Microsoft, Hey Copilot wake word",
                url: "https://support.microsoft.com/en-us/microsoft-copilot/copilot-wake-word-hey-copilot",
            },
            voiceAccess,
        ],
        next: [
            "windows-voice-access-alternative",
            "google-assistant-for-pc",
            "jarvis-for-pc",
        ],
    },
    {
        slug: "ai-that-can-see-your-screen",
        label: "AI that can see your screen",
        title: "AI that can see your screen and help, or act | Gesit",
        description:
            "Want an AI that can see your screen and help? The difference between looking and acting, what gets sent where, and free ways to start on any computer.",
        h1: "An AI that can see your screen, and do something about it",
        lead: "Some assistants look at your screen and tell you what to press. Others press it. Decide which one you want, because the second needs more trust.",
        demo: "local",
        sections: [
            {
                h2: "Looking or acting",
                p: ["Both start with a picture of your screen."],
                table: {
                    head: ["Kind", "What you get", "Good for"],
                    rows: [
                        [
                            "A screenshot in a chat",
                            "An answer about that picture",
                            "One error message",
                        ],
                        [
                            "Screen sharing with an assistant",
                            "Spoken or written guidance",
                            "Learning a new app",
                        ],
                        [
                            "A desktop agent",
                            "The steps carried out",
                            "Jobs you already understand",
                        ],
                    ],
                },
            },
            {
                h2: "The free way that works everywhere",
                p: [
                    "Take a screenshot and paste it into a chat assistant that reads images. Windows, Shift and S does it on Windows. Command, Shift, Control and 4 does it on a Mac. Select only the part that matters and nothing else leaves your computer.",
                    "For a single question this beats every special app.",
                ],
            },
            {
                h2: "When it should act",
                p: [
                    "Gesit keeps the newest picture of the screen ready and sends it with your request to the model you chose. The model answers with clicks and keys, Gesit carries them out and then looks again. You can also just ask what is on the screen.",
                    "Before it deletes, sends or pays, it stops and asks you.",
                ],
            },
            {
                h2: "What to hide first",
                p: [
                    "A picture of your screen holds everything on it, including the message that pops up in the corner. Close private windows and silence notifications.",
                    "If the picture must never leave the computer, connect a local model that reads images. Gesit stores no pictures of your screen, but a model provider has rules of its own.",
                ],
            },
        ],
        faq: [
            {
                q: "Is there a free AI that can see my screen?",
                a: "Yes. Gesit is free and open source and works with a local model at no cost per request.",
            },
            {
                q: "Does it watch all the time?",
                a: "Gesit keeps the newest frame in memory while it runs and sends pictures only for something you asked for, including watching a part of the screen. When the screen locks it stops.",
            },
            {
                q: "Can it talk to me about what it sees?",
                a: "Gesit answers in text. It does not speak yet.",
            },
            {
                q: "Can I use it in an exam or a hidden way?",
                a: "It is not made for that. Its windows are visible to anyone who sees your screen.",
            },
        ],
        next: [
            "private-voice-assistant",
            "ai-agent-that-controls-your-desktop",
            "are-ai-agents-safe",
            "ai-agent-in-your-own-browser",
        ],
    },
    {
        slug: "organize-files-with-ai",
        label: "Organize files with AI",
        title: "How to organize files with AI without losing any | Gesit",
        description:
            "Can AI organize your files? Yes, if you set the rules and keep a copy. A safe way to sort a messy Downloads folder by voice, and when a script is better.",
        h1: "How to organize files with AI, without losing any",
        lead: "AI is good at deciding what a file is and where it belongs. It is bad at knowing what you will look for next year. Give it your rules, and let it work on a copy first.",
        demo: "say",
        sections: [
            {
                h2: "Decide the folders yourself",
                p: [
                    "Ask an AI to tidy up without rules and you get twenty folders with clever names. Pick five or fewer that match how you search, such as Invoices, Photos, Work, Installers and Later.",
                    "Write down one naming rule as well. A date first, then who it is from, is enough for most paperwork.",
                ],
            },
            {
                h2: "Match the tool to the pile",
                p: [
                    "An agent that uses the screen is not the answer to everything.",
                ],
                table: {
                    head: ["The job", "Best tool"],
                    rows: [
                        ["Sort by type or date", "File Explorer or Finder"],
                        [
                            "Replace a word in many names",
                            "PowerRename, or Rename in Finder",
                        ],
                        ["A dozen files that need reading", "Gesit"],
                        [
                            "Thousands of files",
                            "A script, or a coding agent in that folder",
                        ],
                    ],
                },
            },
            {
                h2: "A safe first run",
                p: ["This takes ten minutes and can be undone."],
                steps: [
                    "Copy the messy folder and work on the copy.",
                    "Create your five folders.",
                    "Ask for one kind at a time, for example move every invoice from March into Invoices.",
                    "Check the result before you ask for the next kind.",
                    "Delete nothing until a week has passed.",
                ],
            },
            {
                h2: "How Gesit goes about it",
                p: [
                    "Gesit finds files in your home folder by name and reads text files when a request needs it. Moving and renaming happens on the screen, the way you would do it, and deleting waits for your yes.",
                    "What it reads goes to the model you chose. Keep contracts and medical files out of it, or use a local model. Hidden folders and files that hold passwords are never read.",
                ],
            },
        ],
        faq: [
            {
                q: "Can ChatGPT or Claude organize files on my computer?",
                a: "Their desktop apps can work with files you allow on some plans. In the browser they only see what you upload.",
            },
            {
                q: "Can AI rename files by what is in them?",
                a: "Yes, for a handful. Ask for the pattern you want and check the first three.",
            },
            {
                q: "Will it delete duplicates?",
                a: "Use a duplicate finder for that. It compares the content exactly, while an AI guesses from the name.",
            },
            {
                q: "Does it work on a Mac?",
                a: "Gesit has a build for Apple Silicon that has only been started on a test machine. Be careful with it there.",
            },
        ],
        sources: [
            {
                name: "Microsoft, PowerRename",
                url: "https://learn.microsoft.com/en-us/windows/powertoys/powerrename",
            },
            {
                name: "Apple, Rename files on Mac",
                url: "https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-on-mac-mchlp1144/mac",
            },
        ],
        next: [
            "ai-assistant-for-laptop",
            "local-ai-on-pc",
            "are-ai-agents-safe",
        ],
    },
    {
        slug: "are-ai-agents-safe",
        label: "Are AI agents safe?",
        title: "Are AI agents safe to use on your computer? | Gesit",
        description:
            "Are AI agents safe? What can go wrong when an AI controls your computer, what prompt injection is, and seven habits that keep the damage small.",
        h1: "Are AI agents safe to use on your own computer?",
        lead: "Safe enough for small jobs you watch, and not yet for jobs you would not hand to a stranger. The risk is in what the agent may do, so start by limiting that.",
        demo: "ask",
        sections: [
            {
                h2: "What can go wrong",
                p: [
                    "There are four different problems, and each needs its own answer.",
                ],
                table: {
                    head: ["Problem", "Example", "What helps"],
                    rows: [
                        [
                            "It misunderstands",
                            "Renames the wrong file",
                            "Small requests, a copy",
                        ],
                        [
                            "It is tricked",
                            "A web page gives it orders",
                            "Approval before each risky step",
                        ],
                        [
                            "It shows too much",
                            "A private chat in the picture",
                            "Close windows, local model",
                        ],
                        [
                            "It is a fake",
                            "A download that steals",
                            "The maker's own site",
                        ],
                    ],
                },
            },
            {
                h2: "Prompt injection in plain words",
                p: [
                    "An AI reads the screen, and it can take words on the screen for orders. Somebody can hide a line in a web page or an email that says to send your files somewhere. OWASP lists this as the first risk for apps built on language models and says it is unclear whether any method prevents it completely.",
                    "So do not ask whether an agent is immune. Ask what it can still do once it has been fooled.",
                ],
            },
            {
                h2: "Seven habits",
                p: ["They apply to any agent, ours included."],
                steps: [
                    "Keep the question before risky steps turned on.",
                    "Read the question before you allow it.",
                    "Watch the screen during a new kind of job.",
                    "Log out of your bank first.",
                    "Never tell it a password.",
                    "Keep a backup that the agent cannot reach.",
                    "Know the stop button before you start.",
                ],
            },
            {
                h2: "What Gesit does, and what it cannot promise",
                p: [
                    "Gesit asks before it sends, pays, deletes, installs, runs a command or changes a setting. No answer within a minute means no. It also checks commands by itself when the model did not mark them, and it stops when the screen locks.",
                    "That is a second lock and no wall. A command that is hidden well enough can get past it. The code is open, so you can read exactly what it checks.",
                ],
            },
        ],
        faq: [
            {
                q: "Is it safe to let AI control my computer?",
                a: "For small tasks that you watch and can undo, yes. Keep money, health and passwords out of it.",
            },
            {
                q: "Can an AI agent install a virus?",
                a: "It could be talked into running something harmful. That is why installing and running commands should always need your approval.",
            },
            {
                q: "Is a local model safer?",
                a: "It is more private, because nothing is sent out. It can still be tricked or make mistakes, and small models make more of them.",
            },
            {
                q: "Should I use a separate computer?",
                a: "For experiments that is a good idea. A second user account or a virtual machine helps too.",
            },
        ],
        sources: [
            {
                name: "OWASP, Prompt Injection",
                url: "https://genai.owasp.org/llmrisk/llm01-prompt-injection/",
            },
        ],
        next: [
            "private-voice-assistant",
            "ai-agent-that-controls-your-desktop",
            "local-ai-on-pc",
        ],
    },
    {
        slug: "voice-control-on-mac",
        label: "Voice Control on a Mac",
        title: "How to use Voice Control on a Mac, with commands | Gesit",
        description:
            "How to turn on Voice Control on a Mac, the commands worth learning first, what to do when it does not work, and when an AI agent saves you the steps.",
        h1: "How to use Voice Control on a Mac",
        lead: "Voice Control is built into macOS and free. You can click, scroll, dictate and edit by voice with it. Learn five commands today and look up the rest by asking for them.",
        demo: "say",
        sections: [
            {
                h2: "Turn it on",
                p: ["It is a different feature from Siri and from Dictation."],
                steps: [
                    "Open System Settings and choose Accessibility.",
                    "Choose Voice Control and turn it on.",
                    "Let the Mac download what it needs for your language.",
                    "Choose Open Tutorial on the same page for a short practice.",
                    "Say stop listening to pause it and start listening to go on.",
                ],
            },
            {
                h2: "Commands to learn first",
                p: [
                    "Pause for half a second between two commands. Apple recommends that too.",
                ],
                table: {
                    head: ["Say", "What happens"],
                    rows: [
                        ["Open Mail", "Starts an app"],
                        ["Click Done", "Presses a button by its name"],
                        [
                            "Show numbers",
                            "Puts a number on everything you can click",
                        ],
                        ["Show grid", "Lets you reach any spot on the screen"],
                        ["Command mode", "Stops your words from being typed"],
                        ["Show commands", "Lists what you can say right now"],
                    ],
                },
            },
            {
                h2: "If it does not listen",
                p: [
                    "Check the microphone on the Voice Control page and in Sound. If it types your commands as text, say command mode. If it hears the film you are playing, wear headphones.",
                    "Your language matters as well. Apple lists about twenty, with several kinds of English, Spanish, Chinese, French and German among them.",
                ],
            },
            {
                h2: "When you want to skip the steps",
                p: [
                    "Voice Control does exactly what you say, one step at a time. That makes it dependable. A job with fifteen steps needs fifteen commands.",
                    "Gesit takes the whole request and finds the steps, using an AI model you choose. On a Mac it needs Apple Silicon, and so far it has only been started on a test machine. Keep Voice Control as your main tool if you rely on voice.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the difference between Voice Control and Siri?",
                a: "Siri answers and handles set tasks. Voice Control operates whatever is on the screen.",
            },
            {
                q: "Can I use Dictation at the same time?",
                a: "Voice Control has its own dictation mode and takes over while it is on.",
            },
            {
                q: "How do I turn Voice Control off?",
                a: "Use the same switch in Accessibility. Saying stop listening only pauses it.",
            },
            {
                q: "Can I make my own commands?",
                a: "Yes, under Commands on the Voice Control page.",
            },
        ],
        sources: [
            {
                name: "Apple, Use Voice Control commands",
                url: "https://support.apple.com/guide/mac-help/use-voice-control-commands-mh40719/mac",
            },
            {
                name: "Apple, macOS Feature Availability",
                url: "https://www.apple.com/macos/feature-availability/",
            },
        ],
        next: [
            "jarvis-for-mac",
            "use-computer-without-mouse",
            "control-computer-with-voice",
        ],
    },
    {
        slug: "voice-control-for-disabled-users",
        label: "Voice control for disabled users",
        title: "Voice control software for people with disabilities | Gesit",
        description:
            "Voice control software for people with disabilities, compared by need. Free tools for Windows and Mac, Talon, and where an AI agent can and cannot help.",
        h1: "Voice control software for people with disabilities",
        lead: "Start with what your computer already has. It is free, made for this and works in nearly every app. Add other tools for the parts that stay tiring.",
        demo: "ask",
        sections: [
            {
                h2: "Compare by what you need",
                p: [
                    "All of these work without touching the keyboard once they are set up.",
                ],
                table: {
                    head: ["Tool", "Runs on", "Strong at"],
                    rows: [
                        [
                            "Voice access",
                            "Windows 11",
                            "Clicking, dictation, works offline",
                        ],
                        [
                            "Voice Control",
                            "Mac",
                            "Clicking, grids, editing text",
                        ],
                        [
                            "Talon",
                            "Mac, Windows, some Linux",
                            "Custom commands, coding, eye tracking",
                        ],
                        [
                            "Gesit",
                            "Windows, Mac, Linux",
                            "Whole requests in normal sentences",
                        ],
                    ],
                },
            },
            {
                h2: "What to look for",
                p: [
                    "A tool you depend on has to do the same thing every time. It should work at the login screen or have a plan for it, keep going without internet and let you undo a misheard word quickly.",
                    "Test with your own voice on a tired day. A tool that only works when you speak clearly and loudly will fail when you need it most.",
                ],
            },
            {
                h2: "Where an AI agent can help",
                p: [
                    "Commands cost energy too. Opening a folder, finding a file and attaching it to an email may take twenty of them. With Gesit you say that as one sentence and answer its questions with a spoken yes or no. You can choose the AI model behind it, including one on your own computer.",
                ],
            },
            {
                h2: "Where Gesit falls short today",
                p: [
                    "Nobody who relies on assistive technology has tested Gesit yet. It needs a person to set it up, it stops at the lock screen, it does not read the screen aloud and it can misunderstand. It also needs fairly clear speech, as the speech engines were not trained for every voice.",
                    "Please do not make it your only way to use a computer. If you try it next to your main tool, tell us what got in your way through Send feedback at the bottom of this page.",
                ],
            },
        ],
        faq: [
            {
                q: "What is the best free voice control for a disabled person?",
                a: "On Windows 11 start with Voice access, on a Mac with Voice Control. Both are included.",
            },
            {
                q: "Does voice control work for unclear speech?",
                a: "It varies a lot between engines. Try several with your own sentences before you decide or pay.",
            },
            {
                q: "Is there something for people who are blind?",
                a: "You need a screen reader for that. Narrator and VoiceOver are built in, and NVDA is free for Windows.",
            },
            {
                q: "Can somebody else set it up for me?",
                a: "Yes, and it is a good idea. Let them choose the microphone, the model and a wake word together with you.",
            },
        ],
        sources: [
            voiceAccess,
            {
                name: "Apple, Use Voice Control commands",
                url: "https://support.apple.com/guide/mac-help/use-voice-control-commands-mh40719/mac",
            },
            { name: "Talon", url: "https://talonvoice.com/" },
            {
                name: "NV Access, About NVDA",
                url: "https://www.nvaccess.org/about-nvda/",
            },
        ],
        next: [
            "hands-free-computer",
            "windows-voice-access-alternative",
            "voice-control-on-mac",
        ],
    },
    {
        slug: "ollama-computer-use",
        label: "Computer use with Ollama",
        title: "Computer use with Ollama, a local desktop agent | Gesit",
        description:
            "Can an Ollama model control your computer? Yes, with a vision model and an agent that clicks. How to connect Ollama to Gesit and what to expect from it.",
        h1: "Computer use with Ollama, on your own machine",
        lead: "Ollama runs the model, and it has no hands. Add an agent that takes the pictures and does the clicking, pick a model that reads images, and the screen never leaves your computer.",
        demo: "local",
        sections: [
            {
                h2: "The three parts",
                p: ["If one is missing, nothing moves."],
                table: {
                    head: ["Part", "Job", "Example"],
                    rows: [
                        ["Model server", "Loads and runs the model", "Ollama"],
                        [
                            "Vision model",
                            "Reads the picture, decides",
                            "One tagged vision on ollama.com",
                        ],
                        [
                            "Agent",
                            "Takes the picture, clicks, asks you",
                            "Gesit",
                        ],
                    ],
                },
            },
            {
                h2: "Connect them",
                p: [
                    "Gesit talks to any server that is compatible with the OpenAI API, and Ollama is one.",
                ],
                steps: [
                    "Install Ollama and run a vision model, for example `ollama run gemma4`.",
                    "Open the settings in Gesit and go to Model.",
                    "Add a provider with the address `http://127.0.0.1:11434/v1`. A local server needs no key.",
                    "Enter the exact name of the model.",
                    "Ask it to open the calculator and watch.",
                ],
            },
            {
                h2: "Choose a model that can point",
                p: [
                    "Describing a picture and hitting a small button in it are different skills. Test a model with one click on a large button before you give it a real job. If it keeps missing, a larger model helps more than a better prompt.",
                    "Models marked cloud on ollama.com run on Ollama's servers. They are fine to use, but the screen then leaves your machine.",
                ],
            },
            {
                h2: "What to expect",
                p: [
                    "Each step needs the model to read a fresh picture. On a computer without a strong graphics card that can take many seconds. Short requests with two or three steps are the place to start.",
                    "We have tested this kind of connection against a stand-in server and not with Ollama itself yet. If something does not fit, open an issue on GitHub and name the model.",
                ],
            },
        ],
        faq: [
            {
                q: "Which Ollama model is best for computer use?",
                a: "We have not measured them, so we will not name one. Take the largest vision model that fits in your graphics memory and test it.",
            },
            {
                q: "Does it work without internet?",
                a: "Yes, after the downloads. Speech to text runs on your computer as well.",
            },
            {
                q: "Can I use LM Studio or llama.cpp instead?",
                a: "Yes. Both offer the same kind of address.",
            },
            {
                q: "Can a text-only model do it?",
                a: "No. Gesit works from what it sees on the screen.",
            },
        ],
        sources: [
            {
                name: "Ollama, Vision",
                url: "https://docs.ollama.com/capabilities/vision",
            },
            { name: "Ollama, Windows", url: "https://docs.ollama.com/windows" },
        ],
        next: [
            "local-ai-on-pc",
            "bring-your-own-model-desktop-agent",
            "open-source-computer-use-agent",
        ],
    },
    {
        slug: "lightweight-ai-agent-for-pc",
        label: "Lightweight AI agent",
        title: "Lightweight AI agent for your PC, in one program | Gesit",
        description:
            "Looking for a lightweight AI agent for your PC? How Gesit waits for the screen without checking it all the time, and which parts still need real power.",
        h1: "A lightweight AI agent that rests when nothing happens",
        lead: "An agent that runs all day should have nothing to do most of the day. Gesit is one program written in Rust, and it waits for your screen to change before it looks.",
        demo: "local",
        sections: [
            {
                h2: "It waits for the screen",
                p: [
                    "The simple way to watch a screen is to take a picture every moment and compare it with the last one. That keeps a computer busy even when nothing moves.",
                    "On Linux the system hands Gesit a picture only when something on the screen has changed. While the screen is still, no pictures arrive at all. There is also a limit on how many it takes per second, so a busy screen cannot flood it.",
                ],
                table: {
                    head: ["What is happening", "What Gesit does"],
                    rows: [
                        ["The screen is still", "Receives no pictures"],
                        [
                            "A video plays and you asked for nothing",
                            "Compares no pictures",
                        ],
                        [
                            "It just clicked something",
                            "Carries on when the screen comes to rest",
                        ],
                        [
                            "It watches one part for you",
                            "Looks when that part changes",
                        ],
                    ],
                },
            },
            {
                h2: "No fixed pause after a click",
                p: [
                    "Many scripts click and then sleep for a set time, long enough for the slowest app. Gesit knows when the screen has come to rest and goes on at that moment. A quick app is not held up by a pause meant for a slow one.",
                    "On a screen that never rests, such as one with a video on it, it takes a picture right away.",
                ],
            },
            {
                h2: "Where the work really goes",
                p: [
                    "Two jobs need power, and you choose how to do both.",
                    "Turning your voice into text happens on your computer, while you speak. Parakeet is the light choice and knows only English. Qwen3-ASR knows more languages and asks for more memory, above all in its larger size. Deciding what to click is the job of the AI model. A hosted model does that on its maker's computers. A local model does it on yours, and then the model will be by far the heaviest thing running.",
                ],
            },
            {
                h2: "Keep it light on an older PC",
                p: ["These are worth setting once at the start."],
                steps: [
                    "Connect a hosted AI model, or the AI app you already have.",
                    "Keep the speech engine it starts with if you speak English, and name your languages if you pick another.",
                    "Set a wake word, so talk in the room does not become a request.",
                    "Turn listening off when you don't need it. You can still type.",
                ],
            },
            {
                h2: "What we can't tell you yet",
                p: [
                    "The way Gesit waits for the screen is new and has not been tried in daily use yet. On Windows and Mac, Gesit has to look at the screen itself while something is going on, and nobody has used it there by hand yet.",
                    "We also don't print figures for processor and memory here, because they depend on your speech model, your screen and your computer. Open your task manager next to it and see for yourself.",
                ],
            },
        ],
        faq: [
            {
                q: "Can I run an AI agent on a PC without a graphics card?",
                a: "Yes, with a hosted AI model. Speech to text runs on an ordinary processor. A local model that reads the screen at a comfortable speed usually wants a graphics card.",
            },
            {
                q: "Does it slow down a video?",
                a: "While you ask for nothing and a video plays, Gesit compares no pictures. When it works on something it does have to look, and it keeps to a limit of pictures per second.",
            },
            {
                q: "Does it answer faster because it is light?",
                a: "Only a part of the wait is Gesit. Most of it is the AI model thinking, so a quick model matters more.",
            },
            {
                q: "Does it keep running when I close the window?",
                a: "Yes, it stays in the background so it can hear you. You can switch that off in the settings, and then closing the window quits it.",
            },
        ],
        next: [
            "use-your-computer-from-your-ai-app",
            "open-source-computer-use-agent",
            "bring-your-own-model-desktop-agent",
        ],
    },
];
