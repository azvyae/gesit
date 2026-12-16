/**
 * The narrator: a round figure in three dimensions. Everything she does comes from numbers (`Look`), so a frame always
 * draws the same. The mouth comes from the recording (`voice.ts`).
 */
import { ThreeCanvas } from "@remotion/three";
import { type ReactNode, useMemo } from "react";
import {
    BufferAttribute,
    BufferGeometry,
    DoubleSide,
    Shape,
    SphereGeometry,
} from "three";
import type { Mouth } from "./voice";

export interface Look {
    mouth: Mouth;
    /** -1 sad to 1 happy. */
    smile: number;
    /** Brows up (1) or down (-1), and their slant: worried (1) to stern (-1). */
    brow: number;
    slant: number;
    /** 0 is shut. */
    eyes: number;
    /** Where she looks, -1 to 1 each way. */
    gaze: [number, number];
    /** Head turn, nod and lean in radians. */
    head: [number, number, number];
    /** Per arm (her right is at the left of the picture): lift from the body, swing forward, elbow. */
    right: [number, number, number];
    left: [number, number, number];
    /** Which hand points a finger. */
    point?: "left" | "right";
    /** Whole body: hop up, lean, turn. */
    body: [number, number, number];
    squash: number;
}

const skin = "#ffcfa8";
const hair = "#3b2230";
const shirt = "#ffb938";
const trousers = "#2b3a8f";

/** The head is a ball on its way to a box. */
const bend = 2.5;
const [wide, high, deep] = [1.06, 0.96, 0.92];
const faceZ = (x: number, y: number) =>
    deep *
    Math.max(0, 1 - Math.abs(x / wide) ** bend - Math.abs(y / high) ** bend) **
        (1 / bend);

const boxy = (a: number, b: number, c: number, power: number) => {
    const ball = new SphereGeometry(1, 64, 48);
    const at = ball.attributes.position as BufferAttribute;
    for (let n = 0; n < at.count; n++) {
        const [x, y, z] = [at.getX(n), at.getY(n), at.getZ(n)];
        const far =
            (Math.abs(x) ** power +
                Math.abs(y) ** power +
                Math.abs(z) ** power) **
            (1 / power);
        at.setXYZ(n, (a * x) / far, (b * y) / far, (c * z) / far);
    }
    ball.computeVertexNormals();
    return ball;
};

type Point = readonly [number, number];

/** A flat patch between two lines with equally many points, laid on the face. */
const Patch = ({
    top,
    bottom,
    color,
    lift,
    opacity = 1,
}: {
    top: readonly Point[];
    bottom: readonly Point[];
    color: string;
    lift: number;
    opacity?: number;
}) => {
    const geometry = useMemo(() => {
        // Rows in between keep a tall patch on the curve of the face.
        const rows = 7;
        const n = top.length;
        const points: number[] = [];
        const order: number[] = [];
        for (let row = 0; row < rows; row++)
            for (let i = 0; i < n; i++) {
                const [x, up] = top[i] ?? [0, 0];
                const low = bottom[i]?.[1] ?? up;
                const y = up + ((low - up) * row) / (rows - 1);
                points.push(x, y, faceZ(x, y) + lift);
                if (row === 0 || i === 0) continue;
                const at = row * n + i;
                order.push(at - n - 1, at - 1, at - n, at - n, at - 1, at);
            }
        const made = new BufferGeometry();
        made.setAttribute(
            "position",
            new BufferAttribute(new Float32Array(points), 3),
        );
        made.setIndex(order);
        return made;
    }, [top, bottom, lift]);
    return (
        <mesh geometry={geometry} renderOrder={lift * 1000}>
            <meshBasicMaterial
                color={color}
                depthWrite={opacity === 1}
                opacity={opacity}
                side={DoubleSide}
                transparent={opacity < 1}
            />
        </mesh>
    );
};

const steps = Array.from({ length: 33 }, (_, n) => n / 16 - 1);
const round = (u: number) => Math.sqrt(Math.max(0, 1 - u * u));

/** An ellipse on the face. `from` cuts its top off, as an eyelid does. */
const Oval = ({
    x,
    y,
    w,
    h,
    color,
    lift,
    lid = 1,
    opacity,
}: {
    x: number;
    y: number;
    w: number;
    h: number;
    color: string;
    lift: number;
    lid?: number;
    opacity?: number;
}) => (
    <Patch
        bottom={steps.map((u) => [x + u * w, y - round(u) * h] as const)}
        color={color}
        lift={lift}
        opacity={opacity}
        top={steps.map(
            (u) =>
                [
                    x + u * w,
                    y + Math.max(-round(u) * h, Math.min(round(u) * h, lid)),
                ] as const,
        )}
    />
);

