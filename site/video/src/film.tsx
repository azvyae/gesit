import type { CSSProperties, ReactNode } from "react";
import {
    AbsoluteFill,
    Audio,
    Easing,
    interpolate,
    Sequence,
    spring,
    staticFile,
    useCurrentFrame,
} from "remotion";
import { icons } from "../../src/icons";
import { director } from "./director";
import { Host } from "./host";
import { duck, type Part } from "./mix";
import { fps, type Name, scenes, seconds, type Tongue, words } from "./script";

// Blue and amber: the film sits on green pages and must stand out from them.
export const ink = "#10163a";
export const line = "#ffffff";
export const held = "#ffb938";
export const sky = "#93dcff";
const mint = "#d6efff";
const court = "#2b3a8f";
const deep = "#1d2868";
export const display = "Anybody, sans-serif";
export const heavy: CSSProperties = {
    fontFamily: display,
    fontStretch: "112%",
    fontWeight: 850,
    letterSpacing: "-0.025em",
    lineHeight: 1.04,
};
export const fonts = `@font-face{font-family:Anybody;font-weight:500 900;font-stretch:100% 150%;src:url("${staticFile("anybody.woff2")}")}
@font-face{font-family:Atkinson;font-weight:400 700;src:url("${staticFile("atkinson-next.woff2")}")}`;

export const clamp = {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
} as const;

/** Goes from 0 to 1 the way a foot lands: quickly, with a small overshoot. */
export const land = (frame: number, at: number, soft = false) =>
    spring({
        config: { damping: soft ? 18 : 12, mass: 0.6, stiffness: 170 },
        fps,
        frame: frame - at,
    });
export const between = (
    frame: number,
    from: number,
    to: number,
    a: number,
    b: number,
) =>
    // After the last click there is nowhere left to go.
    to <= from
        ? b
        : interpolate(frame, [from, to], [a, b], {
              ...clamp,
              easing: Easing.inOut(Easing.cubic),
          });

export const Hand = ({
    x,
    y,
    press = 0,
}: {
    x: number;
    y: number;
    press?: number;
}) => (
    <svg
        aria-hidden="true"
        height={100}
        style={{
            left: x,
            overflow: "visible",
            position: "absolute",
            top: y,
            transform: `scale(${1 - press * 0.2})`,
            transformOrigin: "0 0",
        }}
        viewBox="0 0 48 70"
        width={70}
    >
        <path
            d="M4 4v56l14.4-13.6L28.8 69l10.4-4.8L28.8 42.4H49z"
            fill="#fff"
            stroke={ink}
            strokeLinejoin="round"
            strokeWidth={5}
        />
    </svg>
);

/** A short dip at each moment the pointer presses. */
export const pressed = (frame: number, moments: readonly number[]) =>
    Math.max(
        0,
        ...moments.map((at) =>
            interpolate(frame, [at - 3, at, at + 4], [0, 1, 0], clamp),
        ),
    );

export const Win = ({
    title,
    children,
    style,
}: {
    title: ReactNode;
    children?: ReactNode;
    style?: CSSProperties;
}) => (
    <div
        style={{
            background: line,
            borderRadius: 22,
            color: ink,
            overflow: "hidden",
            ...style,
        }}
    >
        <div
            style={{
                alignItems: "center",
                background: mint,
                display: "flex",
                fontSize: 32,
                fontWeight: 650,
                gap: 18,
                padding: "16px 26px",
            }}
        >
            <i
                style={{
                    border: `5px solid ${ink}`,
                    borderRadius: 5,
                    height: 26,
                    width: 26,
                }}
            />
            {title}
        </div>
        {children}
    </div>
);

export const Pill = ({
    text,
    frame,
    start,
    each,
    style,
}: {
    text: string;
    frame: number;
    start: number;
    each: number;
    style?: CSSProperties;
}) => {
    const beat = 1 + Math.sin(frame / 3.2) * 0.14;
    return (
        <div
            style={{
                alignItems: "center",
                background: "#0d1130",
                border: `6px solid ${mint}`,
                borderRadius: 99,
                display: "flex",
                fontSize: 50,
                gap: 30,
                padding: "26px 54px 26px 34px",
                ...style,
            }}
        >
            <i
                style={{
                    background: "#c5f6dc",
                    borderRadius: 99,
                    height: 46,
                    transform: `scale(${beat})`,
                    width: 46,
                }}
            />
            <span>
                {text.split(" ").map((word, n) => (
                    <span
                        key={`${word}-${text.length - n}`}
                        style={{
                            opacity: interpolate(
                                frame,
                                [start + n * each, start + n * each + 5],
                                [0.18, 1],
                                clamp,
                            ),
                        }}
                    >
                        {word}{" "}
                    </span>
                ))}
            </span>
        </div>
    );
};

