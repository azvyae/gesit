/** Lets Bun's bundler read Svelte files, for the browser or for writing HTML while building. */
import { join } from "node:path";
import type { BunPlugin } from "bun";
import { compile, compileModule } from "svelte/compiler";

export const svelte = (generate: "client" | "server"): BunPlugin => ({
    name: "svelte",
    setup(build) {
        build.onLoad({ filter: /\.svelte$/ }, async ({ path }) => ({
            contents: compile(await Bun.file(path).text(), {
                css: "external",
                filename: path,
                generate,
            }).js.code,
            loader: "js",
        }));
        build.onLoad({ filter: /\.svelte\.js$/ }, async ({ path }) => ({
            contents: compileModule(await Bun.file(path).text(), {
                filename: path,
                generate,
            }).js.code,
            loader: "js",
        }));
    },
});

/** Returns a function that writes a component of `src/islands` as HTML. */
export const writer = async <Props extends Record<string, unknown>>(
    name: string,
) => {
    const folder = join(import.meta.dir, "../node_modules/.cache/islands");
    const entry = join(folder, `${name}.entry.ts`);
    await Bun.write(
        entry,
        `import { render } from "svelte/server";
import Island from ${JSON.stringify(join(import.meta.dir, "../src/islands", `${name}.svelte`))};
export const write = (props) => render(Island, { props }).body;`,
    );
    const { outputs } = await Bun.build({
        conditions: ["svelte"],
        entrypoints: [entry],
        naming: `${name}.[hash].js`,
        outdir: folder,
        plugins: [svelte("server")],
        target: "bun",
    });
    const { write } = await import(outputs[0]?.path ?? "");
    // The policy of the site refuses style attributes; the browser sets them itself when the island wakes up.
    return (props: Props): string =>
        (write(props) as string).replace(/ style="[^"]*"/g, "");
};
