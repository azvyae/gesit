/**
 * Stands in for the licence service on the coupon page, so that the page can be tried and tested without it.
 * `bun tests/stand-in.ts` listens on port 4183 for the preview:
 * `GESIT_SERVICE=http://localhost:4183 bun run preview`, then open /coupon.
 *
 * Coupons: TRY-ME works, ALL-GONE has reached its limit, LAST-ONE reaches it between the two steps.
 * Emails that begin with owned@, again@, many@, failed@, silent@ and broken@ get the answer of that name. The code is
 * 123456, 000000 has ended, and late@ gets no answer at the second step.
 */
const never = () => new Promise<Response>(() => {});
const plain = (text: string) => text.toUpperCase().replace(/[\s-]/g, "");

export const standIn = (page: string, port = 0) =>
    Bun.serve({
        async fetch(request) {
            const allowed = {
                "Access-Control-Allow-Headers": "content-type",
                "Access-Control-Allow-Methods": "POST",
                "Access-Control-Allow-Origin": page,
            };
            if (request.method === "OPTIONS")
                return new Response(null, { headers: allowed, status: 204 });
            const answer = (status: number, error?: string) =>
                Response.json(
                    { ...(error ? { error } : {}), message: "Stand-in." },
                    { headers: allowed, status },
                );
            const { pathname } = new URL(request.url);
            const { code, coupon, email } = (await request.json()) as Record<
                string,
                string
            >;
            if (!pathname.startsWith("/coupon/")) return answer(404, "nothing");
            const who = email?.split("@")[0];
            const what = plain(coupon ?? "");
            if (!["TRYME", "ALLGONE", "LASTONE"].includes(what))
                return answer(403, "bad_coupon");
            if (what === "ALLGONE") return answer(409, "used_up");
            if (pathname === "/coupon/start") {
                if (who === "many") return answer(429, "too_many");
                if (who === "silent") return never();
                if (who === "failed") return answer(500, "failed");
                if (who === "broken")
                    return new Response("<h1>Bad gateway</h1>", {
                        headers: allowed,
                        status: 502,
                    });
                return answer(200);
            }
            if (pathname !== "/coupon/finish") return answer(404, "nothing");
            if (who === "late") return never();
            if (code === "000000") return answer(403, "no_code");
            if (code !== "123456") return answer(403, "wrong_code");
            if (what === "LASTONE") return answer(409, "used_up");
            if (who === "owned") return answer(409, "already_owned");
            if (who === "again") return answer(409, "already_used");
            return answer(200);
        },
        port,
    });

if (import.meta.main) {
    const { port } = standIn("http://localhost:4181", 4183);
    console.log(`The stand-in listens on http://localhost:${port}`);
}
