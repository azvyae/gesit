/** What the narrator does in each scene: where she looks, how she feels, what her hands say. */
import { spring } from "remotion";
import type { Look } from "./host";
import { fps, type Name, scenes, type Tongue } from "./script";
import { loudness, mouthAt } from "./voice";

/** The parts of a look that a scene sets; the rest follows from time and voice. */
export interface Pose
    extends Omit<Look, "mouth" | "squash" | "body" | "point"> {
    near: number;
    turn: number;
    point?: Look["point"];
}

export const calm: Pose = {
    brow: 0.1,
    eyes: 1,
    gaze: [0, 0],
    head: [0, 0, 0],
    left: [0.25, 0.1, 0.15],
    near: 0,
    right: [0.25, 0.1, 0.15],
    slant: 0,
    smile: 0.7,
    turn: 0,
};

/** Each scene as poses, with the part of the scene at which each begins. */
const parts: Record<Name, readonly (readonly [number, Pose])[]> = {
    pain: [
        [
            0,
            {
                ...calm,
                brow: 0.5,
                gaze: [0.7, 0],
                head: [0.28, 0, 0.04],
                slant: 0.9,
                smile: -0.3,
                turn: 0.12,
            },
        ],
        [
            0.42,
            {
                ...calm,
                brow: 0.6,
                head: [0, -0.04, 0.1],
                left: [0.75, 0.7, 1.5],
                right: [0.75, 0.7, 1.5],
                slant: 1,
                smile: -0.45,
            },
        ],
    ],
    name: [
        [
            0,
            {
                ...calm,
                brow: 0.9,
                left: [1.35, 0.3, 0.25],
                near: 0.28,
                smile: 1,
                turn: 0.1,
            },
        ],
        [
            0.62,
            {
                ...calm,
                brow: 0.5,
                gaze: [0, 0],
                head: [0, 0.02, -0.1],
                near: 0.28,
                right: [0.5, 1.1, 1.7],
                smile: 1,
            },
        ],
    ],
    said: [
        [
            0,
            { ...calm, brow: 0.3, head: [0.1, 0, 0.06], left: [0.6, 0.9, 1.2] },
        ],
        [
            0.4,
            {
                ...calm,
                brow: 0.5,
                gaze: [0.6, -0.1],
                head: [0.3, 0, 0],
                left: [1.3, 0.3, 0.15],
                point: "left",
                turn: 0.12,
            },
        ],
    ],
    work: [
        [
            0,
            {
                ...calm,
                gaze: [0.8, 0],
                head: [0.4, 0, -0.03],
                left: [1.5, 0.3, 0.1],
                point: "left",
                turn: 0.16,
            },
        ],
        [
            0.4,
            {
                ...calm,
                brow: 0.3,
                head: [0.05, 0, 0.05],
                left: [0.5, 0.8, 1.3],
            },
        ],
        [
            0.72,
            {
                ...calm,
                brow: 1,
                head: [0.08, -0.06, -0.06],
                left: [1.75, 0.3, 0.5],
                right: [1.75, 0.3, 0.5],
                smile: 1,
            },
        ],
    ],
    asks: [
        [
            0,
            {
                ...calm,
                brow: -0.2,
                gaze: [0.5, 0],
                head: [0.2, 0, 0],
                slant: 0.4,
                smile: 0.1,
                turn: 0.1,
            },
        ],
        [
            0.46,
            {
                ...calm,
                brow: 0.2,
                head: [0, 0.03, 0],
                left: [1.15, 1.1, 1.25],
                right: [0.3, 0.2, 0.4],
                slant: -0.55,
                smile: 0.1,
            },
        ],
        [
            0.76,
            {
                ...calm,
                brow: 0.6,
                head: [0.12, 0, -0.08],
                left: [1.1, 0.3, 0.3],
                smile: 0.9,
                turn: 0.1,
            },
        ],
    ],
    assist: [
        [0, { ...calm, brow: 0.3, head: [0, 0, 0.06], right: [0.5, 1.1, 1.6] }],
        [
            0.48,
            {
                ...calm,
                brow: 0.5,
                gaze: [0.6, 0],
                head: [0.28, 0, 0],
                left: [1.4, 0.3, 0.15],
                point: "left",
                smile: 0.8,
                turn: 0.12,
            },
        ],
    ],
    end: [
        [
            0,
            {
                ...calm,
                brow: 0.6,
                left: [0.75, 0.8, 1.4],
                right: [0.75, 0.8, 1.4],
                smile: 1,
            },
        ],
        [
            0.38,
            {
                ...calm,
                brow: 0.5,
                gaze: [0.4, -0.2],
                head: [0.2, 0.03, 0],
                left: [1.2, 0.3, 0.1],
                point: "left",
                smile: 1,
                turn: 0.1,
            },
        ],
        [
            0.74,
            {
                ...calm,
                brow: 0.8,
                head: [0, 0, 0.1],
                near: 0,
                right: [1.75, 0.3, 0.55],
                smile: 1,
            },
        ],
    ],
};

