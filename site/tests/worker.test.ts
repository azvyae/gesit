import { expect, test } from "bun:test";
import worker from "../src/worker";

const bytes = new TextEncoder().encode("0123456789");
const film = {
    httpEtag: '"abc"',
    size: bytes.length,
    writeHttpMetadata: (headers: Headers) =>
        headers.set("Content-Type", "video/mp4"),
};
const MEDIA = {
    get: async (key: string, { range }: { range: Headers }) => {
        if (key !== "a.mp4") return null;
        const asked = range.get("Range")?.match(/bytes=(\d+)-(\d+)/);
        const offset = Number(asked?.[1] ?? 0);
        const length = asked ? Number(asked[2]) - offset + 1 : film.size;
        const part = bytes.slice(offset, offset + length);
        return {
            ...film,
            body: new Blob([part]).stream(),
            range: { length, offset },
        };
    },
    head: async (key: string) => (key === "a.mp4" ? film : null),
};
const ask = (path: string, init?: RequestInit) =>
    worker.fetch(new Request(`https://gesit.azvya.dev${path}`, init), {
        MEDIA,
    });

test("sends a whole film", async () => {
    const response = await ask("/media/a.mp4");
    expect(response.status).toBe(200);
    expect(response.headers.get("Content-Type")).toBe("video/mp4");
    expect(await response.text()).toBe("0123456789");
});

test("sends the part a player asks for", async () => {
    const response = await ask("/media/a.mp4", {
        headers: { Range: "bytes=2-5" },
    });
    expect(response.status).toBe(206);
    expect(response.headers.get("Content-Range")).toBe("bytes 2-5/10");
    expect(await response.text()).toBe("2345");
});

test("answers nothing else", async () => {
    expect((await ask("/media/b.mp4")).status).toBe(404);
    expect((await ask("/media/../secret")).status).toBe(404);
    expect((await ask("/media/a.mp4", { method: "POST" })).status).toBe(405);
});
