/** Privacy, data processing and terms. Each exists in both languages. What they say comes from the program and this site: change both together. */
import type { Guide } from "./guides/types";
import { home, type Locale } from "./site";

export type LegalKey = "privacy" | "data" | "terms";

export interface Legal {
    slug: string;
    label: string;
    title: string;
    description: string;
    h1: string;
    lead: string;
    sections: Guide["sections"];
}

export const legalKeys: readonly LegalKey[] = ["privacy", "data", "terms"];

/** The day the present text took effect. */
export const legalDate: Record<Locale, string> = {
    en: "19 December 2026",
    id: "19 Desember 2026",
};

export const legal: Record<Locale, Record<LegalKey, Legal>> = {
    id: {
        privacy: {
            slug: "kebijakan-privasi",
            label: "Kebijakan privasi",
            title: "Kebijakan privasi Gesit, aplikasi dan situsnya",
            description:
                "Aplikasi Gesit jalan tanpa akun dan tanpa pelacak. Ini yang tetap di komputermu, yang dikirim ke AI yang kamu pakai, dan yang terjadi waktu kamu buka situs ini.",
            h1: "Kebijakan privasi",
            lead: "Pembuat Gesit nggak nerima data dari aplikasi ini. Nggak ada akun, nggak ada pelacak, dan nggak ada server milik kami di tengahnya.",
            sections: [
                {
                    h2: "Siapa yang bertanggung jawab",
                    p: [
                        "Gesit dibuat dan situs ini dikelola oleh Azvya Erstevan di Indonesia. Pertanyaan soal privasi bisa dikirim ke hi@azvya.dev.",
                    ],
                },
                {
                    h2: "Yang tetap di komputermu",
                    p: [
                        "Suara dari mikrofon, dan suara komputer kalau kamu nyalain, diubah jadi teks di komputermu sendiri, dan rekamannya nggak disimpan. Satu-satunya yang bikin suaranya keluar itu pengenal suara bawaan macOS, kalau kamu sendiri yang milih, yang pakai server Apple waktu Mac-nya nggak bisa ngerjain sendiri.",
                        "Pengaturan, ingatan Gesit, kunci API, dan catatan rapat disimpan sebagai file di folder penggunamu. File itu bisa kamu baca, ubah, dan hapus kapan aja. Ingatannya satu file berisi catatan pendek tentang kamu, komputermu, dan tiap aplikasi, termasuk apa yang pernah kamu minta di aplikasi itu. Clear memory ngosongin file itu dan nyisain satu cadangan di sebelahnya sampai dikosongin lagi berikutnya.",
                        "Server MCP, yaitu sambungan ke aplikasi AI-mu, mesin suara, dan model embedding cuma jalan di komputermu. Semuanya nggak ngirim apa pun ke pembuat Gesit.",
                        "Omonganmu nggak dicatat ke log, kecuali kamu sendiri nyalain log detail buat nyari masalah.",
                    ],
                },
                {
                    h2: "Yang dikirim ke AI yang kamu pakai",
                    p: [
                        "Buat ngerjain permintaan, Gesit nerusin beberapa hal ke AI yang kamu pilih di pengaturan. Isinya teks permintaanmu, gambar layar, bagian ingatan Gesit yang nyambung, daftar aplikasi, nama folder di folder home, dan isi file teks yang dibutuhin. Catatan ingatan aplikasi AI yang kamu pilih juga ikut kalau Gesit bacanya nyala. Buat Claude Code, Codex, OpenCode, dan Antigravity CLI itu nyala dari awal, buat API biasa mati kecuali kamu nyalain.",
                        "Kalau permintaannya kamu tulis di aplikasi AI yang pakai Gesit, aplikasi itu nerima apa yang dia minta dari Gesit. Misalnya gambar layar, isi file, atau catatan dari ingatan Gesit.",
                        "Kalau kamu nyalain fitur dengerin suara komputer, teks yang diputar komputer beberapa menit terakhir ikut tiap permintaan. Kalau Assist nyala, obrolan beberapa menit terakhir dan yang kamu bilang lagi kamu urusin, termasuk isi file atau folder yang kamu kasih, cuma dikirim waktu kamu klik gelembung atau nanya di panel, dengan gambar layar buat gelembung kode. Waktu Assist dimatiin, obrolannya dikirim buat nulis catatan. Dua fitur itu mati sampai kamu nyalain.",
                        "Setelah sampai di sana, data itu ngikutin kebijakan privasi penyedia AI tersebut. Beberapa model gratis bisa makai kiriman buat melatih modelnya, jadi cek dulu aturannya sebelum ngerjain hal yang rahasia. Kalau modelnya jalan lokal, semua itu nggak keluar dari komputermu.",
                    ],
                },
                {
                    h2: "Akun AI kamu",
                    p: [
                        "Waktu Gesit dipakai bareng Claude Code, Codex, OpenCode, atau Antigravity CLI, kamu login di aplikasi itu sendiri. Gesit nggak minta, baca, atau nyimpen akun, password, dan token loginnya.",
                    ],
                },
                {
                    h2: "Situs ini",
                    p: [
                        "Situs ini nggak pakai cookie, iklan, atau alat analitik.",
                        "Halamannya dikirim lewat Cloudflare. Kayak semua layanan hosting, Cloudflare memproses alamat IP, jenis browser, dan halaman yang diminta buat nganterin halaman dan nahan serangan.",
                        "Tombol unduh mengarah ke GitHub dan tombol dukungan mengarah ke Ko-fi. Di sana berlaku kebijakan privasi mereka.",
                        "Formulir masukan dijalanin oleh PingPolls dan baru dimuat waktu kamu mencet tombolnya. Setelah itu PingPolls nerima alamat IP dan jawabanmu, dan jawabannya bisa diolah pakai AI. Mikrofon cuma dipakai kalau kamu milih jawab pakai suara dan browser kamu izinin.",
                    ],
                },
                {
                    h2: "Email dan hak kamu",
                    p: [
                        "Kalau kamu kirim email, alamat dan isinya cuma dipakai buat ngebalas. Kamu boleh minta lihat, perbaiki, atau hapus data itu lewat alamat yang sama.",
                        "Buat data di komputermu, kamu nggak perlu izin siapa pun. Hapus file Gesit atau copot aplikasinya, dan datanya hilang.",
                    ],
                },
                {
                    h2: "Kalau kebijakan ini berubah",
                    p: [
                        "Versi terbaru selalu ada di halaman ini beserta tanggalnya. Riwayat perubahannya bisa dilihat di repositori GitHub.",
                    ],
                },
            ],
        },
        data: {
            slug: "pemrosesan-data",
            label: "Pemrosesan data",
            title: "Pemrosesan data di Gesit, siapa ngolah apa",
            description:
                "Daftar data yang dipakai Gesit, di mana diolah, buat apa, dan berapa lama disimpan. Termasuk peran penyedia AI pilihanmu dan layanan yang dipakai situs ini.",
            h1: "Pemrosesan data",
            lead: "Halaman ini buat kamu yang butuh rincian, misalnya sebelum dipakai di kantor. Isinya data apa yang diolah, di mana, dan oleh siapa.",
            sections: [
                {
                    h2: "Data di aplikasi Gesit",
                    p: [
                        "Semua pengolahan di tabel ini terjadi atas perintahmu. Nggak ada satu pun yang lewat server pembuat Gesit.",
                    ],
                    table: {
                        head: ["", "Diolah di", "Buat apa", "Disimpan"],
                        rows: [
                            [
                                "Suara mikrofon dan suara komputer",
                                "Komputermu. Juga Apple kalau kamu milih pengenal suara macOS",
                                "Diubah jadi teks",
                                "Nggak disimpan oleh Gesit",
                            ],
                            [
                                "Teks permintaan",
                                "Komputermu dan AI pilihanmu",
                                "Ngerjain permintaan",
                                "Di memori selama Gesit jalan",
                            ],
                            [
                                "Gambar layar",
                                "Komputermu dan AI pilihanmu",
                                "Tahu harus ngeklik di mana",
                                "Di memori. Codex dan perintah buatanmu nerima gambar terakhir sebagai file sementara",
                            ],
                            [
                                "Ingatan Gesit",
                                "Komputermu. Bagian yang nyambung dikirim ke AI pilihanmu",
                                "Ngerti kebiasaanmu, komputermu, dan letak barang di aplikasi",
                                "Di komputermu sampai kamu hapus atau kosongin, dengan satu cadangan sesudah dikosongin",
                            ],
                            [
                                "Catatan ingatan aplikasi AI-mu",
                                "Dibaca di komputermu dan dikirim ke AI pilihanmu",
                                "Tahu apa yang udah dicatat aplikasi AI-mu",
                                "Cuma dibaca, nggak disimpan Gesit",
                            ],
                            [
                                "Isi file teks",
                                "Komputermu dan AI pilihanmu",
                                "Jawab permintaan yang butuh file itu",
                                "Filenya tetap di tempatnya",
                            ],
                            [
                                "Transkrip dan catatan Assist",
                                "Komputermu, dan AI pilihanmu waktu kamu klik gelembung, nanya di panel, atau matiin Assist",
                                "Cuma kalau Assist kamu nyalain",
                                "Di folder Documents sampai kamu hapus",
                            ],
                            [
                                "Kunci API",
                                "Komputermu",
                                "Nyambung ke penyedia yang kamu atur",
                                "Di file pengaturan sampai kamu hapus",
                            ],
                        ],
                    },
                },
                {
                    h2: "Siapa berperan apa",
                    p: [
                        "Kamu, atau organisasimu, yang nentuin data apa yang diolah dan buat apa. Pembuat Gesit cuma nyediain programnya dan nggak nerima datanya.",
                        "Penyedia AI yang kamu pilih mengolah data yang dikirim ke sana berdasarkan perjanjianmu dengan mereka. Kalau organisasimu butuh perjanjian pemrosesan data, buat perjanjian itu langsung dengan penyedia AI tersebut.",
                    ],
                },
                {
                    h2: "Layanan lain yang bisa kehubung",
                    p: [
                        "Layanan ini nerima alamat IP dan data teknis biasa waktu komputermu nyambung ke sana.",
                    ],
                    table: {
                        head: ["", "Kapan", "Buat apa"],
                        rows: [
                            [
                                "Cloudflare",
                                "Waktu kamu buka situs ini",
                                "Ngirim halaman dan video",
                            ],
                            [
                                "GitHub",
                                "Waktu kamu ngunduh Gesit, waktu Gesit ngunduh mesin suara atau program model embedding, dan waktu kamu ngecek versi baru",
                                "Nyimpen file rilis",
                            ],
                            [
                                "Hugging Face",
                                "Waktu Gesit ngunduh model suara atau model embedding",
                                "Nyimpen file model",
                            ],
                            [
                                "Apple",
                                "Cuma kalau kamu milih pengenal suara bawaan macOS dan suaranya diproses di server Apple",
                                "Ngubah suara jadi teks",
                            ],
                            [
                                "npm registry",
                                "Cuma waktu kamu ngecek versi baru",
                                "Ngasih tahu versi terbaru Claude Code, Codex, dan OpenCode",
                            ],
                            [
                                "Google",
                                "Cuma waktu kamu ngecek versi baru",
                                "Ngasih tahu versi terbaru Antigravity CLI",
                            ],
                            [
                                "Ko-fi",
                                "Cuma kalau kamu buka halaman dukungannya",
                                "Nerima dukungan",
                            ],
                            [
                                "PingPolls",
                                "Cuma kalau kamu buka formulir masukan",
                                "Nampung jawabanmu",
                            ],
                        ],
                    },
                },
                {
                    h2: "Data di luar negeri",
                    p: [
                        "Banyak penyedia AI dan layanan di atas punya server di luar Indonesia. Kalau datanya harus tetap di dalam komputer atau jaringanmu, pakai model lokal.",
                    ],
                },
                {
                    h2: "Pengamannya",
                    p: [
                        "File pengaturan dan ingatan cuma bisa dibaca penggunamu. Kunci API cuma dikirim lewat koneksi terenkripsi, kecuali ke komputer atau jaringanmu sendiri.",
                        "File yang kelihatan berisi password atau kunci privat nggak dibaca. Langkah berisiko berhenti dan nunggu jawabanmu.",
                        "Nggak ada pengaman yang sempurna. Tutup dulu jendela yang rahasia sebelum minta tolong, karena gambar layarnya ikut dikirim.",
                    ],
                },
            ],
        },
        terms: {
            slug: "ketentuan",
            label: "Ketentuan penggunaan",
            title: "Ketentuan penggunaan Gesit dan situsnya",
            description:
                "Aturan main makai Gesit, dari lisensi MIT, tanggung jawab waktu dia ngeklik buat kamu, aturan penyedia AI, sampai dukungan sukarela lewat Ko-fi.",
            h1: "Ketentuan penggunaan",
            lead: "Aplikasi Gesit gratis dan open source, dan halaman ini berlaku buat aplikasi dan situs ini. Dengan makai Gesit atau situs ini, kamu setuju sama ketentuan di bawah.",
            sections: [
                {
                    h2: "Lisensi",
                    p: [
                        "Kode Gesit dirilis dengan lisensi MIT. Kamu boleh makai, ngubah, dan nyebarin, termasuk buat kerjaan komersial, asal teks lisensinya ikut disertakan. Kalau ada yang beda antara halaman ini dan lisensi MIT soal kodenya, lisensi MIT yang berlaku.",
                    ],
                },
                {
                    h2: "Tanggung jawab kamu",
                    p: [
                        "Gesit ngeklik dan ngetik di komputermu atas permintaanmu. AI bisa salah dengar dan salah langkah, jadi perhatiin layarnya, baca dulu sebelum mencet Allow, dan simpan cadangan buat file penting.",
                        "Pakai Gesit cuma di komputer dan akun yang memang boleh kamu pakai. Jangan dipakai buat ngelanggar hukum, masuk ke akun orang lain, nipu, atau ngakalin batasan sebuah layanan.",
                        "Kalau kamu makai Assist waktu ngobrol sama orang lain, kasih tahu mereka bahwa omongannya dicatat, dan minta izin kalau aturannya mengharuskan.",
                    ],
                },
                {
                    h2: "AI pilihanmu punya aturan sendiri",
                    p: [
                        "Aplikasi Gesit nggak nyertain model atau akun AI. Kamu masang, login, dan bayar langsung ke penyedianya, dan pemakaianmu tunduk ke ketentuan mereka, termasuk soal kuota.",
                        "Gesit ngejalanin aplikasi AI itu apa adanya di komputermu, atau aplikasi itu yang pakai Gesit sebagai alat. Yang dikerjain aplikasi itu di luar Gesit nggak lewat pengecekan Gesit. Jangan pakai Gesit buat bagi-bagi akun, jual akses, atau ngelewatin batas paket.",
                    ],
                },
                {
                    h2: "Gratis, tanpa ada yang dijual",
                    p: [
                        "Aplikasinya gratis, kodenya terbuka, dan jalan tanpa akun. Nggak ada yang dijual di dalamnya, dan nggak ada fitur yang dikunci.",
                    ],
                },
                {
                    h2: "Tanpa jaminan",
                    p: [
                        "Gesit masih versi awal dan disediain apa adanya, tanpa jaminan apa pun. Sejauh diizinkan hukum, pembuatnya nggak bertanggung jawab atas data hilang, biaya pemakaian AI, atau kerugian lain dari pemakaian Gesit.",
                        "Ketentuan ini nggak ngurangin hak yang dijamin hukum buat kamu sebagai konsumen.",
                    ],
                },
                {
                    h2: "Nama dan merek",
                    p: [
                        "Nama produk dan logo di situs ini milik pemiliknya masing-masing. Gesit nggak berafiliasi, disponsori, atau didukung resmi oleh mereka.",
                    ],
                },
                {
                    h2: "Dukungan lewat Ko-fi",
                    p: [
                        "Dukungan sifatnya sukarela dan diproses oleh Ko-fi. Itu nggak beli fitur, prioritas, atau layanan tertentu. Semua fitur aplikasinya memang gratis.",
                    ],
                },
                {
                    h2: "Perubahan dan kontak",
                    p: [
                        "Ketentuan ini bisa berubah. Versi terbaru ada di halaman ini beserta tanggalnya, dan riwayatnya ada di repositori GitHub. Kalau ada pertanyaan, kirim email ke hi@azvya.dev.",
                    ],
                },
            ],
        },
    },
    en: {
        privacy: {
            slug: "privacy",
            label: "Privacy policy",
            title: "Privacy policy for the Gesit app and website",
            description:
                "The Gesit app needs no account and has no tracking. What stays on your computer, what goes to the AI you use, and what happens when you visit this site.",
            h1: "Privacy policy",
            lead: "The maker of Gesit receives no data from the app. There is no account, no tracking and no server of ours in between.",
            sections: [
                {
                    h2: "Who is responsible",
                    p: [
                        "Gesit is made and this site is run by Azvya Erstevan in Indonesia. Questions about privacy can go to hi@azvya.dev.",
                    ],
                },
                {
                    h2: "What stays on your computer",
                    p: [
                        "Sound from the microphone, and from the computer when you turn that on, is turned into text on your own computer, and the recording is not kept. The one thing that sends the sound out is the recognizer built into macOS, if you pick it yourself, which uses Apple's servers where the Mac cannot do the work by itself.",
                        "Settings, Gesit's memory, API keys and meeting notes are files in your user folder. You can read, change and delete them at any time. The memory is one file of short notes about you, your computer and each application, including what you asked for in it. Clear memory empties it and keeps one backup beside it until the next clear.",
                        "The MCP server, which is the link to your AI app, the speech engine and the embedding model run only on your computer. They send nothing to the maker of Gesit.",
                        "What you say is not written to a log, unless you turn on the detailed log yourself to look for a problem.",
                    ],
                },
                {
                    h2: "What goes to the AI you use",
                    p: [
                        "To carry out a request, Gesit passes a few things to the AI chosen in your settings. These are the text of your request, a picture of the screen, the parts of Gesit's memory that fit, the list of applications, the folder names in your home folder, and the text files the request needs. The memory notes of the AI app you picked go along when Gesit reads them, which is on from the start for Claude Code, Codex, OpenCode and Antigravity CLI and off for a plain API unless you turn it on.",
                        "When you ask in an AI app that uses Gesit, that app receives what it asks Gesit for, such as a picture of the screen, a file or a note from Gesit's memory.",
                        "If you turn on listening to the computer's sound, the text of what it played in the last minutes goes along with each request. With Assist on, the talk of the last minutes and what you said you are busy with, the text of a file or folder you gave it included, is sent only when you click a bubble or ask in the panel, with a picture of the screen for the code bubble. When you turn Assist off, the talk is sent to write the notes. Both are off until you turn them on.",
                        "Once there, that data follows the privacy policy of that AI provider. Some free models may use what they are sent for training, so check their rules before you work on something confidential. With a model that runs locally, none of this leaves your computer.",
                    ],
                },
                {
                    h2: "Your AI account",
                    p: [
                        "When you use Gesit with Claude Code, Codex, OpenCode or Antigravity CLI, you sign in inside that app. Gesit does not ask for, read or store the account, its password or its tokens.",
                    ],
                },
                {
                    h2: "This website",
                    p: [
                        "This site uses no cookies, ads or analytics.",
                        "Its pages are delivered by Cloudflare. Like any hosting service, Cloudflare processes the IP address, the kind of browser and the page asked for, to deliver the page and to hold off attacks.",
                        "The download buttons lead to GitHub and the support buttons to Ko-fi. Their own privacy policies apply there.",
                        "The feedback form is run by PingPolls and loads only when you press its button. From then on PingPolls receives your IP address and your answers, which may be processed with AI. The microphone is used only if you choose to answer by voice and your browser allows it.",
                    ],
                },
                {
                    h2: "Email and your rights",
                    p: [
                        "If you send an email, its address and content are only used to answer you. You can ask to see, correct or delete that data at the same address.",
                        "For the data on your computer you need nobody's permission. Delete Gesit's files or remove the app, and the data is gone.",
                    ],
                },
                {
                    h2: "When this policy changes",
                    p: [
                        "The current version is always on this page with its date. Earlier versions can be seen in the GitHub repository.",
                    ],
                },
            ],
        },
        data: {
            slug: "data-processing",
            label: "Data processing",
            title: "Data processing in Gesit, and who handles what",
            description:
                "The data Gesit uses, where it is processed, what for and how long it is kept. Includes the role of your AI provider and the services behind this site.",
            h1: "Data processing",
            lead: "This page is for anyone who needs the details, for example before using Gesit at work. It lists which data is processed, where and by whom.",
            sections: [
                {
                    h2: "Data in the Gesit app",
                    p: [
                        "Everything in this table is processed because you asked for it. None of it passes through a server of Gesit's maker.",
                    ],
                    table: {
                        head: ["", "Processed on", "What for", "Kept"],
                        rows: [
                            [
                                "Microphone and computer sound",
                                "Your computer. Also Apple, if you pick the recognizer of macOS",
                                "Turned into text",
                                "Not kept by Gesit",
                            ],
                            [
                                "Text of a request",
                                "Your computer and the AI you pick",
                                "Carrying out the request",
                                "In memory while Gesit runs",
                            ],
                            [
                                "Picture of the screen",
                                "Your computer and the AI you pick",
                                "Knowing where to click",
                                "In memory. Codex and commands of your own get the latest picture as a temporary file",
                            ],
                            [
                                "Gesit's memory",
                                "Your computer. The parts that fit go to the AI you pick",
                                "Knowing your habits, your computer and where things are in an application",
                                "On your computer until you delete or clear it, with one backup after a clear",
                            ],
                            [
                                "Memory notes of your AI app",
                                "Read on your computer and sent to the AI you pick",
                                "Knowing what your AI app has noted already",
                                "Only read, never kept by Gesit",
                            ],
                            [
                                "Contents of text files",
                                "Your computer and the AI you pick",
                                "Answering requests that need the file",
                                "The file stays where it is",
                            ],
                            [
                                "Assist transcripts and notes",
                                "Your computer, and the AI you pick when you click a bubble, ask in the panel or turn Assist off",
                                "Only when you turn on Assist",
                                "In your Documents folder until you delete them",
                            ],
                            [
                                "API keys",
                                "Your computer",
                                "Reaching the provider you set up",
                                "In the settings files until you delete them",
                            ],
                        ],
                    },
                },
                {
                    h2: "Who has which role",
                    p: [
                        "You, or your organisation, decide which data is processed and why. The maker of Gesit only supplies the program and receives none of that data.",
                        "The AI provider you pick processes what is sent to it under your agreement with them. If your organisation needs a data processing agreement, make it with that provider directly.",
                    ],
                },
                {
                    h2: "Other services that may be reached",
                    p: [
                        "These services receive an IP address and the usual technical data when your computer connects to them.",
                    ],
                    table: {
                        head: ["", "When", "What for"],
                        rows: [
                            [
                                "Cloudflare",
                                "When you open this site",
                                "Delivers pages and videos",
                            ],
                            [
                                "GitHub",
                                "When you download Gesit, when Gesit downloads a speech engine or the program of an embedding model, and when you check for a new version",
                                "Holds the release files",
                            ],
                            [
                                "Hugging Face",
                                "When Gesit downloads a speech model or an embedding model",
                                "Holds the model files",
                            ],
                            [
                                "Apple",
                                "Only when you pick the recognizer built into macOS and Apple handles the speech on its servers",
                                "Turns speech into text",
                            ],
                            [
                                "npm registry",
                                "Only when you check for a new version",
                                "Says the newest version of Claude Code, Codex and OpenCode",
                            ],
                            [
                                "Google",
                                "Only when you check for a new version",
                                "Says the newest version of Antigravity CLI",
                            ],
                            [
                                "Ko-fi",
                                "Only when you open the support page",
                                "Receives the support",
                            ],
                            [
                                "PingPolls",
                                "Only when you open the feedback form",
                                "Collects your answers",
                            ],
                        ],
                    },
                },
                {
                    h2: "Data in other countries",
                    p: [
                        "Many AI providers and the services above have servers in other countries. If data has to stay on your computer or in your network, use a local model.",
                    ],
                },
                {
                    h2: "How it is protected",
                    p: [
                        "Settings and memory can be read by your user only. API keys are sent over encrypted connections, except to your own computer or network.",
                        "Files that appear to hold passwords or private keys are not read. Risky steps stop and wait for your answer.",
                        "No protection is perfect. Close confidential windows before you ask for help, because the picture of the screen is sent along.",
                    ],
                },
            ],
        },
        terms: {
            slug: "terms",
            label: "Terms of use",
            title: "Terms of use for Gesit and this website",
            description:
                "The rules for using Gesit, from the MIT license and your part when it clicks for you, to the terms of your AI provider and voluntary support on Ko-fi.",
            h1: "Terms of use",
            lead: "The Gesit app is free and open source, and this page covers the app and this site. By using Gesit or this site you agree to the terms below.",
            sections: [
                {
                    h2: "License",
                    p: [
                        "Gesit's code is released under the MIT license. You may use, change and share it, for commercial work too, as long as the license text goes with it. Where this page and the MIT license differ about the code, the MIT license applies.",
                    ],
                },
                {
                    h2: "Your part",
                    p: [
                        "Gesit clicks and types on your computer because you asked it to. An AI can mishear and take a wrong step, so watch the screen, read before you press Allow, and keep backups of important files.",
                        "Use Gesit only on computers and accounts you are allowed to use. Do not use it to break the law, get into other people's accounts, deceive anyone or get around the limits of a service.",
                        "If you use Assist while you talk with other people, tell them that what they say is written down, and ask for consent where the rules require it.",
                    ],
                },
                {
                    h2: "Your AI has its own terms",
                    p: [
                        "The Gesit app comes without an AI model or account. You install your AI, sign in and pay the provider directly, and your use follows their terms, limits included.",
                        "Gesit runs that AI app unchanged on your computer, or the app uses Gesit as a tool. What the app does outside Gesit does not pass through Gesit's checks. Do not use Gesit to share accounts, sell access or get past the limits of a plan.",
                    ],
                },
                {
                    h2: "Free, with nothing sold",
                    p: [
                        "The app is free, its code is open and it runs without an account. Nothing in it is sold, and no feature is locked.",
                    ],
                },
                {
                    h2: "No warranty",
                    p: [
                        "Gesit is an early version and is provided as it is, without warranty of any kind. As far as the law allows, its maker is not liable for lost data, AI usage costs or other damage from using Gesit.",
                        "These terms do not reduce the rights the law guarantees you as a consumer.",
                    ],
                },
                {
                    h2: "Names and trademarks",
                    p: [
                        "Product names and logos on this site belong to their owners. Gesit is not affiliated with, sponsored by or endorsed by any of them.",
                    ],
                },
                {
                    h2: "Support on Ko-fi",
                    p: [
                        "Support is voluntary and handled by Ko-fi. It does not buy a feature, priority or a service. Every feature of the app is free.",
                    ],
                },
                {
                    h2: "Changes and contact",
                    p: [
                        "These terms may change. The current version is on this page with its date, and earlier ones are in the GitHub repository. Questions can go to hi@azvya.dev.",
                    ],
                },
            ],
        },
    },
};

export const legalPath = (locale: Locale, key: LegalKey) =>
    home[locale] + legal[locale][key].slug;