export const Centre = ({
    children,
    style,
}: {
    children: ReactNode;
    style?: CSSProperties;
}) => (
    <AbsoluteFill
        style={{ alignItems: "center", justifyContent: "center", ...style }}
    >
        {children}
    </AbsoluteFill>
);

interface Scene {
    tongue: Tongue;
    length: number;
    /** The frames at which words of the line are said (`cues` in script.ts). */
    hits: readonly number[];
}

/** A line of a chat: the user's at the right, the AI's at the left. */
export const Bubble = ({
    children,
    frame,
    at,
    mine = false,
    size = 40,
}: {
    children: ReactNode;
    frame: number;
    at: number;
    mine?: boolean;
    size?: number;
}) =>
    frame < at ? null : (
        <div
            style={{
                background: mine ? held : mint,
                borderRadius: 26,
                fontSize: size,
                fontWeight: 600,
                justifySelf: mine ? "end" : "start",
                lineHeight: 1.25,
                padding: "20px 30px",
                transform: `translateY(${(1 - land(frame, at, true)) * 50}px)`,
                width: "fit-content",
            }}
        >
            {children}
        </div>
    );

/** The AI explains, and the clicking is left to the user: every press opens another window. */
const Pain = ({ tongue, length, hits: [but = 0] }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const first = but - 16;
    const gap = (length - first - 14) / w.windows.length;
    const moments = w.windows.map((_, n) => Math.round(first + n * gap));
    const spot = (n: number) => ({
        x: 1130 + ((n * 173) % 340),
        y: 70 + ((n * 211) % 560),
    });
    const count = moments.filter((at) => frame >= at).length;
    const to = Math.min(count, w.windows.length - 1);
    const from = Math.max(0, to - 1);
    const start = count === 0 ? first - 22 : (moments[count - 1] ?? 0);
    const end = moments[to] ?? length;
    const here = count === 0 ? { x: 700, y: 800 } : spot(from);
    const x = between(frame, start + 1, end - 2, here.x, spot(to).x);
    const y = between(frame, start + 1, end - 2, here.y, spot(to).y);
    const told = 26;
    const each = (first - told) / w.chat.steps.length;
    return (
        <AbsoluteFill style={{ background: ink }}>
            <Win
                style={{
                    height: 900,
                    left: 290,
                    position: "absolute",
                    top: 90,
                    width: 800,
                }}
                title={w.chat.app}
            >
                <div style={{ display: "grid", gap: 34, padding: 36 }}>
                    <Bubble at={0} frame={frame} mine>
                        {w.chat.how}
                    </Bubble>
                    <Bubble at={told - 8} frame={frame} size={44}>
                        {w.chat.steps.map((step, n) => {
                            const at = Math.round(told + n * each);
                            return (
                                <div
                                    key={step}
                                    style={{
                                        display: "flex",
                                        gap: 22,
                                        opacity: interpolate(
                                            frame,
                                            [at, at + 5],
                                            [0, 1],
                                            clamp,
                                        ),
                                        padding: "16px 0",
                                    }}
                                >
                                    <b style={{ color: court }}>{n + 1}.</b>
                                    {step}
                                </div>
                            );
                        })}
                    </Bubble>
                </div>
            </Win>
            {w.windows.map((title, n) => {
                const at = moments[n] ?? 0;
                if (frame < at) return null;
                return (
                    <Win
                        key={at}
                        style={{
                            border: `5px solid ${ink}`,
                            height: 280,
                            left: spot(n).x - 60,
                            position: "absolute",
                            top: spot(n).y - 40,
                            transform: `scale(${0.6 + land(frame, at) * 0.4})`,
                            width: 480,
                        }}
                        title={title}
                    >
                        <div style={{ display: "grid", gap: 20, padding: 28 }}>
                            {[88, 64, 76].map((wide) => (
                                <i
                                    key={wide}
                                    style={{
                                        background:
                                            wide === 64 ? held : "#cfdcf3",
                                        borderRadius: 8,
                                        height: 28,
                                        width: `${wide}%`,
                                    }}
                                />
                            ))}
                        </div>
                    </Win>
                );
            })}
            {frame >= first - 22 ? (
                <Hand press={pressed(frame, moments)} x={x + 120} y={y + 90} />
            ) : null}
            {count > 0 ? (
                <div
                    style={{
                        ...heavy,
                        alignItems: "baseline",
                        background: held,
                        bottom: 60,
                        color: ink,
                        display: "flex",
                        fontSize: 72,
                        gap: 22,
                        padding: "18px 40px 22px",
                        position: "absolute",
                        right: 60,
                        transform: `scale(${1 + pressed(frame, moments) * 0.05})`,
                        transformOrigin: "100% 100%",
                    }}
                >
                    <span
                        style={{
                            fontSize: 130,
                            fontVariantNumeric: "tabular-nums",
                        }}
                    >
                        {count}
                    </span>
                    {w.clicks}
                </div>
            ) : null}
        </AbsoluteFill>
    );
};

