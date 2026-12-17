/** How loud the music is under the narrator. The voice files are never changed here; AGENTS.md has the numbers. */

/** Frames the music takes to step back or come up, and how long before a word it is down already. */
const reach = 5;
const around = Array.from({ length: reach * 2 + 1 }, (_, n) => n - reach);

export const duck = (
    frame: number,
    spoken: (frame: number) => boolean,
    under: number,
    between: number,
) =>
    around.reduce((sum, d) => {
        // Short gaps stay down, so the music does not pump.
        const near = around.some((e) => spoken(frame + d + e));
        return sum + (near ? under : between);
    }, 0) / around.length;

/** A film can be rendered as one of its two sounds alone, to measure them (`bun run render levels`). */
export type Part = "voice" | "music";
