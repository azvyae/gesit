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
    title: string;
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
}

/** A dozen clicks: every press opens another window. */
const Pain = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const first = 16;
    const step = (length - first - 22) / w.windows.length;
    const moments = w.windows.map((_, n) => Math.round(first + n * step));
    const spot = (n: number) => ({
        x: 150 + ((n * 397) % 1010),
        y: 120 + ((n * 211) % 520),
    });
    const count = moments.filter((at) => frame >= at).length;
    const to = Math.min(count, w.windows.length - 1);
    const from = Math.max(0, to - 1);
    const start = count === 0 ? 0 : (moments[count - 1] ?? 0);
    const end = moments[to] ?? length;
    const x = between(frame, start + 2, end - 2, spot(from).x, spot(to).x);
    const y = between(frame, start + 2, end - 2, spot(from).y, spot(to).y);
    return (
        <AbsoluteFill style={{ background: ink }}>
            {w.windows.map((title, n) => {
                const at = moments[n] ?? 0;
                if (frame < at) return null;
                const grown = land(frame, at);
                return (
                    <Win
                        key={title}
                        style={{
                            border: `5px solid ${ink}`,
                            height: 300,
                            left: spot(n).x - 60,
                            position: "absolute",
                            top: spot(n).y - 40,
                            transform: `scale(${0.6 + grown * 0.4})`,
                            width: 520,
                        }}
                        title={title}
                    >
                        <div style={{ display: "grid", gap: 20, padding: 28 }}>
                            {[88, 64, 76].map((wide) => (
                                <i
                                    key={wide}
                                    style={{
                                        background:
                                            wide === 64 ? held : "#cfe6dc",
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
            <Hand press={pressed(frame, moments)} x={x + 120} y={y + 90} />
            <div
                style={{
                    ...heavy,
                    alignItems: "baseline",
                    background: held,
                    bottom: 70,
                    color: ink,
                    display: "flex",
                    fontSize: 72,
                    gap: 22,
                    padding: "18px 40px 22px",
                    position: "absolute",
                    right: 80,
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

const Named = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const second = Math.round(length * 0.64);
    return (
        <Centre style={{ background: court, gap: 40 }}>
            <div
                style={{
                    alignItems: "center",
                    display: "flex",
                    gap: 60,
                    transform: `translateY(${(1 - land(frame, 4)) * 160}px)`,
                }}
            >
                <Mark frame={frame} size={300} />
                <span style={{ ...heavy, fontSize: 270 }}>Gesit</span>
            </div>
            <div
                style={{
                    ...heavy,
                    color: held,
                    fontSize: 92,
                    opacity: frame >= second ? 1 : 0,
                    transform: `translateY(${(1 - land(frame, second)) * 70}px)`,
                }}
            >
                {words[tongue].say}
            </div>
        </Centre>
    );
};

const Said = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const text = words[tongue].said;
    const bars = Array.from({ length: 41 }, (_, n) => {
        const near = 1 - Math.abs(n - 20) / 24;
        const talk = interpolate(
            frame,
            [4, 10, length - 18, length - 8],
            [0.1, 1, 1, 0.1],
            clamp,
        );
        const wave = Math.abs(
            Math.sin(frame / 2.7 + n * 1.7) * Math.cos(frame / 5 + n * 0.6),
        );
        return { height: 18 + wave * near * talk * 270, id: n };
    });
    return (
        <Centre style={{ background: court, gap: 90 }}>
            <div
                style={{
                    alignItems: "center",
                    display: "flex",
                    gap: 16,
                    height: 300,
                }}
            >
                {bars.map(({ height, id }) => (
                    <i
                        key={id}
                        style={{
                            background: mint,
                            borderRadius: 20,
                            height,
                            width: 18,
                        }}
                    />
                ))}
            </div>
            <Pill
                each={(length - 34) / text.split(" ").length}
                frame={frame}
                start={8}
                style={{
                    fontSize: 60,
                    transform: `translateY(${(1 - land(frame, 2)) * 260}px)`,
                }}
                text={text}
            />
        </Centre>
    );
};

const keys = "789+456-123x0.C=".split("");
const Work = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const open = Math.round(length * 0.24);
    const typing = Math.round(length * 0.42);
    const answer = Math.round(length * 0.75);
    const typed = "128+64".split("");
    const gap = (answer - typing - 16) / typed.length;
    const at = (n: number) => typing + n * gap;
    const shown = typed.filter((_, n) => frame >= at(n)).join("");
    const done = frame >= answer;
    const win = { left: 660, top: 90, width: 600 };
    return (
        <AbsoluteFill style={{ background: ink }}>
            <div
                style={{
                    border: `10px solid ${mint}`,
                    inset: 40,
                    opacity: interpolate(
                        frame,
                        [6, 12, open - 4, open + 4],
                        [0, 1, 1, 0],
                        clamp,
                    ),
                    position: "absolute",
                }}
            />
            <Win
                style={{
                    ...win,
                    opacity: frame >= open ? 1 : 0,
                    position: "absolute",
                    transform: `scale(${0.6 + land(frame, open) * 0.4})`,
                }}
                title={w.app}
            >
                <div
                    style={{
                        ...heavy,
                        background: done ? held : "transparent",
                        fontSize: 112,
                        fontVariantNumeric: "tabular-nums",
                        letterSpacing: 0,
                        padding: "28px 36px",
                        textAlign: "right",
                        transform: `scale(${done ? 0.92 + land(frame, answer) * 0.08 : 1})`,
                        transformOrigin: "100% 50%",
                    }}
                >
                    {done ? "192" : shown || "0"}
                </div>
                <div
                    style={{
                        display: "grid",
                        gap: 14,
                        gridTemplateColumns: "repeat(4, 1fr)",
                        padding: 30,
                    }}
                >
                    {keys.map((key) => {
                        const lit =
                            typed.some(
                                (name, n) =>
                                    name === key &&
                                    frame >= at(n) &&
                                    frame < at(n) + 6,
                            ) ||
                            (key === "=" &&
                                frame >= answer - 2 &&
                                frame < answer + 8);
                        return (
                            <b
                                key={key}
                                style={{
                                    background: lit
                                        ? held
                                        : key === "="
                                          ? court
                                          : deep,
                                    borderRadius: 12,
                                    color: lit ? ink : line,
                                    fontFamily: display,
                                    fontSize: 44,
                                    padding: "22px 0",
                                    textAlign: "center",
                                }}
                            >
                                {key}
                            </b>
                        );
                    })}
                </div>
            </Win>
            <Hand
                press={pressed(frame, [answer])}
                x={between(frame, open, answer - 6, 300, 1180)}
                y={between(frame, open, answer - 6, 700, 720)}
            />
            <Centre style={{ justifyContent: "flex-end", paddingBottom: 60 }}>
                <Pill each={0} frame={frame} start={-20} text={w.said} />
            </Centre>
        </AbsoluteFill>
    );
};

const Asks = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const pick = Math.round(length * 0.22);
    const ask = Math.round(length * 0.47);
    const deny = Math.round(length * 0.82);
    const done = frame >= deny;
    const button: CSSProperties = {
        borderRadius: 99,
        fontSize: 46,
        fontWeight: 600,
        padding: "22px 46px",
    };
    return (
        <AbsoluteFill style={{ background: frame >= ask ? held : ink }}>
            <Win
                style={{
                    left: 560,
                    position: "absolute",
                    top: 110,
                    transform: `translateY(${(1 - land(frame, 2, true)) * 120}px)`,
                    width: 800,
                }}
                title={w.filesTitle}
            >
                <div style={{ padding: 22 }}>
                    {w.files.map((name, n) => (
                        <div
                            key={name}
                            style={{
                                alignItems: "center",
                                background:
                                    n === 0 && frame >= pick
                                        ? done
                                            ? mint
                                            : held
                                        : "transparent",
                                borderRadius: 12,
                                display: "flex",
                                fontSize: 44,
                                gap: 28,
                                padding: "20px 26px",
                            }}
                        >
                            <i
                                style={{
                                    background: court,
                                    borderRadius: 7,
                                    height: 42,
                                    width: 52,
                                }}
                            />
                            {name}
                        </div>
                    ))}
                </div>
            </Win>
            <Centre style={{ justifyContent: "flex-end", paddingBottom: 110 }}>
                <div
                    style={{
                        alignItems: "center",
                        background: "#1c1a17",
                        border: `7px solid ${done ? mint : frame >= ask ? ink : held}`,
                        borderRadius: 110,
                        display: "flex",
                        fontSize: 50,
                        gap: 34,
                        minHeight: 160,
                        padding: "24px 40px",
                        transform: `translateY(${(1 - land(frame, ask)) * 420}px)`,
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
                        <span style={{ paddingRight: 24 }}>{w.answer}</span>
                    ) : (
                        <>
                            <span style={{ lineHeight: 1.25 }}>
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
            </Centre>
            <Hand
                press={pressed(frame, [pick, deny])}
                x={
                    frame < ask
                        ? between(frame, 2, pick - 2, 300, 880)
                        : between(
                              frame,
                              ask + 14,
                              deny - 6,
                              880,
                              tongue === "id" ? 1215 : 1275,
                          )
                }
                y={
                    frame < ask
                        ? between(frame, 2, pick - 2, 800, 250)
                        : between(frame, ask + 14, deny - 6, 250, 890)
                }
            />
        </AbsoluteFill>
    );
};

const Own = ({ tongue, length }: Scene) => {
    const frame = useCurrentFrame();
    const w = words[tongue];
    const send = Math.round(length * 0.5);
    const turn = Math.round((length - send - 18) / 3);
    const at = (n: number) => send + n * turn;
    const picked = [2, 1, 0].find((n) => frame >= at(n) + 10) ?? -1;
    const current = Math.max(0, Math.min(2, Math.floor((frame - send) / turn)));
    const fly = frame - at(current);
    const title: CSSProperties = { ...heavy, fontSize: 64, marginBottom: 50 };
    return (
        <AbsoluteFill style={{ background: ink }}>
            <AbsoluteFill
                style={{
                    background: deep,
                    borderRight: `10px dashed ${line}`,
                    padding: "170px 90px 0 170px",
                    width: 960,
                }}
            >
                <div style={title}>{w.here}</div>
                <div
                    style={{
                        alignItems: "center",
                        display: "flex",
                        gap: 14,
                        height: 230,
                    }}
                >
                    {Array.from({ length: 22 }, (_, n) => n).map((n) => {
                        const talk = interpolate(
                            frame,
                            [4, 10, send * 0.7, send * 0.9],
                            [0.1, 1, 1, 0.08],
                            clamp,
                        );
                        const wave = Math.abs(
                            Math.sin(frame / 2.7 + n * 1.9) *
                                Math.cos(frame / 5 + n),
                        );
                        return (
                            <i
                                key={n}
                                style={{
                                    background: mint,
                                    borderRadius: 20,
                                    flex: 1,
                                    height: 16 + wave * talk * 214,
                                }}
                            />
                        );
                    })}
                </div>
                <div
                    style={{
                        background: line,
                        borderRadius: 12,
                        color: ink,
                        fontSize: 56,
                        fontWeight: 650,
                        marginTop: 50,
                        padding: "34px 40px",
                    }}
                >
                    {w.typed.split(" ").map((word, n) => (
                        <span
                            key={word}
                            style={{
                                opacity: interpolate(
                                    frame,
                                    [
                                        send * 0.35 + n * 7,
                                        send * 0.35 + n * 7 + 5,
                                    ],
                                    [0.1, 1],
                                    clamp,
                                ),
                            }}
                        >
                            {word}{" "}
                        </span>
                    ))}
                </div>
            </AbsoluteFill>
            <div
                style={{
                    left: 1110,
                    position: "absolute",
                    top: 170,
                    width: 700,
                }}
            >
                <div style={title}>{w.there}</div>
                {w.models.map((name, n) => (
                    <div
                        key={name}
                        style={{
                            background: picked === n ? sky : "transparent",
                            border: `6px solid ${picked === n ? sky : line}`,
                            borderRadius: 12,
                            color: picked === n ? ink : line,
                            fontSize: 52,
                            fontWeight: 600,
                            marginBottom: 34,
                            padding: "32px 38px",
                            transform: `scale(${picked === n ? 0.94 + land(frame, at(n) + 10) * 0.06 : 1})`,
                        }}
                    >
                        {name}
                    </div>
                ))}
            </div>
            {frame >= send && fly < 11 ? (
                <i
                    style={{
                        background: held,
                        borderRadius: 10,
                        height: 56,
                        left: between(fly, 0, 10, 820, 1090),
                        position: "absolute",
                        top: between(fly, 0, 10, 680, 398 + current * 177),
                        width: 78,
                    }}
                />
            ) : null}
        </AbsoluteFill>
    );
};

const End = ({ tongue, length }: Scene) => {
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
                    transform: `translateY(${(1 - land(frame, Math.round(length * 0.35), true)) * 330}px)`,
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
                        transform: `scale(${land(frame, Math.round(length * 0.14))})`,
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
                            transform: `translateY(${(1 - land(frame, Math.round(length * 0.38) + n * 14)) * 900}px)`,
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
    end: End,
    name: Named,
    own: Own,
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

export const Film = ({ tongue }: { tongue: Tongue }) => {
    const frame = useCurrentFrame();
    const total = Math.round(seconds(tongue) * fps);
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
                                    <Picture length={length} tongue={tongue} />
                                </Enter>
                            </Sequence>
                        );
                    })}
                </div>
            </div>
            <div style={{ left: -160, position: "absolute", top: 0 }}>
                <Host height={1080} look={look} near={near} width={960} />
            </div>
            {all.map((scene) => (
                <Sequence
                    durationInFrames={Math.round((scene.to - scene.from) * fps)}
                    from={Math.round(scene.voice * fps)}
                    key={`voice-${scene.name}`}
                >
                    <Audio
                        src={staticFile(`voice-${tongue}.mp3`)}
                        startFrom={Math.round(scene.from * fps)}
                    />
                </Sequence>
            ))}
            <Audio
                src={staticFile("music.mp3")}
                volume={(frame) =>
                    interpolate(
                        frame,
                        [0, 12, total - 60, total - 25, total - 1],
                        [0, 0.28, 0.28, 0.5, 0],
                        clamp,
                    )
                }
            />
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