export const Mark = ({ size, frame }: { size: number; frame: number }) => (
    <svg
        aria-hidden="true"
        height={size}
        viewBox="22 14 92 98"
        width={size * 0.94}
    >
        <path d="M30 26v70l18-17 13 28 13-6-13-27h25z" fill={line} />
        <g fill="none" stroke={held} strokeLinecap="round" strokeWidth={8}>
            <path
                d="M86 34a22 22 0 0 1 0 28"
                opacity={0.35 + 0.65 * Math.abs(Math.sin(frame / 7))}
            />
            <path
                d="M99 22a40 40 0 0 1 0 52"
                opacity={0.35 + 0.65 * Math.abs(Math.sin(frame / 7 - 0.9))}
            />
        </g>
    </svg>
);

/** Hands, eyes and ears, drawn in strokes on a 24 grid. */
const senses = [
    () => (
        <path
            d="M8 12V5.5a1.7 1.7 0 0 1 3.4 0V11m0-1V3.7a1.7 1.7 0 0 1 3.4 0V11m0-5.3a1.7 1.7 0 0 1 3.4 0V15a7 7 0 0 1-7 7c-3 0-4.7-1.2-6.2-3.700L2.8 14.500a1.7 1.7 0 0 1 2.9-1.800L8 15.500V12"
            key="hand"
        />
    ),
    () => (
        <g key="eye">
            <path d="M1.5 12S5.3 5 12 5s10.5 7 10.5 7-3.8 7-10.5 7S1.5 12 1.5 12z" />
            <circle cx="12" cy="12" fill={ink} r="3" />
        </g>
    ),
    () => (
        <path
            d="M6 9a6 6 0 0 1 12 0c0 4.5-4 5-4 8.500a3.5 3.5 0 0 1-6.5 1.800M9.5 9.500a2.5 2.5 0 0 1 5 0c0 1.8-2 2-2 3.8"
            key="ear"
        />
    ),
];

const Named = ({ tongue, hits }: Scene) => {
    const frame = useCurrentFrame();
    return (
        <Centre style={{ background: court, gap: 90, paddingLeft: 190 }}>
            <div
                style={{
                    alignItems: "center",
                    display: "flex",
                    gap: 50,
                    transform: `translateY(${(1 - land(frame, 4)) * 160}px)`,
                }}
            >
                <Mark frame={frame} size={270} />
                <span style={{ ...heavy, fontSize: 250 }}>Gesit</span>
            </div>
            <div style={{ display: "flex", gap: 40 }}>
                {words[tongue].gets.map((name, n) => {
                    const at = hits[n] ?? 0;
                    return (
                        <div
                            key={name}
                            style={{
                                ...heavy,
                                alignItems: "center",
                                background: held,
                                borderRadius: 26,
                                color: ink,
                                display: "flex",
                                fontSize: 66,
                                gap: 24,
                                opacity: frame >= at ? 1 : 0,
                                padding: "34px 44px",
                                transform: `translateY(${(1 - land(frame, at)) * 120}px)`,
                            }}
                        >
                            <svg
                                aria-hidden="true"
                                fill="none"
                                height={96}
                                stroke={ink}
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                strokeWidth={2}
                                viewBox="0 0 24 24"
                            >
                                {senses[n]?.()}
                            </svg>
                            {name}
                        </div>
                    );
                })}
            </div>
        </Centre>
    );
};