/** A line with a thickness that thins at its ends. */
const Line = ({
    points,
    thick,
    color,
    lift,
    ends = 0.35,
}: {
    points: readonly Point[];
    thick: number;
    color: string;
    lift: number;
    ends?: number;
}) => {
    const fat = (n: number) =>
        thick * (ends + (1 - ends) * round((2 * n) / (points.length - 1) - 1));
    return (
        <Patch
            bottom={points.map(([x, y], n) => [x, y - fat(n)] as const)}
            color={color}
            lift={lift}
            top={points.map(([x, y], n) => [x, y + fat(n)] as const)}
        />
    );
};

const Eye = ({ side, look }: { side: 1 | -1; look: Look }) => {
    const x = side * 0.37;
    const y = 0.06;
    const [w, h] = [0.165, 0.235];
    const open = look.eyes;
    // A smile lifts the lower lid a little.
    const lid = h * (2 * open - 1);
    const [gx, gy] = [x + look.gaze[0] * 0.05, y + look.gaze[1] * 0.06];
    const upper = steps.map(
        (u) =>
            [
                x + u * (w + 0.015),
                open < 0.12
                    ? y - 0.1 + u * u * 0.05
                    : y +
                      Math.max(-round(u) * h, Math.min(round(u) * h, lid)) +
                      0.012,
            ] as const,
    );
    const brow = y + 0.33 + look.brow * 0.085;
    return (
        <>
            {open >= 0.12 ? (
                <>
                    <Oval
                        color="#ffffff"
                        h={h}
                        lid={lid}
                        lift={0.012}
                        w={w}
                        x={x}
                        y={y}
                    />
                    <Oval
                        color="#5a2f1b"
                        h={0.17}
                        lid={lid + y - gy}
                        lift={0.016}
                        w={0.118}
                        x={gx}
                        y={gy}
                    />
                    <Oval
                        color="#1c0f10"
                        h={0.105}
                        lid={lid + y - gy}
                        lift={0.02}
                        w={0.072}
                        x={gx}
                        y={gy}
                    />
                    <Oval
                        color="#ffffff"
                        h={0.05}
                        lid={lid + y - gy - 0.07}
                        lift={0.024}
                        w={0.042}
                        x={gx + 0.045}
                        y={gy + 0.07}
                    />
                    <Oval
                        color="#ffffff"
                        h={0.022}
                        lid={lid + y - gy + 0.07}
                        lift={0.024}
                        w={0.02}
                        x={gx - 0.045}
                        y={gy - 0.07}
                    />
                </>
            ) : null}
            <Line
                color="#24121a"
                ends={0.5}
                lift={0.028}
                points={upper}
                thick={0.028}
            />
            <Line
                color="#24121a"
                lift={0.028}
                points={steps.map((u) => {
                    const s = (u + 1) / 2;
                    const from = upper[side === 1 ? 30 : 2] ?? [x, y];
                    return [
                        from[0] + side * s * 0.075,
                        from[1] + s * s * 0.07 - 0.005,
                    ] as const;
                })}
                thick={0.018}
            />
            <Line
                color={hair}
                lift={0.02}
                points={steps.map(
                    (u) =>
                        [
                            x + u * 0.16,
                            brow - u * side * look.slant * 0.06 - u * u * 0.04,
                        ] as const,
                )}
                thick={0.03}
            />
            <Oval
                color="#ff7d7d"
                h={0.085}
                lift={0.01}
                opacity={0.42}
                w={0.13}
                x={side * 0.6}
                y={-0.23}
            />
        </>
    );
};

const Lips = ({ look }: { look: Look }) => {
    const { open, teeth, tongue, wide: pull } = look.mouth;
    const y = -0.4;
    const half = 0.235 * pull * (1 + Math.max(0, look.smile) * 0.16);
    const gap = open * 0.3;
    const corner = (u: number) => look.smile * 0.1 * u * u;
    const top = steps.map(
        (u) =>
            [
                u * half,
                y + corner(u) + round(u) * gap * 0.32 - look.smile * 0.03,
            ] as const,
    );
    const bottom = steps.map(
        (u) =>
            [
                u * half,
                y + corner(u) - round(u) * gap * 0.82 - look.smile * 0.03,
            ] as const,
    );
    const inside = (n: number) => (top[n]?.[1] ?? 0) - (bottom[n]?.[1] ?? 0);
    return (
        <>
            <Patch bottom={bottom} color="#6b1626" lift={0.01} top={top} />
            <Patch
                bottom={top.map(
                    ([x, up], n) =>
                        [
                            x * 0.9,
                            up -
                                Math.min(
                                    inside(n) * 0.8,
                                    0.075 * teeth * round(steps[n] ?? 0) ** 0.5,
                                ),
                        ] as const,
                )}
                color="#ffffff"
                lift={0.028}
                top={top.map(([x, up]) => [x * 0.9, up] as const)}
            />
            <Patch
                bottom={bottom.map(([x, low]) => [x * 0.72, low] as const)}
                color="#f4788a"
                lift={0.02}
                top={bottom.map(
                    ([x, low], n) =>
                        [
                            x * 0.72,
                            low +
                                Math.min(
                                    inside(n) * 0.55,
                                    0.11 * tongue * round(steps[n] ?? 0),
                                ),
                        ] as const,
                )}
            />
            <Line
                color="#d8495f"
                ends={0.4}
                lift={0.036}
                points={bottom}
                thick={0.03}
            />
            <Line
                color="#c93a52"
                ends={0.4}
                lift={0.04}
                points={top}
                thick={0.024}
            />
        </>
    );
};

