export type Platform = "windows" | "mac" | "linux";

/** Which download suits a browser. An iPad calls itself a Mac and gives itself away by its touch screen. */
export const platformOf = (
    agent: string,
    touchPoints = 0,
): Platform | "phone" | undefined => {
    if (/Android|iPhone|iPad|iPod|Mobile/.test(agent)) return "phone";
    if (/Windows/.test(agent)) return "windows";
    if (/Macintosh|Mac OS X/.test(agent))
        return touchPoints > 1 ? "phone" : "mac";
    if (/Linux|X11|CrOS/.test(agent)) return "linux";
    return undefined;
};