/** The order goes in where the user already talks to an AI. */
const Said = ({ tongue, hits: [type = 0, say = 0, like = 0] }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue].chat;
    const sent = like - 2;
    const typed = Math.round(
        interpolate(frame, [type + 4, sent - 14], [0, w.order.length], clamp),
    );
    const live = frame >= say && frame < sent;
    const answer = sent + 24;
    return (
        <AbsoluteFill style={{ background: court }}>
            <Win
                style={{
                    height: 900,
                    left: 290,
                    position: "absolute",
                    top: 90,
                    transform: `translateY(${(1 - land(frame, 2, true)) * 120}px)`,
                    width: 1510,
                }}
                title={w.app}
            >
                <i
                    style={{
                        background: "#eef5ff",
                        bottom: 0,
                        left: 0,
                        position: "absolute",
                        top: 74,
                        width: 300,
                    }}
                />
                {[180, 220, 150, 200].map((wide, n) => (
                    <i
                        key={wide}
                        style={{
                            background: n === 0 ? held : "#c9d8f2",
                            borderRadius: 8,
                            height: 26,
                            left: 40,
                            position: "absolute",
                            top: 130 + n * 70,
                            width: wide,
                        }}
                    />
                ))}
                <div
                    style={{
                        display: "grid",
                        gap: 40,
                        left: 350,
                        position: "absolute",
                        right: 50,
                        top: 150,
                    }}
                >
                    <Bubble at={sent} frame={frame} mine size={50}>
                        {w.order}
                    </Bubble>
                    <Bubble at={answer} frame={frame} size={50}>
                        {frame < answer + 16
                            ? ".".repeat(1 + (Math.floor(frame / 4) % 3))
                            : w.done}
                    </Bubble>
                </div>
                <div
                    style={{
                        alignItems: "center",
                        border: `6px solid ${live ? held : court}`,
                        borderRadius: 30,
                        bottom: 44,
                        display: "flex",
                        fontSize: 48,
                        fontWeight: 600,
                        height: 150,
                        left: 350,
                        padding: "0 26px 0 40px",
                        position: "absolute",
                        right: 50,
                        whiteSpace: "nowrap",
                    }}
                >
                    {frame < sent && typed > 0 ? (
                        <span>{w.order.slice(0, typed)}</span>
                    ) : (
                        <span style={{ opacity: 0.45 }}>{w.box}</span>
                    )}
                    {frame < sent ? (
                        <i
                            style={{
                                background: ink,
                                height: 58,
                                marginLeft: 6,
                                opacity: frame % 16 < 10 ? 1 : 0,
                                width: 5,
                            }}
                        />
                    ) : null}
                    <span
                        style={{
                            alignItems: "center",
                            background: live ? held : mint,
                            borderRadius: 99,
                            display: "flex",
                            gap: 8,
                            height: 98,
                            justifyContent: "center",
                            marginLeft: "auto",
                            transform: `scale(${live ? 1 + Math.sin(frame / 3) * 0.05 : 1})`,
                            width: 98,
                        }}
                    >
                        {[0, 1, 2, 3].map((n) => (
                            <i
                                key={n}
                                style={{
                                    background: ink,
                                    borderRadius: 9,
                                    height: live
                                        ? 16 +
                                          Math.abs(
                                              Math.sin(frame / 2.7 + n * 1.7),
                                          ) *
                                              38
                                        : [18, 40, 30, 14][n],
                                    width: 9,
                                }}
                            />
                        ))}
                    </span>
                </div>
            </Win>
        </AbsoluteFill>
    );
};

const people = [
    ["Ana", "ana@example.com", "Bandung"],
    ["Budi", "budi@example.com", "Solo"],
    ["Citra", "citra@example.com", "Medan"],
    ["Dewi", "dewi@example.com", "Malang"],
] as const;
const person = people[1];

/** A web page with a form, in the browser's tab group for Gesit. `filled` says how much of each field is there. */
const Form = ({
    tongue,
    filled,
    lit,
    sending = false,
    group = 1,
    style,
}: {
    tongue: Tongue;
    filled: readonly number[];
    lit?: number;
    sending?: boolean;
    group?: number;
    style: CSSProperties;
}) => {
    const w = words[tongue].form;
    return (
        <div
            style={{
                background: line,
                borderRadius: 22,
                color: ink,
                overflow: "hidden",
                position: "absolute",
                ...style,
            }}
        >
            <div
                style={{
                    alignItems: "end",
                    background: mint,
                    display: "flex",
                    fontSize: 32,
                    fontWeight: 650,
                    gap: 14,
                    height: 86,
                    padding: "0 26px",
                }}
            >
                <span
                    style={{
                        background: held,
                        borderRadius: 12,
                        marginBottom: 12,
                        padding: "8px 20px",
                        transform: `scale(${group})`,
                    }}
                >
                    Agent
                </span>
                <span
                    style={{
                        background: line,
                        borderRadius: "16px 16px 0 0",
                        borderTop: `7px solid ${held}`,
                        padding: "13px 28px",
                    }}
                >
                    {w.tab}
                </span>
            </div>
            <div style={{ display: "grid", gap: 20, padding: "32px 44px" }}>
                {w.fields.map((name, n) => (
                    <div key={name} style={{ fontSize: 32, fontWeight: 600 }}>
                        {name}
                        <div
                            style={{
                                border: `5px solid ${lit === n ? held : "#b9c8e6"}`,
                                borderRadius: 12,
                                fontSize: 42,
                                height: 78,
                                lineHeight: "66px",
                                marginTop: 8,
                                padding: "0 22px",
                            }}
                        >
                            {person[n]?.slice(0, filled[n])}
                        </div>
                    </div>
                ))}
                <span
                    style={{
                        background: sending ? held : court,
                        borderRadius: 12,
                        color: sending ? ink : line,
                        fontSize: 40,
                        fontWeight: 650,
                        padding: "18px 54px",
                        width: "fit-content",
                    }}
                >
                    {w.send}
                </span>
            </div>
        </div>
    );
};