const Ball = ({
    at,
    size,
    color,
    turn = [0, 0, 0],
}: {
    at: [number, number, number];
    size: [number, number, number] | number;
    color: string;
    turn?: [number, number, number];
}) => (
    <mesh castShadow position={at} receiveShadow rotation={turn} scale={size}>
        <sphereGeometry args={[1, 40, 32]} />
        <meshStandardMaterial color={color} roughness={0.65} />
    </mesh>
);

const Head = ({ look }: { look: Look }) => {
    const skull = useMemo(() => boxy(wide, high, deep, bend), []);
    const cap = useMemo(() => {
        const shell = boxy(wide * 1.09, high * 1.1, deep * 1.1, bend);
        // The shell opens at the face: what lies in front of and below the hairline is taken out.
        const at = shell.attributes.position as BufferAttribute;
        for (let n = 0; n < at.count; n++) {
            const [x, y, z] = [at.getX(n), at.getY(n), at.getZ(n)];
            const parting = 0.13 * Math.exp(-(((x + 0.3) / 0.2) ** 2));
            const line = 0.88 - 0.42 * z - 0.12 * Math.abs(x) + parting;
            if (z > -0.15 && y < line + 0.12) {
                const in_ = Math.min(1, (line + 0.12 - y) / 0.14);
                at.setXYZ(
                    n,
                    x * (1 - 0.16 * in_),
                    y * (1 - 0.2 * in_),
                    z * (1 - 0.22 * in_),
                );
            }
        }
        shell.computeVertexNormals();
        return shell;
    }, []);
    return (
        <group rotation={[-look.head[1], look.head[0], look.head[2], "ZYX"]}>
            <mesh castShadow geometry={skull} receiveShadow>
                <meshStandardMaterial color={skin} roughness={0.6} />
            </mesh>
            <mesh castShadow geometry={cap}>
                <meshStandardMaterial color={hair} roughness={0.5} />
            </mesh>
            <Eye look={look} side={-1} />
            <Eye look={look} side={1} />
            <Lips look={look} />
            <Ball
                at={[0, -0.14, faceZ(0, -0.14) + 0.01]}
                color="#ffbd92"
                size={[0.06, 0.045, 0.05]}
            />
            {/* Locks at the cheeks, two buns with their ties, earrings. */}
            {([-1, 1] as const).map((side) => (
                <group key={side}>
                    <Ball
                        at={[side * 1.02, -0.06, 0.16]}
                        color={hair}
                        size={[0.16, 0.6, 0.4]}
                        turn={[0, 0, side * 0.06]}
                    />
                    <Ball
                        at={[side * 0.78, 1.0, -0.12]}
                        color={hair}
                        size={0.4}
                    />
                    <mesh
                        position={[side * 0.63, 0.84, -0.05]}
                        rotation={[0.1, side * 0.5, side * -0.72]}
                    >
                        <torusGeometry args={[0.2, 0.065, 16, 32]} />
                        <meshStandardMaterial color="#ff6f91" roughness={0.5} />
                    </mesh>
                    <Ball
                        at={[side * 1.06, -0.56, 0.34]}
                        color="#ffd84d"
                        size={0.07}
                    />
                </group>
            ))}
        </group>
    );
};

const Arm = ({
    side,
    turn,
    point,
}: {
    side: 1 | -1;
    turn: [number, number, number];
    point: boolean;
}) => (
    <group
        position={[side * 0.5, 0.3, 0.02]}
        rotation={[-turn[1], 0, side * turn[0]]}
    >
        <mesh castShadow position={[0, -0.2, 0]}>
            <capsuleGeometry args={[0.17, 0.28, 8, 24]} />
            <meshStandardMaterial color={shirt} roughness={0.7} />
        </mesh>
        <group
            position={[0, -0.38, 0]}
            rotation={[-Math.abs(turn[2]) * 0.35, 0, side * turn[2]]}
        >
            <mesh castShadow position={[0, -0.18, 0]}>
                <capsuleGeometry args={[0.16, 0.26, 8, 24]} />
                <meshStandardMaterial color={shirt} roughness={0.7} />
            </mesh>
            <Ball at={[0, -0.46, 0]} color={skin} size={0.165} />
            <Ball
                at={[side * -0.13, -0.42, 0.07]}
                color={skin}
                size={[0.06, 0.09, 0.06]}
                turn={[0, 0, side * -0.5]}
            />
            {point ? (
                <mesh castShadow position={[0, -0.66, 0.02]}>
                    <capsuleGeometry args={[0.055, 0.16, 8, 16]} />
                    <meshStandardMaterial color={skin} roughness={0.6} />
                </mesh>
            ) : null}
        </group>
    </group>
);

