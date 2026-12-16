/** What the mouth does at each moment, from the sounds found in the recording (`sounds.json`, see AGENTS.md). */
import type { Tongue } from "./script";
import heard from "./sounds.json";

/** The web films' recordings and the X film's. */
export type Recording = Tongue | "x";

export interface Mouth {
    /** 0 is closed, 1 is a wide "a". */
    open: number;
    /** 1 is at rest; "i" pulls it wider, "u" makes it small. */
    wide: number;
    /** How far the upper teeth show, 0 to 1. */
    teeth: number;
    tongue: number;
}

const shape = (open: number, wide: number, teeth = 0.5, tongue = 0.3) => ({
    open,
    teeth,
    tongue,
    wide,
});
const rest = shape(0, 1);
const small = shape(0.2, 1, 0.8, 0.2);
const tip = shape(0.26, 1, 0.5, 0.9);
const shapes: Record<string, Mouth> = {
    a: shape(1, 1.02, 0.5, 0.5),
    b: rest,
    c: shape(0.26, 0.8, 1, 0.2),
    d: tip,
    e: shape(0.58, 1.14, 0.6, 0.5),
    f: shape(0.12, 0.92, 1, 0),
    g: small,
    h: shape(0.36, 1),
    i: shape(0.34, 1.24, 0.9, 0.3),
    j: shape(0.26, 0.8, 1, 0.2),
    k: small,
    l: tip,
    m: rest,
    n: tip,
    o: shape(0.66, 0.66, 0.2, 0.4),
    p: rest,
    r: shape(0.28, 0.82, 0.5, 0.4),
    s: shape(0.15, 1.08, 1, 0),
    t: tip,
    u: shape(0.32, 0.48, 0, 0.2),
    v: shape(0.12, 0.92, 1, 0),
    w: shape(0.22, 0.44, 0, 0.1),
    y: shape(0.28, 1.16, 0.8, 0.3),
    z: shape(0.15, 1.08, 1, 0),
};
const lips = "bmp";

interface Sound {
    at: number;
    to: number;
    name: string;
}
const read = (tongue: Recording): Sound[] =>
    heard[tongue].sounds.map(([name, at, last], n, all) => {
        const next = Number(all[n + 1]?.[1] ?? Number(at) + 0.3);
        // A vowel is held until the next sound; a word's end lets go sooner.
        const held = "aiueo".includes(String(name)) ? 0.32 : 0.13;
        return {
            at: Number(at) - 0.03,
            name: String(name),
            to: Math.min(next - 0.03, Number(at) + held + (last ? 0.04 : 0)),
        };
    });
const sounds = { en: read("en"), id: read("id"), x: read("x") };

const around = [-0.06, -0.045, -0.03, -0.015, 0, 0.015, 0.03, 0.045, 0.06];

/** The mouth at a second of the recording. Neighbouring sounds blend, but lips that must meet do meet. */
export const mouthAt = (tongue: Recording, at: number): Mouth => {
    const sum = { open: 0, teeth: 0, tongue: 0, wide: 0 };
    let weights = 0;
    for (const d of around) {
        const sound = sounds[tongue].find(
            (s) => at + d >= s.at && at + d < s.to,
        );
        const target = (sound && shapes[sound.name]) ?? rest;
        const weight = Math.exp(-((d / 0.032) ** 2));
        weights += weight;
        for (const key of ["open", "teeth", "tongue", "wide"] as const)
            sum[key] += target[key] * weight;
    }
    for (const key of ["open", "teeth", "tongue", "wide"] as const)
        sum[key] /= weights;
    const shut = sounds[tongue].some(
        (s) =>
            lips.includes(s.name) &&
            at >= s.at - 0.005 &&
            at < Math.max(s.at + 0.05, Math.min(s.to, s.at + 0.08)),
    );
    const loud = loudness(tongue, at);
    return { ...sum, open: shut ? 0 : sum.open * (0.6 + 0.4 * loud) };
};

/** 0 to 1, every 30 ms of the recording. */
export const loudness = (tongue: Recording, at: number) =>
    heard[tongue].loud[Math.round(at / 0.03)] ?? 0;
