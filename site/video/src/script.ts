/** The words, when each line starts in its recording, and how the lines are spaced in the film. */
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
            from: 0,
            name: "pain",
            rest: 0.45,
            text: "Sometimes one small thing on your computer takes a dozen clicks and three different apps.",
            to: 4.42,
        },
        {
            from: 4.45,
            name: "name",
            rest: 0.5,
            text: "Well, now there is Gesit. You just say it.",
            to: 6.85,
        },
        {
            from: 6.88,
            name: "said",
            rest: 0.55,
            text: "Open the calculator, and add one hundred twenty-eight and sixty-four.",
            to: 9.92,
        },
        {
            from: 9.95,
            name: "work",
            rest: 0.8,
            text: "Gesit looks at your screen, opens the app, and types for you. The answer is one hundred ninety-two.",
            to: 15.05,
        },
        {
            from: 15.15,
            name: "asks",
            rest: 0.8,
            text: "When a step is risky, like deleting files, Gesit stops and asks first. You make the call.",
            to: 20.55,
        },
        {
            from: 20.6,
            name: "own",
            rest: 0.8,
            text: "Your voice becomes text on your own computer, and you choose the AI model behind it.",
            to: 24.92,
        },
        {
            from: 24.95,
            name: "end",
            rest: 2.2,
            text: "Gesit is free and open source, for Windows, Mac, and Linux. Download it now at gesit dot azvya dot dev.",
            to: 31.06,
        },
    ],
    id: [
        {
            from: 0,
            name: "pain",
            rest: 0.4,
            text: "Buat satu hal kecil di laptop, kadang kamu harus klik belasan kali dan pindah-pindah aplikasi.",
            to: 5.1,
        },
        {
            from: 5.12,
            name: "name",
            rest: 0.45,
            text: "Nah, sekarang ada Gesit. Kamu tinggal ngomong.",
            to: 9.15,
        },
        {
            from: 9.2,
            name: "said",
            rest: 0.5,
            text: "Buka kalkulator, terus tambahin seratus dua puluh delapan sama enam puluh empat.",
            to: 13.9,
        },
        {
            from: 13.93,
            name: "work",
            rest: 0.8,
            text: "Gesit lihat layarmu, buka aplikasinya, lalu ngetik sendiri. Hasilnya, seratus sembilan puluh dua.",
            to: 20.4,
        },
        {
            from: 20.42,
            name: "asks",
            rest: 0.8,
            text: "Kalau langkahnya berisiko, misalnya hapus file, Gesit berhenti dan nanya dulu. Kamu yang mutusin.",
            to: 26.78,
        },
        {
            from: 26.8,
            name: "own",
            rest: 0.8,
            text: "Suaramu diubah jadi teks di komputermu sendiri, dan model AI-nya bebas kamu pilih.",
            to: 32.25,
        },
        {
            from: 32.27,
            name: "end",
            rest: 2.2,
            text: "Gesit gratis dan open source, buat Windows, Mac, dan Linux. Unduh sekarang di gesit titik azvya titik dev.",
            to: 40.28,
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
        models: ["Hosted model", "Your own CLI agent", "Local model"],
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
        models: ["Model online", "Agen CLI punyamu", "Model lokal"],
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
