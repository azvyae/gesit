/** The short film for a timeline, 4:3: every cut and every line of the narrator starts on a beat of the music. */
import type { CSSProperties, ReactNode } from "react";
import {
    AbsoluteFill,
    Audio,
    interpolate,
    Sequence,
    staticFile,
    useCurrentFrame,
} from "remotion";
import { icons } from "../../src/icons";
import { blend, blink, calm, type Pose } from "./director";
import {
    clamp,
    fonts,
    Hand,
    heavy,
    held,
    ink,
    land,
    line,
    Mark,
    Pill,
    pressed,
    sky,
    Win,
} from "./film";
import { Host, type Look } from "./host";
import { duck, type Part } from "./mix";
import { fps } from "./script";
import { loudness, mouthAt } from "./voice";

/** "Mountain Time" runs at 129.16 beats a minute, starts on a beat and gets its drums on beat 16. */
const beat = (60 / 129.16) * fps;
const on = (n: number) => Math.round(n * beat);
export const quickLength = on(92);

/** The beat each line starts on, and where it is in `voice-x.mp3`, in seconds. */
const lines: readonly (readonly [at: number, from: number, to: number])[] = [
    [0.25, 0, 6.2], // Your AI tells you what to click. Open this, copy that, paste it there. Ugh, why is the clicking still yours?
    [16, 6.33, 7.8], // There is an easier way.
    [20, 8.13, 10.66], // Meet Gesit! Hands for your AI!
    [26, 11.02, 12.8], // Ask your AI app to fill in that form.
    [31, 12.91, 14.04], // Boom! Done!
    [34, 14.28, 15.385], // Fill in forms.
    [37, 15.4, 16.46], // Tidy your files.
    [40, 16.467, 17.4], // Rename photos.
    [43, 17.5, 18.44], // Work in your browser.
    [46, 18.55, 19.48], // Take meeting notes.
    [49, 19.58, 20.63], // Even say it out loud.
    [52, 21.03, 22.78], // Is it risky? It asks you first.
    [56, 23.1, 25.3], // And it works with the AI you already have.
    [62, 25.65, 26.31], // Claude Code.
    [64, 26.43, 26.99], // Codex.
    [66, 27.07, 27.64], // OpenCode.
    [68, 27.69, 28.4], // Antigravity.
    [70, 28.59, 29.33], // T3 Code.
    [72, 29.5, 31.05], // Anything that speaks MCP.
    [76, 31.45, 32.87], // Windows, Mac, and Linux.
    [80, 33.09, 34.31], // Free and open source.
    [84, 34.55, 36.03], // Visit this link for information.
];
/** The second of the recording that is heard in this frame, if she speaks. */
const heardAt = (frame: number) => {
    for (const [at, from, to] of lines) {
        const second = from + (frame - on(at)) / fps;
        if (second >= from && second < to) return second;
    }
    return null;
};

/** The song is loud once its drums are in, so it steps back further there. */
const level = (frame: number) =>
    frame < on(15.5)
        ? duck(frame, (f) => heardAt(f) !== null, 0.16, 0.2)
        : duck(frame, (f) => heardAt(f) !== null, 0.075, 0.125);

const blue = "#2b3a8f";
const coral = "#ff6f5e";

/** A word that hits on its beat and stays. */
const Hit = ({
    at,
    children,
    size,
    style,
}: {
    at: number;
    children: ReactNode;
    size: number;
    style?: CSSProperties;
}) => {
    const frame = useCurrentFrame();
    if (frame < on(at)) return null;
    return (
        <div
            style={{
                ...heavy,
                fontSize: size,
                transform: `scale(${interpolate(frame - on(at), [0, 2, 5], [1.35, 0.97, 1], clamp)})`,
                transformOrigin: "0 50%",
                ...style,
            }}
        >
            {children}
        </div>
    );
};

const Full = ({
    children,
    fill,
    color = line,
}: {
    children?: ReactNode;
    fill: string;
    color?: string;
}) => (
    <AbsoluteFill style={{ background: fill, color, padding: 80 }}>
        {children}
    </AbsoluteFill>
);

