<script lang="ts">
import { onMount } from "svelte";
import * as Collapsible from "../lib/ui/collapsible";
import { type Platform, platformOf } from "./platform";

interface Props {
    systems: readonly {
        key: Platform;
        name: string;
        icon: string;
        files: readonly { href: string; label: string; best?: string }[];
    }[];
    text: { any: string; mine: string; other: string; phone: string };
    /** Where all files are listed. */
    all: string;
}
let { all, systems, text }: Props = $props();

/** Known in the browser only: the built page says nothing about the visitor. */
let platform = $state<Platform | "phone" | undefined>();
let open = $state(false);
const mine = $derived(systems.find(({ key }) => key === platform));
const file = $derived(
    mine?.files.find(
        ({ best }) => best && navigator.userAgent.includes(best),
    ) ?? mine?.files[0],
);
onMount(() => {
    platform = platformOf(navigator.userAgent, navigator.maxTouchPoints);
});
</script>

{#snippet logo(path: string)}
    <svg class="logo" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<Collapsible.Root bind:open>
    <div class="split">
        {#if mine && file}
            <a class="button ink large" href={file.href}>{@render logo(mine.icon)}<span>{text.mine.replace("{os}", mine.name)}</span> <small>{file.label}</small></a>
        {:else}
            <a class="button ink large" href={all}>{#each systems as { icon }}{@render logo(icon)}{/each}<span>{text.any}</span></a>
        {/if}
        <Collapsible.Trigger class="button ink large more" aria-label={text.other}><svg class="line down" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg></Collapsible.Trigger>
    </div>
    {#if platform === "phone"}<p class="small">{text.phone}</p>{/if}
    <Collapsible.Content hiddenUntilFound>
        <ul class="stack">
            {#each systems as { files, icon, key, name } (key)}
                <li>
                    {@render logo(icon)}<b>{name}</b>
                    {#each files as { href, label } (href)}<a {href}>{label}</a>{/each}
                </li>
            {/each}
        </ul>
    </Collapsible.Content>
</Collapsible.Root>