/** A row of the sheet goes into the form, by itself. */
const Work = ({
    tongue,
    length,
    hits: [looks = 0, clicks = 0, types = 0, browser = 0],
}: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const step = (length - 20 - clicks) / 3;
    const at = [0, 1, 2].map((n) => Math.round(clicks + n * step));
    const now = at.filter((start) => frame >= start).length - 1;
    const acts = frame >= looks;
    const filled = at.map((start, n) =>
        Math.round(
            interpolate(
                frame,
                [
                    n === 0 ? Math.min(types, start + 10) : start + 4,
                    start + step - 8,
                ],
                [0, person[n]?.length ?? 0],
                clamp,
            ),
        ),
    );
    const spot = (n: number) => ({ x: 1480, y: 258 + n * 137 });
    const last = now < 0 ? { x: 560, y: 560 } : spot(Math.max(0, now));
    const next = spot(Math.min(2, now + 1));
    const until = at[now + 1] ?? length * 2;
    const x = between(frame, until - 12, until - 1, last.x, next.x);
    const y = between(frame, until - 12, until - 1, last.y, next.y);
    return (
        <AbsoluteFill style={{ background: ink }}>
            <div
                style={{
                    border: `10px solid ${held}`,
                    inset: 24,
                    opacity: interpolate(
                        frame,
                        [looks, looks + 5, clicks - 4, clicks + 4],
                        [0, 1, 1, 0],
                        clamp,
                    ),
                    position: "absolute",
                }}
            />
            <Win
                style={{
                    left: 270,
                    position: "absolute",
                    top: 90,
                    width: 780,
                }}
                title={w.form.sheet}
            >
                <div
                    style={{
                        display: "grid",
                        fontSize: 32,
                        gridTemplateColumns: "150px 1fr 170px",
                    }}
                >
                    {[w.form.fields, ...people].flatMap((row, r) =>
                        row.map((cell, c) => (
                            <span
                                key={cell}
                                style={{
                                    background:
                                        r === 0
                                            ? "#eef5ff"
                                            : r === 2 && acts
                                              ? c === now
                                                  ? held
                                                  : "#ffe6b5"
                                              : line,
                                    borderBottom: "3px solid #d5e0f3",
                                    borderRight: "3px solid #d5e0f3",
                                    fontWeight: r === 0 ? 700 : 500,
                                    padding: "24px 20px",
                                }}
                            >
                                {cell}
                            </span>
                        )),
                    )}
                </div>
            </Win>
            <Form
                filled={filled}
                group={
                    1 +
                    interpolate(
                        frame,
                        [browser - 2, browser + 4, browser + 16],
                        [0, 0.22, 0],
                        clamp,
                    )
                }
                lit={now}
                style={{ left: 1100, top: 90, width: 760 }}
                tongue={tongue}
            />
            <Hand press={pressed(frame, at)} x={x} y={y} />
            <div
                style={{
                    bottom: 60,
                    display: "flex",
                    gap: 40,
                    left: 270,
                    position: "absolute",
                    right: 60,
                }}
            >
                {w.thinks.map((name, n) => {
                    const on = n === 0 || acts;
                    return (
                        <div
                            key={name}
                            style={{
                                ...heavy,
                                alignItems: "center",
                                background: n === 0 ? sky : held,
                                borderRadius: 26,
                                color: ink,
                                display: "flex",
                                flex: 1,
                                fontSize: 54,
                                gap: 28,
                                height: 160,
                                justifyContent: "center",
                                opacity: on ? 1 : 0.2,
                                transform: `scale(${on ? 0.9 + land(frame, n === 0 ? 6 : looks) * 0.1 : 0.9})`,
                                whiteSpace: "nowrap",
                            }}
                        >
                            {name}
                            {n === 0 ? (
                                <span style={{ display: "flex", gap: 10 }}>
                                    {[0, 1, 2].map((d) => (
                                        <i
                                            key={d}
                                            style={{
                                                background: ink,
                                                borderRadius: 99,
                                                height: 18,
                                                transform: `translateY(${Math.sin(frame / 3 - d) * 8}px)`,
                                                width: 18,
                                            }}
                                        />
                                    ))}
                                </span>
                            ) : null}
                        </div>
                    );
                })}
            </div>
        </AbsoluteFill>
    );
};