/** What the AI says to do, as she says it, and then every window that comes with it on the beats before the drums. */
const told: readonly (readonly [step: string, frame: number])[] = [
    ["Open this", on(0.25) + 54],
    ["Copy that", on(0.25) + 71],
    ["Paste it there", on(0.25) + 91],
];
const steps: readonly (readonly [title: string, frame: number])[] = [
    ...told,
    ["Save as", on(9)],
    ["Replace?", on(10.5)],
    ["Search", on(12)],
    ["Log in again", on(13)],
    ["Switch apps", on(14)],
    ["Are you sure?", on(14.5)],
    ["Start over", on(15)],
];
const Clicks = () => {
    const frame = useCurrentFrame();
    const count = steps.filter(([, at]) => frame >= at).length;
    const latest = steps[count - 1]?.[1] ?? 0;
    const spot = (n: number) => ({
        left: 520 + ((n * 113) % 330),
        top: 420 + ((n * 97) % 250),
    });
    const now = spot(Math.max(0, count - 1));
    const past = count < 2 ? { left: 700, top: 760 } : spot(count - 2);
    const go =
        count === 0 ? 0 : interpolate(frame - latest, [0, 4], [0, 1], clamp);
    return (
        <Full fill={ink}>
            <Win
                style={{
                    height: 330,
                    left: 500,
                    position: "absolute",
                    top: 60,
                    width: 880,
                }}
                title="Your AI"
            >
                <div
                    style={{
                        display: "grid",
                        fontSize: 46,
                        fontWeight: 600,
                        gap: 12,
                        padding: "22px 34px",
                    }}
                >
                    {told.map(([step, at], n) => (
                        <span
                            key={step}
                            style={{
                                background:
                                    frame >= at && count === n + 1
                                        ? held
                                        : "transparent",
                                borderRadius: 10,
                                opacity: frame >= 10 + n * 10 ? 1 : 0,
                                padding: "2px 14px",
                                width: "fit-content",
                            }}
                        >
                            {n + 1}. Click "{step}"
                        </span>
                    ))}
                </div>
            </Win>
            {steps.slice(0, count).map(([title, at], n) => (
                <Win
                    key={title}
                    style={{
                        ...spot(n),
                        border: `6px solid ${ink}`,
                        height: 270,
                        position: "absolute",
                        transform: `scale(${0.7 + land(frame, at) * 0.3})`,
                        width: 520,
                    }}
                    title={title}
                >
                    <div style={{ display: "grid", gap: 20, padding: 28 }}>
                        {[84, 60, 72].map((wide) => (
                            <i
                                key={wide}
                                style={{
                                    background: wide === 60 ? held : "#cfdcf3",
                                    borderRadius: 8,
                                    height: 28,
                                    width: `${wide}%`,
                                }}
                            />
                        ))}
                    </div>
                </Win>
            ))}
            <Hand
                press={pressed(
                    frame,
                    steps.map(([, at]) => at),
                )}
                x={past.left + (now.left - past.left) * go + 260}
                y={past.top + (now.top - past.top) * go + 130}
            />
            {count > 0 ? (
                <div
                    style={{
                        ...heavy,
                        background: held,
                        bottom: 50,
                        color: ink,
                        fontSize: 110,
                        padding: "14px 40px 22px",
                        position: "absolute",
                        right: 60,
                        transform: `scale(${1 + pressed(frame, [latest]) * 0.12})`,
                    }}
                >
                    {count} {count === 1 ? "click" : "clicks"}
                </div>
            ) : null}
        </Full>
    );
};

const Easier = () => (
    <Full color={ink} fill={held}>
        <Hit at={0} size={190}>
            There is
        </Hit>
        <Hit at={2.1} size={190}>
            an easier
        </Hit>
        <Hit at={3.8} size={190}>
            way.
        </Hit>
    </Full>
);

const Meet = () => (
    <Full fill={blue}>
        <Hit at={0} size={165} style={{ whiteSpace: "nowrap" }}>
            Meet Gesit!
        </Hit>
        <Hit at={2.7} size={165} style={{ color: held, marginTop: 60 }}>
            Hands for
            <br />
            your AI.
        </Hit>
    </Full>
);

