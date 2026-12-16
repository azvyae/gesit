/**
 * Renders both films and their posters into ./out. `node render.mjs id 30,200` draws only those frames as pictures.
 * A whole render takes a few minutes; `bun run render` keeps it under a memory limit.
 */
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
          browserExecutable: process.env.CHROME,
          chromeMode: "chrome-for-testing",
      }
    : {};

await mkdir(out, { recursive: true });
const serveUrl = await bundle({ entryPoint: join(here, "src/index.ts") });
for (const id of only ? [only] : ["id", "en"]) {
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
        composition,
        crf: 20,
        outputLocation: join(out, `${id}.mp4`),
        serveUrl,
        ...browser,
    });
    console.log(`${id}: ${composition.durationInFrames / composition.fps} s`);
}
