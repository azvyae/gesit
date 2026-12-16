// The download button at the top of the home page: shows the file for this computer and folds the others away.
import { hydrate } from "svelte";
import Downloads from "../islands/Downloads.svelte";

const place = document.querySelector("[data-downloads]");

if (place)
    hydrate(Downloads, {
        props: JSON.parse(place.dataset.downloads),
        target: place,
    });