/** An AI app, nobody's in particular, where the order is typed. */
const request = "Fill in that form for me";
const Ask = () => {
    const frame = useCurrentFrame();
    const typed = Math.round(
        interpolate(frame, [on(0.6), on(2.6)], [0, request.length], clamp),
    );
    return (
        <Full fill={blue}>
            <Win
                style={{
                    height: 560,
                    left: 480,
                    position: "absolute",
                    top: 380,
                    transform: `scale(${0.8 + land(frame, 0) * 0.2})`,
                    width: 890,
                }}
                title="Your AI app"
            >
                <div style={{ display: "grid", gap: 22, padding: 36 }}>
                    {[70, 84, 48].map((wide) => (
                        <i
                            key={wide}
                            style={{
                                background: "#dbe6f8",
                                borderRadius: 8,
                                height: 30,
                                width: `${wide}%`,
                            }}
                        />
                    ))}
                </div>
                <div
                    style={{
                        alignItems: "center",
                        border: `7px solid ${held}`,
                        borderRadius: 28,
                        bottom: 36,
                        display: "flex",
                        fontSize: 56,
                        fontWeight: 650,
                        height: 150,
                        left: 36,
                        padding: "0 36px",
                        position: "absolute",
                        right: 36,
                    }}
                >
                    {request.slice(0, typed)}
                    <i
                        style={{
                            background: ink,
                            height: 66,
                            marginLeft: 6,
                            width: 6,
                        }}
                    />
                </div>
            </Win>
        </Full>
    );
};

const answers = [
    ["Name", "Budi"],
    ["Email", "budi@example.com"],
    ["City", "Solo"],
] as const;
/** The form: a field on each half beat, and all of it done on "Boom!". */
const Fill = ({ done }: { done: boolean }) => {
    const frame = useCurrentFrame();
    const count = done
        ? answers.length
        : answers.filter((_, n) => frame >= on(0.5 + n * 0.5)).length;
    return (
        <Full fill={done ? coral : ink}>
            <Win
                style={{
                    left: 600,
                    position: "absolute",
                    top: 70,
                    transform: `scale(${done ? 1 + pressed(frame, [2]) * 0.04 : 0.6 + land(frame, 0) * 0.4})`,
                    width: 770,
                }}
                title="Sign-up form"
            >
                <div style={{ display: "grid", gap: 26, padding: 40 }}>
                    {answers.map(([name, value], n) => (
                        <div
                            key={name}
                            style={{ fontSize: 40, fontWeight: 600 }}
                        >
                            {name}
                            <div
                                style={{
                                    background:
                                        done || count === n + 1
                                            ? held
                                            : "#eef5ff",
                                    borderRadius: 14,
                                    fontSize: 58,
                                    height: 104,
                                    lineHeight: "104px",
                                    marginTop: 8,
                                    padding: "0 28px",
                                }}
                            >
                                {n < count ? value : ""}
                            </div>
                        </div>
                    ))}
                </div>
            </Win>
            {done ? (
                <Hit
                    at={1.5}
                    size={190}
                    style={{
                        background: ink,
                        borderRadius: 24,
                        bottom: 70,
                        color: held,
                        padding: "6px 50px 26px",
                        position: "absolute",
                        right: 60,
                    }}
                >
                    Done!
                </Hit>
            ) : null}
        </Full>
    );
};

const Row = ({ name, lit = false }: { name: string; lit?: boolean }) => (
    <div
        style={{
            alignItems: "center",
            background: lit ? held : "transparent",
            borderRadius: 14,
            display: "flex",
            fontSize: 50,
            gap: 28,
            padding: "20px 26px",
        }}
    >
        <i
            style={{ background: blue, borderRadius: 8, height: 46, width: 58 }}
        />
        {name}
    </div>
);

