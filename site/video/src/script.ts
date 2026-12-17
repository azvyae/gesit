/**
 * The words, when each line starts in its recording, and how the lines are spaced in the film. One narrator says all
 * of it. The times also leave out the pauses of the recording.
 */
export type Tongue = "id" | "en";
export const fps = 30;

export type Name =
    "pain" | "name" | "said" | "work" | "asks" | "assist" | "end";

interface Line {
    name: Name;
    /** Seconds in the recording. */
    from: number;
    to: number;
    /** Seconds in the recording of the words that something in the picture waits for, found by `align.py`. */
    cues: readonly number[];
    /** Quiet after the line. */
    rest: number;
    text: string;
}

const lines: Record<Tongue, readonly Line[]> = {
    en: [
        {
            cues: [3.3],
            from: 0,
            name: "pain",
            rest: 0.35,
            text: "Your AI app can tell you how to do something on your computer. But the clicking is still yours.",
            to: 5.0,
        },
        {
            cues: [8.04, 8.7, 9.34],
            from: 5.31,
            name: "name",
            rest: 0.35,
            text: "Well, now there is Gesit! It gives your AI hands, eyes, and ears!",
            to: 9.85,
        },
        {
            cues: [10.32, 10.86, 13.14],
            from: 10.28,
            name: "said",
            rest: 0.45,
            text: "Type or say what you need in the AI app you already use, like filling in a form from a spreadsheet.",
            to: 15.06,
        },
        {
            cues: [17.16, 18.55, 19.19, 20.23],
            from: 15.34,
            name: "work",
            rest: 0.6,
            text: "Your AI does the thinking. Gesit looks at your screen, clicks, and types, even in your own browser.",
            to: 21.18,
        },
        {
            cues: [21.97, 22.39, 22.89, 24.13, 25.73],
            from: 21.41,
            name: "asks",
            rest: 0.6,
            text: "Before it sends, pays, or deletes anything, Gesit stops and asks first. You make the call!",
            to: 26.46,
        },
        {
            cues: [26.91, 28.95, 30.17],
            from: 26.85,
            name: "assist",
            rest: 0.9,
            text: "In a meeting, Assist says what was just said in plain words, so you can catch up.",
            to: 30.76,
        },
        {
            cues: [31.99, 33.43, 33.95, 34.59],
            from: 31.1,
            name: "end",
            rest: 1.8,
            text: "And Gesit is free and open source, for Windows, Mac, and Linux!",
            to: 34.98,
        },
    ],
    id: [
        {
            cues: [3.06],
            from: 0.2,
            name: "pain",
            rest: 0.35,
            text: "AI kamu bisa jelasin cara ngerjain sesuatu di laptop. Tapi yang ngeklik tetap kamu.",
            to: 4.41,
        },
        {
            cues: [7.2, 8.16, 9.14],
            from: 4.61,
            name: "name",
            rest: 0.35,
            text: "Nah, sekarang ada Gesit! Dia jadi tangan, mata, dan telinga buat AI kamu!",
            to: 10.48,
        },
        {
            cues: [10.85, 11.51, 14.15],
            from: 10.81,
            name: "said",
            rest: 0.45,
            text: "Ketik atau ngomong aja di aplikasi AI yang udah kamu pakai, misalnya isi formulir dari data di spreadsheet.",
            to: 17.02,
        },
        {
            cues: [19.05, 20.31, 21.05, 22.27],
            from: 17.43,
            name: "work",
            rest: 0.6,
            text: "AI kamu yang mikir. Gesit lihat layarmu, ngeklik, dan ngetik, termasuk di browser kamu sendiri.",
            to: 23.15,
        },
        {
            cues: [23.87, 24.55, 25.37, 26.83, 28.23],
            from: 23.5,
            name: "asks",
            rest: 0.6,
            text: "Sebelum ngirim, bayar, atau hapus apa pun, Gesit berhenti dan nanya dulu. Kamu yang mutusin!",
            to: 29.0,
        },
        {
            cues: [29.45, 32.62, 33.88],
            from: 29.38,
            name: "assist",
            rest: 0.9,
            text: "Lagi rapat? Assist nyebutin ulang yang barusan dibahas pakai kata-kata sederhana, biar kamu bisa nyusul.",
            to: 34.89,
        },
        {
            cues: [35.88, 37.62, 38.3, 38.94],
            from: 35.2,
            name: "end",
            rest: 1.8,
            text: "Dan Gesit gratis, open source, buat Windows, Mac, dan Linux!",
            to: 39.38,
        },
    ],
};

