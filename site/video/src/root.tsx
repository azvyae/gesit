import { Composition } from "remotion";
import { Film } from "./film";
import { Quick, quickLength } from "./quick";
import { fps, seconds } from "./script";

export const Root = () => (
    <>
        {(["id", "en"] as const).map((tongue) => (
            <Composition
                component={Film}
                defaultProps={{ tongue }}
                durationInFrames={Math.round(seconds(tongue) * fps)}
                fps={fps}
                height={1080}
                id={tongue}
                key={tongue}
                width={1920}
            />
        ))}
        <Composition
            component={Quick}
            durationInFrames={quickLength}
            fps={fps}
            height={1080}
            id="x"
            width={1440}
        />
    </>
);