const Asks = ({
    tongue,
    length,
    hits: [send = 0, pay = 0, drop = 0, stops = 0, you = 0],
}: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const pick = stops - 8;
    const ask = stops;
    const deny = Math.min(you + 14, length - 34);
    const done = frame >= deny;
    const asking = frame >= ask;
    const button: CSSProperties = {
        borderRadius: 99,
        fontSize: 46,
        fontWeight: 600,
        padding: "22px 0",
        textAlign: "center",
        width: 190,
    };
    return (
        <AbsoluteFill style={{ background: asking ? held : ink }}>
            <Form
                filled={[99, 99, 99]}
                sending={frame >= pick && !done}
                style={{
                    left: 330,
                    top: 60,
                    transform: `translateY(${(1 - land(frame, 2, true)) * 120}px)`,
                    width: 900,
                }}
                tongue={tongue}
            />
            <div
                style={{
                    display: "grid",
                    gap: 34,
                    left: 1310,
                    position: "absolute",
                    top: 110,
                    width: 480,
                }}
            >
                {w.stops.map((name, n) => {
                    const at = [send, pay, drop][n] ?? 0;
                    return (
                        <div
                            key={name}
                            style={{
                                ...heavy,
                                background: asking ? ink : line,
                                borderRadius: 24,
                                color: asking ? line : ink,
                                fontSize: 70,
                                opacity: frame >= at ? 1 : 0,
                                padding: "34px 44px 40px",
                                transform: `scale(${0.6 + land(frame, at) * 0.4})`,
                                transformOrigin: "0 50%",
                            }}
                        >
                            {name}
                        </div>
                    );
                })}
            </div>
            <div
                style={{
                    alignItems: "center",
                    background: "#1c1a17",
                    border: `7px solid ${done ? mint : ink}`,
                    borderRadius: 110,
                    bottom: 70,
                    display: "flex",
                    fontSize: 50,
                    gap: 34,
                    height: 180,
                    left: 330,
                    padding: "0 44px",
                    position: "absolute",
                    transform: `translateY(${(1 - land(frame, ask)) * 420}px)`,
                    whiteSpace: "nowrap",
                    width: 1400,
                }}
            >
                <i
                    style={{
                        background: done ? mint : held,
                        borderRadius: 99,
                        height: 48,
                        width: 48,
                    }}
                />
                {done ? (
                    w.answer
                ) : (
                    <>
                        <span style={{ lineHeight: 1.25, marginRight: "auto" }}>
                            {w.ask}
                            <br />
                            <small style={{ fontSize: 36, opacity: 0.8 }}>
                                {w.hint}
                            </small>
                        </span>
                        <span style={{ ...button, background: "#3a3a3c" }}>
                            Deny
                        </span>
                        <span
                            style={{ ...button, background: held, color: ink }}
                        >
                            Allow
                        </span>
                    </>
                )}
            </div>
            <Hand
                press={pressed(frame, [pick, deny])}
                x={
                    frame < ask
                        ? between(frame, drop - 6, pick - 2, 1000, 500)
                        : between(frame, ask + 12, deny - 5, 500, 1380)
                }
                y={
                    frame < ask
                        ? between(frame, drop - 6, pick - 2, 420, 645)
                        : between(frame, ask + 12, deny - 5, 645, 925)
                }
            />
        </AbsoluteFill>
    );
};

