/**
 * Serves two folders from the R2 bucket, in parts when a player or a browser asks for a part: the films under
 * `/media/`, and Gesit's installers with their list and notes under `/download/`. Everything else is a static file.
 */
interface Env {
    MEDIA: {
        get(
            key: string,
            options: { onlyIf: Headers; range: Headers },
        ): Promise<Film | null>;
        head(key: string): Promise<Omit<Film, "body"> | null>;
    };
}
interface Film {
    body?: ReadableStream;
    httpEtag: string;
    range?: { length?: number; offset?: number; suffix?: number };
    size: number;
    writeHttpMetadata(headers: Headers): void;
}

const none = () => new Response("Not found", { status: 404 });

/** What a release uploads (`packaging/publish.sh` of Gesit), and nothing else of the bucket. */
const release =
    /^\/(download\/(?:gesit-(?:linux-x64\.(?:deb|rpm|AppImage)|windows-x64\.exe|macos-arm64\.dmg)|latest\.json|notes(?:-\d+\.\d+\.\d+)?\.txt))$/;

/**
 * The object of an address and how long it may be kept: a new film gets a new name, while each release puts new
 * installers under the same names.
 */
function objectAt(path: string) {
    const film = /^\/media\/([\w-]+\.mp4)$/.exec(path)?.[1];
    if (film)
        return { cache: "public, max-age=31536000, immutable", key: film };
    const key = release.exec(path)?.[1];
    return key ? { cache: "public, max-age=300", key } : null;
}

export default {
    async fetch(request: Request, { MEDIA }: Env): Promise<Response> {
        const object = objectAt(new URL(request.url).pathname);
        if (!object) return none();
        const { cache, key } = object;
        if (request.method !== "GET" && request.method !== "HEAD")
            return new Response(null, {
                headers: { Allow: "GET, HEAD" },
                status: 405,
            });

        const film =
            request.method === "HEAD"
                ? await MEDIA.head(key)
                : await MEDIA.get(key, {
                      onlyIf: request.headers,
                      range: request.headers,
                  });
        if (!film) return none();

        const headers = new Headers({
            "Accept-Ranges": "bytes",
            "Cache-Control": cache,
            ETag: film.httpEtag,
            "X-Content-Type-Options": "nosniff",
        });
        film.writeHttpMetadata(headers);
        if (request.method === "HEAD") {
            headers.set("Content-Length", String(film.size));
            return new Response(null, { headers });
        }
        // No body means the browser already has this version.
        if (!("body" in film) || !film.body)
            return new Response(null, { headers, status: 304 });
        if (!request.headers.has("Range") || !film.range) {
            headers.set("Content-Length", String(film.size));
            return new Response(film.body, { headers });
        }
        const { length, offset, suffix } = film.range;
        const start = suffix ? film.size - suffix : (offset ?? 0);
        const end = suffix ? film.size : start + (length ?? film.size - start);
        headers.set("Content-Range", `bytes ${start}-${end - 1}/${film.size}`);
        headers.set("Content-Length", String(end - start));
        return new Response(film.body, { headers, status: 206 });
    },
};
