/** The short film for a timeline, 4:3 and without a voice: every cut and every word lands on a beat of the music. */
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
import { fps } from "./script";
import { mouthAt } from "./voice";

/** "Voxel Revolution" runs at 122 beats a minute and `music-x.mp3` starts on the first beat of a bar. */
const beat = (60 / 122) * fps;
const on = (n: number) => Math.round(n * beat);
export const quickLength = on(60);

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

const steps = [
    "Open a folder",
    "Scroll",
    "Open another",
    "Search",
    "Copy",
    "Switch apps",
    "Paste",
    "Save as",
];
const Clicks = () => {
    const frame = useCurrentFrame();
    const count = Math.min(steps.length, Math.floor(frame / beat) + 1);
    const spot = (n: number) => ({
        left: 500 + ((n * 173) % 330),
        top: 70 + ((n * 127) % 420),
    });
    const now = spot(count - 1);
    const past = spot(Math.max(0, count - 2));
    const go = interpolate(frame - on(count - 1), [-5, 0], [0, 1], clamp);
    return (
        <Full fill={ink}>
            {steps.slice(0, count).map((title, n) => (
                <Win
                    key={title}
                    style={{
                        ...spot(n),
                        border: `6px solid ${ink}`,
                        height: 290,
                        position: "absolute",
                        transform: `scale(${0.7 + land(frame, on(n)) * 0.3})`,
                        width: 540,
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
                    steps.map((_, n) => on(n)),
                )}
                x={past.left + (now.left - past.left) * go + 260}
                y={past.top + (now.top - past.top) * go + 150}
            />
            <div
                style={{
                    ...heavy,
                    background: held,
                    bottom: 70,
                    color: ink,
                    fontSize: 110,
                    padding: "14px 40px 22px",
                    position: "absolute",
                    right: 70,
                    transform: `scale(${1 + pressed(frame, [on(count - 1)]) * 0.12})`,
                }}
            >
                {count} {count === 1 ? "click" : "clicks"}
            </div>
        </Full>
    );
};

const Easier = () => (
    <Full color={ink} fill={held}>
        <Hit at={0} size={190}>
            There is
        </Hit>
        <Hit at={1} size={190}>
            an easier
        </Hit>
        <Hit at={2} size={190}>
            way.
        </Hit>
    </Full>
);

const request = "Open the calculator and add 128 and 64";
const Say = () => {
    const frame = useCurrentFrame();
    return (
        <Full fill={blue}>
            <Hit
                at={0}
                size={160}
                style={{ textAlign: "center", transformOrigin: "50% 50%" }}
            >
                Just say it.
            </Hit>
            <div
                style={{
                    bottom: 70,
                    display: "grid",
                    justifyContent: "center",
                    left: 0,
                    position: "absolute",
                    right: 0,
                }}
            >
                <Pill
                    each={beat / 3}
                    frame={frame}
                    start={on(1) - 5}
                    text={request}
                />
            </div>
        </Full>
    );
};

const keys = "789+456-123x0.C=".split("");
const Sum = () => {
    const frame = useCurrentFrame();
    const typed = ["1", "2", "8", "+", "6", "4"];
    const at = (n: number) => on(1 + n / 3);
    const done = frame >= on(3);
    const shown = typed.filter((_, n) => frame >= at(n)).join("");
    return (
        <Full fill={ink}>
            <Win
                style={{
                    left: 640,
                    position: "absolute",
                    top: 70,
                    transform: `scale(${0.6 + land(frame, 0) * 0.4})`,
                    width: 700,
                }}
                title="Calculator"
            >
                <div
                    style={{
                        ...heavy,
                        background: done ? held : "transparent",
                        fontSize: 150,
                        letterSpacing: 0,
                        padding: "30px 40px",
                        textAlign: "right",
                    }}
                >
                    {done ? "192" : shown || "0"}
                </div>
                <div
                    style={{
                        display: "grid",
                        gap: 16,
                        gridTemplateColumns: "repeat(4, 1fr)",
                        padding: 34,
                    }}
                >
                    {keys.map((key) => {
                        const lit =
                            typed.some(
                                (name, n) =>
                                    name === key &&
                                    frame >= at(n) &&
                                    frame < at(n) + 5,
                            ) ||
                            (key === "=" && done && frame < on(3) + 8);
                        return (
                            <b
                                key={key}
                                style={{
                                    background: lit ? held : blue,
                                    borderRadius: 14,
                                    color: lit ? ink : line,
                                    fontFamily: "Anybody",
                                    fontSize: 54,
                                    padding: "28px 0",
                                    textAlign: "center",
                                }}
                            >
                                {key}
                            </b>
                        );
                    })}
                </div>
            </Win>
        </Full>
    );
};

const Did = () => (
    <Full color={ink} fill={sky}>
        <Hit at={0} size={190}>
            You said it.
        </Hit>
        <Hit
            at={2}
            size={190}
            style={{
                bottom: 70,
                position: "absolute",
                right: 80,
                transformOrigin: "100% 50%",
            }}
        >
            It did it.
        </Hit>
    </Full>
);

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
        ask: "Rename March invoices to April invoices",
        fill: coral,
        show: (done) => (
            <>
                <Row name="Holiday plan" />
                <Row
                    lit={done}
                    name={done ? "April invoices" : "March invoices"}
                />
                <Row name="Old photos" />
            </>
        ),
        title: "Files",
    },
    {
        ask: "Switch to dark mode",
        fill: blue,
        show: (done) => (
            <div
                style={{
                    alignItems: "center",
                    background: done ? "#171c33" : line,
                    color: done ? line : ink,
                    display: "flex",
                    fontSize: 60,
                    height: 260,
                    justifyContent: "space-between",
                    padding: "0 50px",
                }}
            >
                Dark mode
                <span
                    style={{
                        background: done ? held : "#b9c4dd",
                        borderRadius: 99,
                        height: 92,
                        padding: 10,
                        width: 170,
                    }}
                >
                    <i
                        style={{
                            background: line,
                            borderRadius: 99,
                            display: "block",
                            height: 72,
                            marginLeft: done ? 78 : 0,
                            width: 72,
                        }}
                    />
                </span>
            </div>
        ),
        title: "Settings",
    },
    {
        ask: "Open my holiday plan",
        fill: held,
        show: (done) =>
            done ? (
                <div style={{ fontSize: 46, lineHeight: 1.5, padding: 26 }}>
                    <div style={{ ...heavy, fontSize: 76 }}>Holiday plan</div>
                    Day 1, the beach
                    <br />
                    Day 2, the beach again
                </div>
            ) : (
                <>
                    <Row name="Old photos" />
                    <Row name="Holiday plan" />
                </>
            ),
        title: "Notes",
    },
    {
        ask: "Play some music",
        fill: ink,
        show: (done, frame) => (
            <div
                style={{
                    alignItems: "end",
                    display: "flex",
                    gap: 16,
                    height: 270,
                    padding: 40,
                }}
            >
                {Array.from({ length: 17 }, (_, n) => n).map((n) => (
                    <i
                        key={n}
                        style={{
                            background: n % 4 === 2 ? held : blue,
                            borderRadius: 10,
                            flex: 1,
                            height: done
                                ? 30 +
                                  Math.abs(
                                      Math.sin(frame / 2.1 + n * 1.9) *
                                          Math.cos(frame / 4.3 + n),
                                  ) *
                                      150
                                : 16,
                        }}
                    />
                ))}
            </div>
        ),
        title: "Music",
    },
    {
        ask: "Find mum's recipes",
        fill: coral,
        show: (done) => (
            <>
                <Row lit={done} name="Mum's recipes" />
                {done ? null : (
                    <>
                        <Row name="Old photos" />
                        <Row name="March invoices" />
                    </>
                )}
            </>
        ),
        title: "Search",
    },
    {
        ask: "Write a thank you note to Ana",
        fill: blue,
        show: (done, frame) => {
            const note =
                "Hi Ana, thank you for the cake. It did not survive the evening.";
            return (
                <div
                    style={{
                        fontSize: 52,
                        height: 270,
                        lineHeight: 1.4,
                        padding: "30px 40px",
                    }}
                >
                    {done
                        ? note.slice(0, Math.round((frame - on(1)) * 5.5))
                        : ""}
                </div>
            );
        },
        title: "New note",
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
                    gap: 60,
                    justifyItems: "center",
                    paddingTop: 70,
                }}
            >
                <Pill
                    each={1.4}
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
    const said = frame >= on(3);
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
            <Hit at={1} size={190}>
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
    "Antigravity CLI",
    "An API key",
    "A local model",
];
const Works = () => {
    const frame = useCurrentFrame();
    const last = Math.min(works.length - 1, Math.floor(frame / beat) - 1);
    const all = frame >= on(7);
    return (
        <Full fill={ink}>
            <Hit at={0} size={68} style={{ color: sky }}>
                Works with the AI you have
            </Hit>
            <div style={{ display: "grid", gap: 12, marginTop: 26 }}>
                {works.map((name, n) => (
                    <div key={name} style={{ height: 118 }}>
                        <Hit
                            at={n + 1}
                            size={88}
                            style={{
                                background:
                                    all || n === last ? held : "transparent",
                                color: all || n === last ? ink : line,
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
                            opacity: frame >= on(n) ? 1 : 0,
                            padding: "50px 0 44px",
                            textAlign: "center",
                            transform: `scale(${0.6 + land(frame, on(n)) * 0.4})`,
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
            <Hit at={3} size={120} style={{ marginTop: 80 }}>
                Free and
                <br />
                open source
            </Hit>
        </Full>
    );
};

const Address = () => {
    const frame = useCurrentFrame();
    return (
        <Full fill={blue}>
            <div style={{ alignItems: "center", display: "flex", gap: 36 }}>
                <Mark frame={frame} size={210} />
                <span style={{ ...heavy, fontSize: 220 }}>Gesit</span>
            </div>
            <Hit
                at={1}
                size={126}
                style={{
                    background: held,
                    borderRadius: 18,
                    color: ink,
                    marginTop: 50,
                    padding: "24px 0 36px",
                    textAlign: "center",
                    transformOrigin: "50% 50%",
                }}
            >
                gesit.azvya.dev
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
                Animated recreation
                <br />
                Music: "Voxel Revolution" by
                <br />
                Kevin MacLeod (incompetech.com), CC BY 4.0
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
        at: 8,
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
        at: 12,
        Picture: Say,
        place: { scale: 0.62, x: 720, y: 235 },
        pose: { ...calm, brow: 0.5, right: [0.5, 1.1, 1.7], smile: 0.8 },
    },
    {
        at: 16,
        Picture: Sum,
        place: { scale: 1, x: 320, y: 60 },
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
        at: 20,
        dance: true,
        Picture: Did,
        place: { scale: 0.68, x: 310, y: 250 },
        pose: up,
    },
    ...jobs.map((_, n) => ({
        at: 24 + n * 2,
        dance: true,
        Picture: () => <Job n={n} />,
        place: { scale: 0.4, x: n % 2 ? 170 : 1270, y: 636 },
        pose: {
            ...up,
            gaze: [n % 2 ? 0.6 : -0.6, 0.4] as [number, number],
            head: [n % 2 ? 0.25 : -0.25, -0.08, 0] as [number, number, number],
        },
    })),
    {
        at: 36,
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
        at: 40,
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
        at: 48,
        dance: true,
        Picture: Systems,
        place: { scale: 0.58, x: 1220, y: 460 },
        pose: up,
    },
    {
        at: 52,
        Picture: Address,
        place: { scale: 0.54, x: 1180, y: 510 },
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

export const Quick = () => {
    const frame = useCurrentFrame();
    const n = plan.findLastIndex(({ at }) => frame >= on(at));
    const scene = plan[n] ?? plan[0];
    if (!scene) return null;
    const before = plan[n - 1];
    const since = frame - on(scene.at);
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
    const talking = scene.at === 12;
    const spoken = 11.45 + (since / fps) * 1.8;
    const waving = scene.at === 52 ? Math.sin(frame / 2.3) * 0.35 : 0;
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
            pose.head[1] + (hop - 0.5) * 0.12,
            pose.head[2] - side * 0.1 * strong,
        ],
        left: [pose.left[0] + side * 0.3 * strong, pose.left[1], pose.left[2]],
        mouth: talking
            ? mouthAt("en", spoken)
            : {
                  open: scene.pose.smile > 0.9 ? 0.35 + hop * 0.2 : 0,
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
            <Audio
                src={staticFile("music-x.mp3")}
                volume={(f) =>
                    interpolate(
                        f,
                        [quickLength - 40, quickLength - 1],
                        [0.9, 0],
                        clamp,
                    )
                }
            />
        </AbsoluteFill>
    );
};
