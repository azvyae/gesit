/**
 * The words, when each line starts in its recording, and how the lines are spaced in the film. One narrator says all
 * of it. Between two lines a recording may hold a spoken direction ("casual"), which the times leave out.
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
            from: 0.8,
            name: "pain",
            rest: 0.45,
            text: "Sometimes one small thing on your computer takes a dozen clicks and three different apps.",
            to: 5.5,
        },
        {
            from: 5.6,
            name: "name",
            rest: 0.5,
            text: "Well, now there is Gesit. You just say it.",
            to: 8.85,
        },
        {
            from: 10.22,
            name: "said",
            rest: 0.55,
            text: "Say you ask it to open the calculator, and add 128 and 64.",
            to: 14.95,
        },
        {
            from: 15.38,
            name: "work",
            rest: 0.8,
            text: "Gesit looks at your screen, opens the app, and types for you. The answer is 192.",
            to: 20.6,
        },
        {
            from: 20.86,
            name: "asks",
            rest: 0.8,
            text: "When a step is risky, like deleting files, Gesit stops and asks first. You make the call.",
            to: 27.0,
        },
        {
            from: 27.31,
            name: "own",
            rest: 0.8,
            text: "Your voice becomes text on your own computer, and you choose the AI model behind it.",
            to: 31.9,
        },
        {
            from: 32.22,
            name: "end",
            rest: 2.2,
            text: "Gesit is free and open source, for Windows, Mac, and Linux. Download it now at gesit.azvya.dev.",
            to: 39.5,
        },
    ],
    id: [
        {
            from: 0,
            name: "pain",
            rest: 0.4,
            text: "Buat satu hal kecil di laptop, kadang kamu harus klik belasan kali dan pindah-pindah aplikasi.",
            to: 5.83,
        },
        {
            from: 5.87,
            name: "name",
            rest: 0.45,
            text: "Nah, sekarang ada Gesit. Kamu tinggal ngomong.",
            to: 9.2,
        },
        {
            from: 9.33,
            name: "said",
            rest: 0.5,
            text: "Misalnya, kamu minta dia buka kalkulator, terus tambahin 128 sama 64.",
            to: 16.15,
        },
        {
            from: 16.36,
            name: "work",
            rest: 0.8,
            text: "Gesit lihat layarmu, buka aplikasinya, lalu ngetik sendiri. Hasilnya, 192.",
            to: 22.3,
        },
        {
            from: 22.6,
            name: "asks",
            rest: 0.8,
            text: "Kalau langkahnya berisiko, misalnya hapus file, Gesit berhenti dan nanya dulu. Kamu yang mutusin.",
            to: 28.7,
        },
        {
            from: 28.75,
            name: "own",
            rest: 0.8,
            text: "Suaramu diubah jadi teks di komputermu sendiri, dan model AI-nya bebas kamu pilih.",
            to: 34.05,
        },
        {
            from: 34.25,
            name: "end",
            rest: 2.2,
            text: "Gesit gratis dan open source, buat Windows, Mac, dan Linux. Unduh sekarang di gesit.azvya.dev.",
            to: 41.7,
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
        note: 'Music: "Wallpaper" by Kevin MacLeod (incompetech.com), CC BY 4.0. AI narrator.',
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
        note: 'Musik: "Wallpaper" oleh Kevin MacLeod (incompetech.com), CC BY 4.0. Narator suara AI.',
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