/** The pointer from the program's icon, on her shirt. */
const badge = new Shape();
for (const [n, [x, y]] of (
    [
        [0, 0],
        [0, -56],
        [14.4, -42.4],
        [24.8, -65],
        [35.2, -60.2],
        [24.8, -38.4],
        [45, -38.4],
    ] as const
).entries())
    n === 0 ? badge.moveTo(x, y) : badge.lineTo(x, y);

const Body = ({ look }: { look: Look }) => {
    const trunk = useMemo(() => boxy(0.62, 0.6, 0.48, 2.6), []);
    const hips = useMemo(() => boxy(0.6, 0.34, 0.47, 2.8), []);
    return (
        <>
            <mesh castShadow geometry={trunk} receiveShadow>
                <meshStandardMaterial color={shirt} roughness={0.7} />
            </mesh>
            <mesh castShadow geometry={hips} position={[0, -0.46, 0]}>
                <meshStandardMaterial color={trousers} roughness={0.8} />
            </mesh>
            <mesh
                position={[-0.1, 0.02, 0.49]}
                rotation={[-0.06, 0, 0]}
                scale={0.0056}
            >
                <extrudeGeometry
                    args={[badge, { bevelEnabled: false, depth: 5 }]}
                />
                <meshStandardMaterial color="#ffffff" roughness={0.5} />
            </mesh>
            {([-1, 1] as const).map((side) => (
                <group key={side} position={[side * 0.27, -0.72, 0]}>
                    <mesh castShadow position={[0, -0.12, 0]}>
                        <capsuleGeometry args={[0.2, 0.2, 8, 24]} />
                        <meshStandardMaterial
                            color={trousers}
                            roughness={0.8}
                        />
                    </mesh>
                    <Ball
                        at={[side * 0.02, -0.42, 0.09]}
                        color="#ffffff"
                        size={[0.23, 0.15, 0.32]}
                    />
                </group>
            ))}
            <Arm point={look.point === "right"} side={-1} turn={look.right} />
            <Arm point={look.point === "left"} side={1} turn={look.left} />
        </>
    );
};

const Figure = ({ look }: { look: Look }) => (
    <group
        position={[0, look.body[0], 0]}
        rotation={[0, look.body[2], look.body[1]]}
        scale={[
            1 + look.squash * 0.08,
            1 - look.squash * 0.1,
            1 + look.squash * 0.08,
        ]}
    >
        <group position={[0, 1.22, 0]}>
            <Body look={look} />
            <group position={[0, 1.36, 0.02]}>
                <Head look={look} />
            </group>
        </group>
    </group>
);

/** She stands at the bottom of a transparent picture, feet just inside it. */
export const Host = ({
    look,
    width,
    height,
    near = 0,
    children,
}: {
    look: Look;
    width: number;
    height: number;
    /** 0 shows all of her, 1 her face. */
    near?: number;
    children?: ReactNode;
}) => {
    return (
        <ThreeCanvas
            camera={{ far: 40, fov: 22, near: 0.1, position: [0, 0.7, 12.6] }}
            flat
            gl={{ alpha: true, antialias: true }}
            height={height}
            shadows
            width={width}
        >
            <ambientLight intensity={1.55} />
            <hemisphereLight args={["#ffffff", "#ffc98a", 0.9]} />
            <directionalLight
                castShadow
                intensity={1.9}
                position={[-2.5, 7, 6]}
                shadow-bias={-0.0006}
                shadow-camera-bottom={-4}
                shadow-camera-left={-4}
                shadow-camera-right={4}
                shadow-camera-top={4}
                shadow-mapSize={[2048, 2048]}
                shadow-normalBias={0.03}
                shadow-radius={6}
            />
            <directionalLight
                color="#bfe4ff"
                intensity={1.1}
                position={[5, 3, -4]}
            />
            <group position={[0, -2.05 - near * 0.45, near * 4.6]}>
                <Figure look={look} />
                <mesh
                    position={[0, 0.01, 0]}
                    receiveShadow
                    rotation={[-Math.PI / 2, 0, 0]}
                >
                    <planeGeometry args={[12, 8]} />
                    <shadowMaterial opacity={0.22} transparent />
                </mesh>
            </group>
            {children}
        </ThreeCanvas>
    );
};