/** What was asked, and the window in which it happens on the next beat. */
const jobs: readonly {
    ask: string;
    title: string;
    fill: string;
    show: (done: boolean, frame: number) => ReactNode;
}[] = [
    {
        ask: "Fill in my expense form",
        fill: blue,
        show: (done, frame) => (
            <div style={{ display: "grid", gap: 18, padding: 14 }}>
                {[
                    ["Train", "12.50"],
                    ["Lunch", "8.00"],
                    ["Total", "20.50"],
                ].map(([name, sum], n) => {
                    const there = done && frame >= on(1 + n * 0.4);
                    return (
                        <div
                            key={name}
                            style={{
                                alignItems: "center",
                                background: there ? held : "#e6eefb",
                                borderRadius: 14,
                                display: "flex",
                                fontSize: 50,
                                height: 88,
                                justifyContent: "space-between",
                                padding: "0 30px",
                            }}
                        >
                            {name}
                            <b>{there ? sum : ""}</b>
                        </div>
                    );
                })}
            </div>
        ),
        title: "Expenses",
    },
    {
        ask: "Tidy my downloads",
        fill: coral,
        show: (done) =>
            done ? (
                <>
                    <Row lit name="Invoices, 12 files" />
                    <Row lit name="Photos, 48 files" />
                    <Row lit name="Tickets, 3 files" />
                </>
            ) : (
                <>
                    <Row name="scan_003 (2).pdf" />
                    <Row name="IMG_2041.jpg" />
                    <Row name="ticket-final-new.pdf" />
                </>
            ),
        title: "Downloads",
    },
    {
        ask: "Rename my holiday photos",
        fill: blue,
        show: (done) => (
            <>
                <Row lit={done} name={done ? "Beach 1.jpg" : "IMG_2041.jpg"} />
                <Row lit={done} name={done ? "Beach 2.jpg" : "IMG_2042.jpg"} />
                <Row lit={done} name={done ? "Beach 3.jpg" : "IMG_2043.jpg"} />
            </>
        ),
        title: "Photos",
    },
    {
        ask: "Find a train for Friday",
        fill: held,
        show: (done) => (
            <>
                <div
                    style={{
                        display: "flex",
                        fontSize: 38,
                        fontWeight: 650,
                        gap: 16,
                        padding: "4px 10px 14px",
                    }}
                >
                    <span
                        style={{
                            background: held,
                            borderRadius: 12,
                            padding: "8px 22px",
                        }}
                    >
                        Agent
                    </span>
                    <span
                        style={{
                            border: `5px solid ${held}`,
                            borderRadius: 12,
                            padding: "3px 22px",
                        }}
                    >
                        Trains
                    </span>
                </div>
                <Row name="Friday, 06:40" />
                <Row lit={done} name="Friday, 08:10" />
            </>
        ),
        title: "Browser",
    },
    {
        ask: "Take notes in this meeting",
        fill: ink,
        show: (done, frame) => (
            <div
                style={{
                    fontSize: 52,
                    height: 270,
                    lineHeight: 1.5,
                    padding: "14px 26px",
                    whiteSpace: "pre-line",
                }}
            >
                {done
                    ? "Launch moves to May.\nAna sends the numbers.\nNext call on Monday.".slice(
                          0,
                          Math.round((frame - on(1)) * 3.2),
                      )
                    : ""}
            </div>
        ),
        title: "Meeting notes",
    },
    {
        ask: "Turn on dark mode",
        fill: coral,
        show: (_, frame) => (
            <div
                style={{
                    alignItems: "center",
                    display: "flex",
                    gap: 16,
                    height: 270,
                    padding: 30,
                }}
            >
                {Array.from({ length: 23 }, (_, n) => n).map((n) => (
                    <i
                        key={n}
                        style={{
                            background: n % 4 === 2 ? held : blue,
                            borderRadius: 12,
                            flex: 1,
                            height:
                                24 +
                                Math.abs(
                                    Math.sin(frame / 2.1 + n * 1.9) *
                                        Math.cos(frame / 4.3 + n),
                                ) *
                                    190,
                        }}
                    />
                ))}
            </div>
        ),
        title: "Listening",
    },
];

const Job = ({ n }: { n: number }) => {
    const frame = useCurrentFrame();
    const job = jobs[n];
    if (!job) return null;
    return (
        <Full fill={job.fill}>
            <div
                style={{
                    display: "grid",
                    gap: 40,
                    justifyItems: "center",
                    paddingTop: 30,
                }}
            >
                <Pill
                    each={2}
                    frame={frame}
                    start={-2}
                    style={{ border: `6px solid ${line}`, fontSize: 56 }}
                    text={job.ask}
                />
                <Win
                    style={{
                        transform: `scale(${0.75 + land(frame, 1) * 0.25 + pressed(frame, [on(1)]) * 0.03})`,
                        width: 1060,
                    }}
                    title={job.title}
                >
                    <div style={{ padding: 18 }}>
                        {job.show(frame >= on(1), frame)}
                    </div>
                </Win>
            </div>
        </Full>
    );
};