/** What somebody says in a meeting, and the same in plain words on a small panel that stays on top. */
const Assist = ({ tongue, hits: [meet = 0, plain = 0, reply = 0] }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue].assist;
    const heard = meet + 14;
    const opens = heard + 18;
    const label: CSSProperties = {
        color: sky,
        fontSize: 32,
        fontWeight: 650,
        marginBottom: 12,
    };
    const part = (at: number): CSSProperties => ({
        fontSize: 45,
        fontWeight: 600,
        lineHeight: 1.25,
        opacity: interpolate(frame, [at, at + 6], [0, 1], clamp),
        transform: `translateY(${(1 - land(frame, at, true)) * 40}px)`,
    });
    return (
        <AbsoluteFill style={{ background: court }}>
            <Win
                style={{
                    background: deep,
                    color: line,
                    height: 920,
                    left: 280,
                    position: "absolute",
                    top: 80,
                    width: 1560,
                }}
                title={<span style={{ color: ink }}>{w.meeting}</span>}
            >
                <div
                    style={{
                        display: "grid",
                        gap: 24,
                        gridTemplateColumns: "390px 390px",
                        padding: 32,
                    }}
                >
                    {[sky, held, "#ffffff", "#7f95e8"].map((fill, n) => {
                        const talks = n === 0 && frame >= heard - 6;
                        return (
                            <div
                                key={fill}
                                style={{
                                    alignItems: "center",
                                    background: ink,
                                    border: `7px solid ${talks ? held : ink}`,
                                    borderRadius: 20,
                                    display: "grid",
                                    height: 262,
                                    justifyItems: "center",
                                    overflow: "hidden",
                                }}
                            >
                                <svg
                                    aria-hidden="true"
                                    height={200}
                                    style={{
                                        alignSelf: "end",
                                        transform: `translateY(${talks ? Math.abs(Math.sin(frame / 3)) * -7 : 0}px)`,
                                    }}
                                    viewBox="0 0 100 100"
                                >
                                    <circle
                                        cx="50"
                                        cy="32"
                                        fill={fill}
                                        r="24"
                                    />
                                    <path
                                        d="M8 100a42 38 0 0 1 84 0z"
                                        fill={fill}
                                    />
                                </svg>
                            </div>
                        );
                    })}
                </div>
                <div
                    style={{
                        background: "#0b0f29",
                        bottom: 28,
                        fontSize: 44,
                        fontWeight: 600,
                        left: 32,
                        lineHeight: 1.25,
                        opacity: frame >= heard ? 1 : 0,
                        padding: "22px 30px",
                        position: "absolute",
                        width: 804,
                    }}
                >
                    <span style={{ color: held }}>{w.speaker}</span>
                    <br />
                    {w.heard.split(" ").map((word, n) => (
                        <span
                            key={`${word}-${w.heard.length - n}`}
                            style={{
                                opacity: interpolate(
                                    frame,
                                    [heard + n * 3, heard + n * 3 + 4],
                                    [0, 1],
                                    clamp,
                                ),
                            }}
                        >
                            {word}{" "}
                        </span>
                    ))}
                </div>
            </Win>
            <div
                style={{
                    background: "#14151c",
                    border: `6px solid ${held}`,
                    borderRadius: 34,
                    boxShadow: "0 30px 60px rgb(0 0 0 / 45%)",
                    height: 700,
                    left: 1170,
                    opacity: frame >= opens ? 1 : 0,
                    padding: "36px 40px",
                    position: "absolute",
                    top: 190,
                    transform: `translateX(${(1 - land(frame, opens, true)) * 500}px)`,
                    width: 690,
                }}
            >
                <div
                    style={{
                        alignItems: "center",
                        display: "flex",
                        gap: 18,
                        marginBottom: 40,
                    }}
                >
                    <Mark frame={frame} size={70} />
                    <span style={{ ...heavy, fontSize: 50 }}>Assist</span>
                    <span
                        style={{
                            fontSize: 28,
                            marginLeft: "auto",
                            opacity: 0.75,
                        }}
                    >
                        {w.on}
                    </span>
                </div>
                <div style={part(plain)}>
                    <div style={label}>{w.plainly}</div>
                    {w.plain}
                </div>
                <div style={{ ...part(reply), marginTop: 44 }}>
                    <div style={label}>{w.say}</div>
                    <div
                        style={{
                            background: held,
                            borderRadius: 20,
                            color: ink,
                            padding: "22px 28px",
                        }}
                    >
                        {w.reply}
                    </div>
                </div>
            </div>
        </AbsoluteFill>
    );
};

const End = ({ tongue, hits: [free = 0, ...named] }: Scene) => {
    const frame = useCurrentFrame();
    const systems = [
        ["Windows", ".exe", icons.windows],
        ["Mac", ".dmg", icons.apple],
        ["Linux", ".deb .rpm .AppImage", icons.linux],
    ] as const;
    return (
        <AbsoluteFill
            style={{ background: court, padding: "110px 110px 110px 170px" }}
        >
            <div
                style={{
                    alignItems: "center",
                    display: "flex",
                    gap: 40,
                    transform: `translateY(${(1 - land(frame, (named[0] ?? 0) - 10, true)) * 330}px)`,
                }}
            >
                <Mark frame={frame} size={170} />
                <span style={{ ...heavy, fontSize: 150 }}>Gesit</span>
                <span
                    style={{
                        ...heavy,
                        color: held,
                        fontSize: 56,
                        marginLeft: "auto",
                        transform: `scale(${land(frame, free)})`,
                        transformOrigin: "100% 50%",
                        whiteSpace: "nowrap",
                    }}
                >
                    {words[tongue].free}
                </span>
            </div>
            <div
                style={{
                    display: "grid",
                    gap: 34,
                    gridTemplateColumns: "1fr 1fr 1.2fr",
                    marginTop: 90,
                }}
            >
                {systems.map(([name, files, path], n) => (
                    <div
                        key={name}
                        style={{
                            background: line,
                            borderRadius: 12,
                            color: ink,
                            height: 560,
                            padding: "64px 42px",
                            transform: `translateY(${(1 - land(frame, (named[n] ?? 0) - 4)) * 900}px)`,
                        }}
                    >
                        <svg
                            aria-hidden="true"
                            height={210}
                            viewBox="0 0 24 24"
                        >
                            <path d={path} fill={ink} />
                        </svg>
                        <div style={{ ...heavy, fontSize: 84, marginTop: 40 }}>
                            {name}
                        </div>
                        <div
                            style={{
                                fontSize: 42,
                                fontWeight: 600,
                                marginTop: 18,
                                whiteSpace: "nowrap",
                            }}
                        >
                            {files}
                        </div>
                    </div>
                ))}
            </div>
        </AbsoluteFill>
    );
};

const pictures: Record<Name, (scene: Scene) => ReactNode> = {
    asks: Asks,
    assist: Assist,
    end: End,
    name: Named,
    pain: Pain,
    said: Said,
    work: Work,
};

