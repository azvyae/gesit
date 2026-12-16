/**
 * The words, when each line starts in its recording, and how the lines are spaced in the film. One narrator says all
 * of it. The times also leave out the pauses of the recording.
 */
export type Tongue = "id" | "en";
export const fps = 30;

export type Name = "pain" | "name" | "said" | "work" | "asks" | "own" | "end";

interface Line {
    name: Name;
    /** Seconds in the recording. */
    from: number;
    to: number;
    /** Quiet after the line. */
    rest: number;
    text: string;
}

const lines: Record<Tongue, readonly Line[]> = {
    en: [
        {
            from: 0.09,
            name: "pain",
            rest: 0.35,
            text: "Sometimes one small thing on your computer takes a dozen clicks and three different apps.",
            to: 4.49,
        },
        {
            from: 4.78,
            name: "name",
            rest: 0.35,
            text: "Well, now there is Gesit! You just say it!",
            to: 7.74,
        },
        {
            from: 8.11,
            name: "said",
            rest: 0.45,
            text: "Say you ask it to open the calculator, and add 128 and 64.",
            to: 11.29,
        },
        {
            from: 11.63,
            name: "work",
            rest: 0.7,
            text: "Gesit looks at your screen, opens the app, and types for you. The answer? 192!",
            to: 16.0,
        },
        {
            from: 16.66,
            name: "asks",
            rest: 0.6,
            text: "When a step is risky, like deleting files, Gesit stops and asks first. You make the call!",
            to: 21.84,
        },
        {
            from: 22.32,
            name: "own",
            rest: 0.6,
            text: "Your voice becomes text on your own computer, and you choose the AI model behind it.",
            to: 26.13,
        },
        {
            from: 26.45,
            name: "end",
            rest: 1.8,
            text: "And Gesit is free and open source, for Windows, Mac, and Linux!",
            to: 29.78,
        },
    ],
    id: [
        {
            from: 0.04,
            name: "pain",
            rest: 0.35,
            text: "Buat satu hal kecil di laptop, kadang kamu harus klik belasan kali dan pindah-pindah aplikasi.",
            to: 4.35,
        },
        {
            from: 4.63,
            name: "name",
            rest: 0.35,
            text: "Nah, sekarang ada Gesit! Kamu tinggal ngomong!",
            to: 7.53,
        },
        {
            from: 7.75,
            name: "said",
            rest: 0.45,
            text: "Misalnya, kamu minta dia buka kalkulator, terus tambahin 128 sama 64.",
            to: 12.04,
        },
        {
            from: 12.4,
            name: "work",
            rest: 0.7,
            text: "Gesit lihat layarmu, buka aplikasinya, lalu ngetik sendiri. Hasilnya? 192!",
            to: 17.0,
        },
        {
            from: 17.43,
            name: "asks",
            rest: 0.6,
            text: "Kalau langkahnya berisiko, misalnya hapus file, Gesit berhenti dan nanya dulu. Kamu yang mutusin!",
            to: 21.93,
        },
        {
            from: 22.36,
            name: "own",
            rest: 0.6,
            text: "Suaramu diubah jadi teks di komputermu sendiri, dan model AI-nya bebas kamu pilih.",
            to: 26.33,
        },
        {
            from: 26.65,
            name: "end",
            rest: 1.8,
            text: "Dan Gesit gratis, open source, buat Windows, Mac, dan Linux!",
            to: 30.38,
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
        answer: "Cancelled, the folder is still there",
        app: "Calculator",
        ask: "Allow? Delete the folder Old photos",
        clicks: "clicks",
        files: [
            "Old photos",
            "March invoices",
            "Holiday plan",
            "Mum's recipes",
        ],
        filesTitle: "Files",
        free: "Free and open source",
        here: "On your computer",
        hint: "You can also say yes or no",
        mark: "Animated recreation",
        models: ["Hosted model", "The AI on your laptop", "Local model"],
        note: 'Music: "Accralate" by Kevin MacLeod (incompetech.com), CC BY 4.0. AI narrator.',
        said: "Open the calculator and add 128 and 64",
        say: "You just say it.",
        there: "The AI model you choose",
        typed: "Open my holiday plan",
        windows: [
            "Files",
            "Search",
            "Rename",
            "Calculator",
            "Copy",
            "Notes",
            "Paste",
            "Save as",
            "Replace?",
            "Settings",
            "Close",
            "Are you sure?",
        ],
    },
    id: {
        answer: "Nggak jadi, foldernya tetap ada",
        app: "Kalkulator",
        ask: "Allow? Hapus folder Foto lama",
        clicks: "klik",
        files: ["Foto lama", "Invoice Maret", "Rencana liburan", "Resep ibu"],
        filesTitle: "File",
        free: "Gratis dan open source",
        here: "Di komputermu",
        hint: "Bisa juga jawab ya atau tidak",
        mark: "Animasi ulang",
        models: ["Model online", "AI di laptopmu", "Model lokal"],
        note: 'Musik: "Accralate" oleh Kevin MacLeod (incompetech.com), CC BY 4.0. Narator suara AI.',
        said: "Buka kalkulator, tambahin 128 sama 64",
        say: "Kamu tinggal ngomong.",
        there: "Model AI pilihanmu",
        typed: "Buka rencana liburan",
        windows: [
            "File",
            "Cari",
            "Ganti nama",
            "Kalkulator",
            "Salin",
            "Catatan",
            "Tempel",
            "Simpan",
            "Timpa file?",
            "Setelan",
            "Tutup",
            "Yakin?",
        ],
    },
} as const;