const Risky = () => {
    const frame = useCurrentFrame();
    const said = frame >= on(3.3);
    const button: CSSProperties = {
        borderRadius: 99,
        fontSize: 48,
        fontWeight: 600,
        padding: "22px 46px",
    };
    return (
        <Full color={ink} fill={held}>
            <Hit at={0} size={190}>
                Risky?
            </Hit>
            <Hit at={1.9} size={190}>
                It asks first.
            </Hit>
            {frame >= on(2) ? (
                <div
                    style={{
                        alignItems: "center",
                        background: "#1c1a17",
                        border: `8px solid ${said ? "#c5f6dc" : ink}`,
                        borderRadius: 110,
                        bottom: 70,
                        color: line,
                        display: "flex",
                        fontSize: 52,
                        gap: 32,
                        height: 180,
                        left: 80,
                        padding: "0 50px",
                        position: "absolute",
                        transform: `translateY(${(1 - land(frame, on(2))) * 200}px)`,
                        whiteSpace: "nowrap",
                    }}
                >
                    <i
                        style={{
                            background: said ? "#c5f6dc" : held,
                            borderRadius: 99,
                            height: 50,
                            width: 50,
                        }}
                    />
                    {said ? (
                        "Cancelled, nothing was deleted"
                    ) : (
                        <>
                            Delete Old photos?
                            <span style={{ ...button, background: "#3a3a3c" }}>
                                Deny
                            </span>
                            <span
                                style={{
                                    ...button,
                                    background: held,
                                    color: ink,
                                }}
                            >
                                Allow
                            </span>
                        </>
                    )}
                </div>
            ) : null}
        </Full>
    );
};

const works = [
    "Claude Code",
    "Codex",
    "OpenCode",
    "Antigravity",
    "T3 Code",
    "Anything that speaks MCP",
];
const Works = () => {
    const frame = useCurrentFrame();
    // The whole list comes up first, then each name lights up as she says it.
    const last = Math.min(5, Math.floor((frame / beat - 6) / 2));
    return (
        <Full fill={ink}>
            <Hit at={0} size={68} style={{ color: sky }}>
                Works with the AI you have
            </Hit>
            <div style={{ display: "grid", gap: 12, marginTop: 26 }}>
                {works.map((name, n) => (
                    <div key={name} style={{ height: 118 }}>
                        <Hit
                            at={1 + n / 2}
                            size={n === 5 ? 60 : 88}
                            style={{
                                background: n === last ? held : "transparent",
                                color: n === last ? ink : line,
                                opacity: n <= last ? 1 : 0.45,
                                padding: "2px 26px 14px",
                                width: "fit-content",
                            }}
                        >
                            {name}
                        </Hit>
                    </div>
                ))}
            </div>
            <div style={{ bottom: 30, fontSize: 26, position: "absolute" }}>
                Product names belong to their makers. Gesit is independent.
            </div>
        </Full>
    );
};

const systems = [
    ["Windows", icons.windows],
    ["Mac", icons.apple],
    ["Linux", icons.linux],
] as const;
/** The beats on which she says the three names. */
const named = [0, 1.25, 2.25];
const Systems = () => {
    const frame = useCurrentFrame();
    return (
        <Full color={ink} fill={sky}>
            <div
                style={{
                    display: "grid",
                    gap: 36,
                    gridTemplateColumns: "repeat(3, 1fr)",
                }}
            >
                {systems.map(([name, path], n) => (
                    <div
                        key={name}
                        style={{
                            ...heavy,
                            background: line,
                            borderRadius: 26,
                            fontSize: 62,
                            opacity: frame >= on(named[n] ?? 0) ? 1 : 0,
                            padding: "50px 0 44px",
                            textAlign: "center",
                            transform: `scale(${0.6 + land(frame, on(named[n] ?? 0)) * 0.4})`,
                        }}
                    >
                        <svg
                            aria-hidden="true"
                            height={170}
                            style={{ display: "block", margin: "0 auto 30px" }}
                            viewBox="0 0 24 24"
                        >
                            <path d={path} fill={ink} />
                        </svg>
                        {name}
                    </div>
                ))}
            </div>
            <Hit at={4} size={120} style={{ marginTop: 80 }}>
                Free and
                <br />
                open source
            </Hit>
        </Full>
    );
};

