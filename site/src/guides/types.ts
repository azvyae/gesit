import type { Scene } from "../demos";

/** One page that answers one search. It exists in one language only. */
export interface Guide {
    slug: string;
    /** Short name for links. */
    label: string;
    title: string;
    description: string;
    h1: string;
    lead: string;
    /** Which of the moving pictures stands beside the heading. */
    demo: Scene;
    sections: readonly {
        h2: string;
        p: readonly string[];
        steps?: readonly string[];
        table?: {
            head: readonly string[];
            rows: readonly (readonly string[])[];
        };
        links?: readonly { name: string; url: string }[];
    }[];
    faq: readonly { q: string; a: string }[];
    sources?: readonly { name: string; url: string }[];
    /** Slugs of pages to read next, in the same language. */
    next: readonly string[];
}
