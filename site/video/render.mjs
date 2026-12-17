/**
 * Renders the two spoken films and the short one for timelines (`x`) into ./out. `node render.mjs id 30,200` draws only those frames as pictures.
 * `node render.mjs levels` writes the voice and the music of each film on their own, to measure them.
 * A whole render takes a few minutes; `bun run render` keeps it under a memory limit.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { bundle } from "@remotion/bundler";
import {
    renderMedia,
    renderStill,
    selectComposition,
} from "@remotion/renderer";

const here = import.meta.dirname;
const out = join(here, "out");
const [, , only, frames] = process.argv;
const sounds = only === "levels";
const browser = process.env.CHROME
    ? {
          // The narrator is drawn with WebGL.
          chromiumOptions: { gl: "angle-egl" },
          browserExecutable: process.env.CHROME,
          chromeMode: "chrome-for-testing",
      }
    : {};

/** Integrated loudness (LUFS) and true peak (dB) of a file. */
const loudness = (file) => {
    const { stderr } = spawnSync(
        "ffmpeg",
        [
            ...["-hide_banner", "-nostats", "-i", file, "-vn"],
            ...["-af", "ebur128=peak=true:framelog=quiet", "-f", "null", "-"],
        ],
        { encoding: "utf8" },
    );
    const last = (pattern) => Number([...stderr.matchAll(pattern)].at(-1)?.[1]);
    return { loud: last(/ I: +(\S+)/g), peak: last(/Peak: +(\S+)/g) };
};

await mkdir(out, { recursive: true });
const serveUrl = await bundle({ entryPoint: join(here, "src/index.ts") });
for (const id of only && !sounds ? [only] : ["id", "en", "x"]) {
    const composition = await selectComposition({ id, serveUrl, ...browser });
    const still = (frame, output) =>
        renderStill({
            composition,
            frame,
            imageFormat: "png",
            output,
            serveUrl,
            ...browser,
        });
    if (sounds) {
        for (const part of ["voice", "music"])
            await renderMedia({
                codec: "wav",
                composition: {
                    ...composition,
                    props: { ...composition.props, part },
                },
                inputProps: { part },
                outputLocation: join(out, `${id}-${part}.wav`),
                serveUrl,
                ...browser,
            });
        continue;
    }
    if (frames) {
        for (const frame of frames.split(","))
            await still(Number(frame), join(out, `${id}-${frame}.png`));
        continue;
    }
    await renderMedia({
        audioBitrate: "192k",
        codec: "h264",
        colorSpace: "bt709",
        composition,
        crf: 20,
        outputLocation: join(out, `${id}-raw.mp4`),
        pixelFormat: "yuv420p",
        serveUrl,
        ...browser,
    });
    // One fixed gain for the whole film: anything that follows the loudness would pump. Then a smaller picture, and the
    // index first so a player can start at once.
    const raw = loudness(join(out, `${id}-raw.mp4`));
    const gain = Math.min(-15.5 - raw.loud, -1.3 - raw.peak);
    execFileSync("ffmpeg", [
        ...["-v", "error", "-y", "-i", join(out, `${id}-raw.mp4`)],
        ...["-af", `volume=${gain.toFixed(2)}dB`, "-ar", "48000"],
        ...["-c:v", "libx264", "-preset", "slower", "-crf", "24"],
        ...["-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k"],
        ...["-movflags", "+faststart", join(out, `${id}.mp4`)],
    ]);
    console.log(`${id}: ${composition.durationInFrames / composition.fps} s`);
}