const Visit = () => {
    const frame = useCurrentFrame();
    return (
        <Full fill={blue}>
            <div style={{ alignItems: "center", display: "flex", gap: 36 }}>
                <Mark frame={frame} size={210} />
                <span style={{ ...heavy, fontSize: 220 }}>Gesit</span>
            </div>
            <Hit
                at={0}
                size={112}
                style={{
                    background: held,
                    borderRadius: 18,
                    color: ink,
                    marginTop: 50,
                    padding: "30px 48px 44px",
                    whiteSpace: "nowrap",
                }}
            >
                Visit this link
                <br />
                for information
            </Hit>
            <div
                style={{
                    bottom: 34,
                    fontSize: 25,
                    left: 80,
                    lineHeight: 1.45,
                    position: "absolute",
                }}
            >
                Animated recreation. AI narrator.
            </div>
        </Full>
    );
};

const up: Pose = {
    ...calm,
    brow: 0.8,
    left: [1.7, 0.3, 0.5],
    right: [1.7, 0.3, 0.5],
    smile: 1,
};
const away = { scale: 0.8, x: 400, y: 1300 };

/** From which beat a scene shows, where she stands in it and how she feels. */
const plan: readonly {
    at: number;
    Picture: () => ReactNode;
    place: { scale: number; x: number; y: number };
    pose: Pose;
    dance?: boolean;
}[] = [
    {
        at: 0,
        Picture: Clicks,
        place: { scale: 0.95, x: 270, y: 60 },
        pose: {
            ...calm,
            brow: 0.4,
            gaze: [0.8, 0.1],
            head: [0.3, 0, 0.05],
            left: [0.7, 0.7, 1.5],
            right: [0.7, 0.7, 1.5],
            slant: 1,
            smile: -0.5,
        },
    },
    {
        at: 16,
        Picture: Easier,
        place: { scale: 0.86, x: 1120, y: 400 },
        pose: {
            ...calm,
            brow: 0.9,
            head: [-0.2, 0, 0.1],
            right: [1.4, 0.4, 0.3],
            smile: 1,
        },
    },
    {
        at: 20,
        Picture: Meet,
        place: { scale: 0.57, x: 1170, y: 450 },
        pose: {
            ...calm,
            brow: 0.6,
            gaze: [-0.3, 0],
            right: [1.35, 0.5, 0.4],
            smile: 1,
        },
    },
    {
        at: 26,
        Picture: Ask,
        place: { scale: 0.95, x: 250, y: 60 },
        pose: {
            ...calm,
            brow: 0.5,
            gaze: [0.7, 0],
            head: [0.3, 0, 0],
            left: [1.35, 0.3, 0.1],
            point: "left",
            smile: 0.9,
        },
    },
    {
        at: 29,
        Picture: () => <Fill done={false} />,
        place: { scale: 1, x: 300, y: 60 },
        pose: {
            ...calm,
            brow: 0.7,
            gaze: [0.7, 0],
            head: [0.3, 0, 0],
            left: [1.45, 0.3, 0.1],
            point: "left",
            smile: 1,
        },
    },
    {
        at: 31,
        dance: true,
        Picture: () => <Fill done />,
        place: { scale: 1, x: 300, y: 60 },
        pose: up,
    },
    ...jobs.map((_, n) => ({
        at: 34 + n * 3,
        dance: true,
        Picture: () => <Job n={n} />,
        place: { scale: 0.35, x: n % 2 ? 170 : 1270, y: 694 },
        pose: {
            ...up,
            gaze: [n % 2 ? 0.6 : -0.6, 0.4] as [number, number],
            head: [n % 2 ? 0.25 : -0.25, -0.08, 0] as [number, number, number],
        },
    })),
    {
        at: 52,
        Picture: Risky,
        place: { scale: 0.78, x: 1180, y: 10 },
        pose: {
            ...calm,
            brow: 0.1,
            right: [1.15, 1.1, 1.25],
            slant: -0.6,
            smile: 0.2,
        },
    },
    {
        at: 56,
        dance: true,
        Picture: Works,
        place: { scale: 0.76, x: 1235, y: 230 },
        pose: {
            ...calm,
            brow: 0.7,
            gaze: [-0.6, 0],
            head: [-0.3, 0, 0],
            right: [1.35, 0.3, 0.1],
            point: "right",
            smile: 1,
        },
    },
    {
        at: 76,
        dance: true,
        Picture: Systems,
        place: { scale: 0.58, x: 1220, y: 460 },
        pose: up,
    },
    {
        at: 84,
        Picture: Visit,
        place: { scale: 0.4, x: 1200, y: 635 },
        pose: {
            ...calm,
            brow: 0.8,
            head: [0, 0, 0.1],
            right: [1.75, 0.3, 0.55],
            smile: 1,
        },
    },
];