/** A new scene slides over the old one and stops hard. */
const Enter = ({ children, skip }: { children: ReactNode; skip: boolean }) => {
    const frame = useCurrentFrame();
    const y = skip
        ? 0
        : interpolate(frame, [0, 8], [1080, 0], {
              ...clamp,
              easing: Easing.out(Easing.cubic),
          });
    return (
        <AbsoluteFill style={{ transform: `translateY(${y}px)` }}>
            {children}
        </AbsoluteFill>
    );
};

/** A wall with a circle and steps drawn on it, and a floor. */
export const Room = ({ wall = sky, floor = "#5fb9ee" }) => (
    <AbsoluteFill style={{ background: wall, overflow: "hidden" }}>
        <i
            style={{
                border: "14px solid rgb(255 255 255 / 55%)",
                borderRadius: 999,
                height: 900,
                left: -190,
                position: "absolute",
                top: 110,
                width: 900,
            }}
        />
        <i
            style={{
                background: floor,
                borderTop: `10px solid ${line}`,
                bottom: 0,
                height: "15%",
                left: 0,
                position: "absolute",
                right: 0,
            }}
        />
    </AbsoluteFill>
);

const Sounds = ({ tongue, part }: { tongue: Tongue; part?: Part }) => {
    const total = Math.round(seconds(tongue) * fps);
    const said = scenes(tongue).map(({ from, name, to, voice }) => ({
        at: Math.round(voice * fps),
        from: Math.round(from * fps),
        length: Math.round((to - from) * fps),
        name,
    }));
    const spoken = (frame: number) =>
        said.some(({ at, length }) => frame >= at && frame < at + length);
    return (
        <>
            {part === "music"
                ? null
                : said.map(({ at, from, length, name }) => (
                      <Sequence durationInFrames={length} from={at} key={name}>
                          <Audio
                              src={staticFile(`voice-${tongue}.mp3`)}
                              startFrom={from}
                          />
                      </Sequence>
                  ))}
            {part === "voice" ? null : (
                <Audio
                    src={staticFile("music.mp3")}
                    volume={(frame) =>
                        duck(frame, spoken, 0.175, 0.3) *
                        interpolate(
                            frame,
                            [0, 8, total - 34, total - 1],
                            [0, 1, 1, 0],
                            clamp,
                        )
                    }
                />
            )}
        </>
    );
};

export const Film = ({ tongue, part }: { tongue: Tongue; part?: Part }) =>
    part ? (
        <Sounds part={part} tongue={tongue} />
    ) : (
        <Pictures tongue={tongue} />
    );

const Pictures = ({ tongue }: { tongue: Tongue }) => {
    const frame = useCurrentFrame();
    const all = scenes(tongue);
    const { look, near } = director(tongue, frame);
    const last = all.at(-1)?.start ?? 0;
    return (
        <AbsoluteFill
            style={{
                background: sky,
                color: line,
                fontFamily: "Atkinson, sans-serif",
            }}
        >
            <style>{fonts}</style>
            <Room />
            <div
                style={{
                    border: `16px solid ${ink}`,
                    borderRadius: 40,
                    height: 807,
                    left: 476,
                    overflow: "hidden",
                    position: "absolute",
                    top: 64,
                    width: 1410,
                }}
            >
                <div
                    style={{
                        background: ink,
                        height: 1080,
                        position: "relative",
                        transform: `scale(${1378 / 1920})`,
                        transformOrigin: "0 0",
                        width: 1920,
                    }}
                >
                    {all.map((scene, n) => {
                        const Picture = pictures[scene.name];
                        const from = Math.round(scene.start * fps);
                        const length =
                            Math.round((scene.start + scene.length) * fps) -
                            from;
                        // The scene stays under the next one while that slides in.
                        return (
                            <Sequence
                                durationInFrames={
                                    length + (n < all.length - 1 ? 9 : 0)
                                }
                                from={from}
                                key={scene.name}
                            >
                                <Enter skip={n === 0}>
                                    <Picture
                                        hits={scene.hits}
                                        length={length}
                                        tongue={tongue}
                                    />
                                </Enter>
                            </Sequence>
                        );
                    })}
                </div>
            </div>
            <div style={{ left: -160, position: "absolute", top: 0 }}>
                <Host height={1080} look={look} near={near} width={960} />
            </div>
            <Sounds tongue={tongue} />
            <div
                style={{
                    bottom: 26,
                    color: ink,
                    display: "flex",
                    fontSize: 24,
                    fontWeight: 600,
                    gap: 40,
                    justifyContent: "space-between",
                    left: 560,
                    position: "absolute",
                    right: 40,
                    whiteSpace: "nowrap",
                }}
            >
                <span>{words[tongue].mark}</span>
                {frame >= last * fps ? <span>{words[tongue].note}</span> : null}
            </div>
        </AbsoluteFill>
    );
};
