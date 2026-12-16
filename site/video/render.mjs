/**
 * Renders the two spoken films and the short one for timelines (`x`) into ./out. `node render.mjs id 30,200` draws only those frames as pictures.
 * A whole render takes a few minutes; `bun run render` keeps it under a memory limit.
 */
import { execFileSync } from "node:child_process";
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
const browser = process.env.CHROME
    ? {
          // The narrator is drawn with WebGL.
          chromiumOptions: { gl: "angle-egl" },
          browserExecutable: process.env.CHROME,
          chromeMode: "chrome-for-testing",
      }
    : {};

await mkdir(out, { recursive: true });
const serveUrl = await bundle({ entryPoint: join(here, "src/index.ts") });
for (const id of only ? [only] : ["id", "en", "x"]) {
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
    // Web loudness, a smaller picture, and the index first so a player can start at once.
    execFileSync("ffmpeg", [
        ...["-v", "error", "-y", "-i", join(out, `${id}-raw.mp4`)],
        ...["-af", "loudnorm=I=-15:TP=-1.5:LRA=9", "-ar", "48000"],
        ...["-c:v", "libx264", "-preset", "slower", "-crf", "24"],
        ...["-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k"],
        ...["-movflags", "+faststart", join(out, `${id}.mp4`)],
    ]);
    console.log(`${id}: ${composition.durationInFrames / composition.fps} s`);
}