const Scene = ({ children }: { children: ReactNode }) => {
    const frame = useCurrentFrame();
    return (
        <AbsoluteFill
            style={{
                transform: `scale(${interpolate(frame, [0, 5], [1.07, 1], clamp)})`,
            }}
        >
            {children}
        </AbsoluteFill>
    );
};

const Sounds = ({ part }: { part?: Part }) => (
    <>
        {part === "music"
            ? null
            : lines.map(([at, from, to]) => (
                  <Sequence
                      durationInFrames={Math.round((to - from) * fps)}
                      from={on(at)}
                      key={at}
                  >
                      <Audio
                          src={staticFile("voice-x.mp3")}
                          startFrom={Math.round(from * fps)}
                      />
                  </Sequence>
              ))}
        {part === "voice" ? null : (
            <Audio
                src={staticFile("music-x.mp3")}
                volume={(f) =>
                    level(f) *
                    interpolate(
                        f,
                        [quickLength - 40, quickLength - 1],
                        [1, 0],
                        clamp,
                    )
                }
            />
        )}
    </>
);

export const Quick = ({ part }: { part?: Part }) =>
    part ? <Sounds part={part} /> : <Pictures />;

const Pictures = () => {
    const frame = useCurrentFrame();
    const n = plan.findLastIndex(({ at }) => frame >= on(at));
    const scene = plan[n] ?? plan[0];
    if (!scene) return null;
    const before = plan[n - 1];
    const settle = land(frame, on(scene.at), true);
    const pose = blend(before?.pose ?? calm, scene.pose, settle);
    const from = before?.place ?? away;
    const place = {
        scale: from.scale + (scene.place.scale - from.scale) * settle,
        x: from.x + (scene.place.x - from.x) * settle,
        y: from.y + (scene.place.y - from.y) * settle,
    };
    // She moves with the music everywhere, and dances where nothing needs explaining.
    const phase = frame / beat;
    const side = Math.sin(phase * Math.PI);
    const hop = Math.abs(side);
    const strong = scene.dance ? 1 : 0.35;
    const spoken = heardAt(frame);
    const loud = spoken === null ? 0 : loudness("x", spoken);
    const waving = scene.at === 84 ? Math.sin(frame / 2.3) * 0.35 : 0;
    const { near: _near, turn, ...rest } = pose;
    const look: Look = {
        ...rest,
        body: [
            hop * 0.16 * strong,
            side * 0.07 * strong,
            turn + side * 0.12 * strong,
        ],
        eyes: pose.eyes * (blink(frame) ?? 1),
        head: [
            pose.head[0],
            pose.head[1] + (hop - 0.5) * 0.12 - loud * 0.06,
            pose.head[2] - side * 0.1 * strong,
        ],
        left: [pose.left[0] + side * 0.3 * strong, pose.left[1], pose.left[2]],
        brow: Math.min(0.9, pose.brow + loud * 0.25),
        mouth:
            spoken !== null
                ? mouthAt("x", spoken)
                : {
                      open: scene.pose.smile > 0.9 ? 0.3 : 0,
                      teeth: 0.8,
                      tongue: 0.6,
                      wide: 1.05,
                  },
        right: [
            pose.right[0] - side * 0.3 * strong,
            pose.right[1],
            pose.right[2] + waving,
        ],
        squash: (0.5 - hop) * 0.6 * strong,
    };
    return (
        <AbsoluteFill
            style={{
                background: ink,
                color: line,
                fontFamily: "Atkinson, sans-serif",
                overflow: "hidden",
            }}
        >
            <style>{fonts}</style>
            <Sequence from={on(scene.at)} key={scene.at}>
                <Scene>
                    <scene.Picture />
                </Scene>
            </Sequence>
            <div
                style={{
                    left: place.x - 480,
                    position: "absolute",
                    top: place.y,
                    transform: `scale(${place.scale})`,
                    transformOrigin: "50% 0",
                }}
            >
                <Host height={1080} look={look} width={960} />
            </div>
            <Sounds />
        </AbsoluteFill>
    );
};
