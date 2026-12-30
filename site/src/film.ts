/** The demo film: a real recording, played by the browser's own player. Nothing of it loads before it is asked for. */
import { line } from "./shapes";
import { type Assets, escapeHtml } from "./shell";
import { copy, films, type Locale, languageName, origin } from "./site";

const address = (locale: Locale) => `/media/${films[locale].file}`;

/**
 * The first picture lies under the player and not in its `poster`, which a browser would fetch at once; `js/film.js`
 * makes it the poster when it has come. For the same reason the subtitles are not `default`: the script turns them on
 * when the film starts.
 */
export const film = (locale: Locale, assets: Assets) => {
    const c = copy[locale];
    return `<section class="film wrap" id="film">
<div class="film-head">
<h2>${escapeHtml(c.vid_h2)}</h2>
<p class="big">${escapeHtml(c.vid_p)}</p>
</div>
<div class="player" data-film>
<div class="screen">
<img src="${assets[`img/film-${locale}.webp`]}" width="1920" height="1080" alt="" loading="lazy">
<video controls playsinline preload="none" width="1920" height="1080" aria-label="${escapeHtml(c.vid_h2)}">
<source src="${address(locale)}" type="video/mp4">
<track kind="subtitles" src="${assets[`film/film-${locale}.vtt`]}" srclang="${locale}" label="${languageName[locale]}">
<a href="${address(locale)}">${escapeHtml(c.vid_fallback)}</a>
</video>
</div>
<button type="button" class="button large" hidden>${line("play")}<span>${escapeHtml(c.vid_play)}</span></button>
</div>
<p class="note">${escapeHtml(c.vid_note)}</p>
</section>`;
};

/** The film for search engines. */
export const filmData = (locale: Locale, assets: Assets) => ({
    "@type": "VideoObject",
    contentUrl: origin + address(locale),
    description: `${copy[locale].vid_p} ${copy[locale].vid_note}`,
    duration: `PT${Math.round(films[locale].seconds)}S`,
    inLanguage: locale,
    name: `Gesit, ${copy[locale].vid_h2}`,
    thumbnailUrl: `${origin}${assets[`img/film-${locale}.webp`]}`,
    uploadDate: `${films[locale].recorded}T00:00:00+07:00`,
});