const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const mixAll = <T extends readonly number[]>(a: T, b: T, t: number) =>
    a.map((v, n) => mix(v, b[n] ?? 0, t)) as unknown as T;
export const blend = (a: Pose, b: Pose, t: number): Pose => ({
    brow: mix(a.brow, b.brow, t),
    eyes: mix(a.eyes, b.eyes, t),
    gaze: mixAll(a.gaze, b.gaze, t),
    head: mixAll(a.head, b.head, t),
    left: mixAll(a.left, b.left, t),
    near: mix(a.near, b.near, t),
    point: b.point,
    right: mixAll(a.right, b.right, t),
    slant: mix(a.slant, b.slant, t),
    smile: mix(a.smile, b.smile, t),
    turn: mix(a.turn, b.turn, t),
});

/** Eyes shut for a moment every few seconds, unevenly. */
export const blink = (frame: number) => {
    const at = (frame * 0.97 + Math.floor(frame / 211) * 23) % 89;
    return at < 5 ? [0.35, 0, 0, 0.3, 0.75][Math.floor(at)] : 1;
};

export const director = (
    tongue: Tongue,
    frame: number,
): { look: Look; near: number } => {
    const all = scenes(tongue);
    const second = frame / fps;
    const moves = all.flatMap(({ length, name, start }) =>
        parts[name].map(([part, pose]) => ({
            at: Math.round((start + length * part) * fps),
            pose,
        })),
    );
    let pose = calm;
    for (const move of moves) {
        if (move.at > frame) break;
        const t = spring({
            config: { damping: 15, mass: 0.7, stiffness: 120 },
            fps,
            frame: frame - move.at + 3,
        });
        pose = blend(pose, move.pose, t);
    }
    const line = all.find(
        ({ from, to, voice }) => second >= voice && second < voice + to - from,
    );
    const at = line ? line.from + second - line.voice : 0;
    // A nod and a small hop of the body with the louder syllables.
    const loud = line
        ? [-2, -1, 0, 1, 2].reduce(
              (sum, d) => sum + loudness(tongue, at + d * 0.03),
              0,
          ) / 5
        : 0;
    const waving = pose.right[0] > 1.6 && pose.left[0] < 1;
    const { near, turn, ...rest } = pose;
    return {
        look: {
            ...rest,
            body: [0, Math.sin(second * 1.3) * 0.015, turn],
            brow: Math.min(0.9, pose.brow + loud * 0.25),
            eyes: pose.eyes * (blink(frame) ?? 1),
            head: [
                pose.head[0] + Math.sin(second * 0.9) * 0.04,
                pose.head[1] - loud * 0.07,
                pose.head[2] + Math.sin(second * 1.7) * 0.03,
            ],
            left: [pose.left[0] + loud * 0.07, pose.left[1], pose.left[2]],
            mouth: line
                ? mouthAt(tongue, at)
                : { open: 0, teeth: 0.5, tongue: 0.3, wide: 1 },
            right: [
                pose.right[0] + loud * 0.05,
                pose.right[1],
                pose.right[2] + (waving ? Math.sin(second * 13) * 0.35 : 0),
            ],
            squash: Math.sin(second * 2.6) * 0.12 - loud * 0.1,
        },
        near,
    };
};