const lead = 0.5;

/** Every line with the second it starts in the film and how long its scene stays. */
export const scenes = (tongue: Tongue) => {
    let at = 0;
    return lines[tongue].map((line, n) => {
        const before = n === 0 ? lead : 0;
        const scene = {
            ...line,
            /** The frame of the scene in which a word of the line is said. */
            hits: line.cues.map((cue) =>
                Math.round((before + cue - line.from) * fps),
            ),
            length: before + line.to - line.from + line.rest,
            start: at,
            voice: at + before,
        };
        at += scene.length;
        return scene;
    });
};

export const seconds = (tongue: Tongue) =>
    scenes(tongue).reduce((sum, { length }) => sum + length, 0);

export const words = {
    en: {
        answer: "Cancelled, nothing was sent",
        ask: "Allow? Send this form",
        assist: {
            heard: "“Let's circle back on the rollout once the numbers are in.”",
            meeting: "Meeting",
            on: "Always on top",
            plain: "They will pick the launch date after the sales numbers arrive.",
            plainly: "In plain words",
            reply: "“When do we get the numbers?”",
            say: "You could say",
            speaker: "Ana",
        },
        chat: {
            app: "Your AI app",
            box: "Type or talk",
            done: "Sure. Gesit fills it in for you.",
            how: "How do I fill in this form?",
            order: "Fill in the form from the spreadsheet",
            steps: [
                "Open the spreadsheet",
                "Copy the name",
                "Switch to the browser",
                "Paste it in the form",
                "Go back and repeat",
            ],
        },
        clicks: "clicks",
        form: {
            fields: ["Name", "Email", "City"],
            send: "Send",
            sheet: "Spreadsheet",
            tab: "Sign-up form",
        },
        free: "Free and open source",
        gets: ["Hands", "Eyes", "Ears"],
        hint: "You can also say yes or no",
        mark: "Animated recreation",
        note: 'Music: "Accralate" by Kevin MacLeod (incompetech.com), CC BY 4.0. AI narrator.',
        stops: ["Send", "Pay", "Delete"],
        thinks: ["Your AI thinks", "Gesit acts"],
        windows: [
            "Spreadsheet",
            "Copy",
            "Browser",
            "Paste",
            "Spreadsheet",
            "Copy",
            "Browser",
            "Paste",
            "Are you sure?",
        ],
    },
    id: {
        answer: "Batal, formulirnya nggak terkirim",
        ask: "Allow? Kirim formulir ini",
        assist: {
            heard: "“Rollout-nya kita bahas lagi kalau angkanya udah masuk.”",
            meeting: "Rapat",
            on: "Selalu di atas",
            plain: "Tanggal rilisnya baru ditentuin setelah data penjualan datang.",
            plainly: "Kata-kata sederhananya",
            reply: "“Datanya kira-kira masuk kapan?”",
            say: "Kamu bisa bilang",
            speaker: "Ana",
        },
        chat: {
            app: "Aplikasi AI kamu",
            box: "Ketik atau ngomong",
            done: "Oke. Gesit yang isi buat kamu.",
            how: "Gimana cara isi formulir ini?",
            order: "Isi formulirnya dari data di spreadsheet",
            steps: [
                "Buka spreadsheet-nya",
                "Salin namanya",
                "Pindah ke browser",
                "Tempel di formulir",
                "Balik lagi, ulangi",
            ],
        },
        clicks: "klik",
        form: {
            fields: ["Nama", "Email", "Kota"],
            send: "Kirim",
            sheet: "Spreadsheet",
            tab: "Formulir daftar",
        },
        free: "Gratis dan open source",
        gets: ["Tangan", "Mata", "Telinga"],
        hint: "Bisa juga jawab ya atau tidak",
        mark: "Animasi ulang",
        note: 'Musik: "Accralate" oleh Kevin MacLeod (incompetech.com), CC BY 4.0. Narator suara AI.',
        stops: ["Kirim", "Bayar", "Hapus"],
        thinks: ["AI kamu yang mikir", "Gesit yang kerja"],
        windows: [
            "Spreadsheet",
            "Salin",
            "Browser",
            "Tempel",
            "Spreadsheet",
            "Salin",
            "Browser",
            "Tempel",
            "Yakin?",
        ],
    },
} as const;
