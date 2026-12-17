/** Privacy, data processing and terms. Each exists in both languages. What they say comes from the program and this site: change both together. */
import type { Guide } from "./guides/types";
import { cloud, home, type Locale } from "./site";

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
    en: "17 December 2026",
    id: "17 Desember 2026",
};

export const legal: Record<Locale, Record<LegalKey, Legal>> = {
    id: {
        privacy: {
            slug: "kebijakan-privasi",
            label: "Kebijakan privasi",
            title: "Kebijakan privasi Gesit, aplikasi dan situsnya",
            description:
                "Aplikasi Gesit jalan tanpa akun dan tanpa pelacak. Ini yang tetap di komputermu, yang dikirim ke AI yang kamu pakai, dan yang diterima Gesit Cloud kalau nyala.",
            h1: "Kebijakan privasi",
            lead: "Selama Gesit Cloud mati, pembuat Gesit nggak nerima data dari aplikasi ini. Nggak ada akun, nggak ada pelacak, dan nggak ada server milik kami di tengahnya. Gesit Cloud itu tambahan berbayar yang nggak wajib. Dia butuh akun, dan selama nyala dia nerima rekaman yang kamu ucapin buat keputusan cepat.",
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
                        "Suara dari mikrofon diubah jadi teks di komputermu sendiri, dan rekamannya nggak disimpan. Ada tiga hal yang bikin suaranya keluar dari komputer, dan semuanya kamu sendiri yang nyalain. Pertama Gesit Cloud, yang dijelasin di bawah. Kedua server suara yang kamu pilih. Ketiga pengenal suara bawaan macOS, yang buat beberapa bahasa pakai server Apple.",
                        "Pengaturan, ingatan Gesit, kunci API, dan catatan rapat disimpan sebagai file di folder penggunamu. File itu bisa kamu baca, ubah, dan hapus kapan aja. File ingatannya berisi catatan tentang kamu, komputermu, dan tiap aplikasi, termasuk apa yang pernah kamu minta di aplikasi itu.",
                        "Pendamping browser dan server MCP, yaitu sambungan ke aplikasi AI-mu, cuma jalan di komputermu. Keduanya nggak ngirim apa pun ke pembuat Gesit.",
                        "Omonganmu nggak dicatat ke log, kecuali kamu sendiri nyalain log detail buat nyari masalah.",
                    ],
                },
                {
                    h2: "Yang dikirim ke AI yang kamu pakai",
                    p: [
                        "Buat ngerjain permintaan, Gesit nerusin beberapa hal ke AI yang kamu pilih di pengaturan. Isinya teks permintaanmu, gambar layar, bagian ingatan Gesit yang nyambung, daftar aplikasi, nama folder di folder home, dan isi file teks yang dibutuhin.",
                        "Kalau permintaannya kamu tulis di aplikasi AI yang pakai Gesit, aplikasi itu nerima apa yang dia minta dari Gesit. Misalnya gambar layar, isi file, atau catatan dari ingatan Gesit. Kalau pendamping browsernya dipakai, teks halaman di tab yang kamu kasih juga ikut.",
                        "Kalau kamu nyalain fitur dengerin suara komputer atau Assist, teks obrolannya ikut dikirim. Dengan Assist, isi file atau folder yang kamu kasih juga ikut. Dua fitur itu mati sampai kamu nyalain.",
                        "Setelah sampai di sana, data itu ngikutin kebijakan privasi penyedia AI tersebut. Beberapa model gratis bisa makai kiriman buat melatih modelnya, jadi cek dulu aturannya sebelum ngerjain hal yang rahasia. Kalau modelnya jalan lokal, semua itu nggak keluar dari komputermu.",
                    ],
                },
                {
                    h2: "Kalau kamu nyalain Gesit Cloud",
                    p: [
                        "Gesit Cloud itu layanan berbayar yang terpisah buat keputusan cepat, yaitu milah omonganmu itu perintah, sesuatu yang perlu ditulis, sesuatu yang perlu dipikirin, atau bukan buat Gesit. Dia nggak mikir dan nggak nulis. Itu tetap dikerjain AI-mu sendiri. Gesit Cloud belum dijual, dan mati sampai kamu sendiri yang nyambungin. Sebelum disambungin, aplikasinya nunjukin dulu apa aja yang bakal dikirim dan nunggu kamu setuju.",
                        "Selama nyala, tiap kamu ngomong ke Gesit, ini yang dikirim ke Gesit Cloud lalu ke Cloudflare. Rekaman yang kamu ucapin, teksnya kalau Gesit udah punya, judul jendela yang lagi di depan, permintaan terakhirmu dan hasilnya, perintah yang tersedia, dan catatan pendek dari ingatan Gesit soal komputer dan aplikasi itu. Gambar layar cuma ikut kalau kamu izinin terpisah.",
                        "Semua itu dipakai buat satu keputusan cepat, dan isinya nggak disimpan di sana. Suaramu juga tetap diubah jadi teks di komputermu. Waktu nyambungin, nama komputer dan sistemnya ikut dikirim. Kalau Gesit Cloud kamu matiin, rekamannya nggak dikirim lagi ke sana.",
                        "Komputermu nyimpen satu kunci akses buat sambungannya, di file yang cuma bisa dibaca penggunamu. Akun, pembelian, dan lama penyimpanan data di sana diatur dokumen Gesit Cloud sendiri.",
                    ],
                    links: [
                        {
                            name: "Kebijakan privasi Gesit Cloud",
                            url: cloud.id.privacy,
                        },
                        {
                            name: "Syarat dan ketentuan Gesit Cloud",
                            url: cloud.id.terms,
                        },
                        {
                            name: "Kebijakan refund Gesit Cloud",
                            url: cloud.id.refund,
                        },
                        {
                            name: "Daftar subprosesor Gesit Cloud",
                            url: cloud.id.subprocessors,
                        },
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
                        "Semua pengolahan di tabel ini terjadi atas perintahmu. Selama Gesit Cloud mati, nggak ada satu pun yang lewat server pembuat Gesit. Kalau kamu nyalain, baca juga bagian sesudahnya.",
                    ],
                    table: {
                        head: ["", "Diolah di", "Buat apa", "Disimpan"],
                        rows: [
                            [
                                "Suara mikrofon",
                                "Komputermu. Juga Gesit Cloud, server suara, atau Apple kalau kamu nyalain itu",
                                "Diubah jadi teks, dan buat keputusan cepat di Gesit Cloud",
                                "Nggak disimpan oleh Gesit atau Gesit Cloud",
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
                                "File ingatan dan kosakata",
                                "Komputermu. Bagian yang nyambung dikirim ke AI pilihanmu",
                                "Ngerti kebiasaanmu, komputermu, dan letak barang di aplikasi",
                                "Di komputermu sampai kamu hapus",
                            ],
                            [
                                "Teks halaman web",
                                "Komputermu dan AI pilihanmu",
                                "Kerja di tab yang kamu kasih lewat pendamping browser",
                                "Nggak disimpan",
                            ],
                            [
                                "Isi file teks",
                                "Komputermu dan AI pilihanmu",
                                "Jawab permintaan yang butuh file itu",
                                "Filenya tetap di tempatnya",
                            ],
                            [
                                "Transkrip dan catatan Assist",
                                "Komputermu dan AI pilihanmu",
                                "Cuma kalau Assist kamu nyalain",
                                "Di folder Documents sampai kamu hapus",
                            ],
                            [
                                "Kunci API dan kunci akses Gesit Cloud",
                                "Komputermu",
                                "Nyambung ke penyedia yang kamu atur",
                                "Di file pengaturan sampai kamu hapus",
                            ],
                        ],
                    },
                },
                {
                    h2: "Data di Gesit Cloud",
                    p: [
                        "Gesit Cloud cuma bikin keputusan cepat dan nggak ngegantiin AI pilihanmu. Selama nyala, yang dikirim ke servernya lalu ke Cloudflare itu rekaman yang kamu ucapin, teksnya kalau udah ada, judul jendela di depan, permintaan terakhir dan hasilnya, perintah yang tersedia, dan catatan pendek dari ingatan Gesit. Gambar layar cuma ikut kalau kamu izinin. Isinya nggak disimpan di sana. Yang disimpan di sana antara lain akun, komputer yang tersambung, pembelian, catatan pemakaian, dan kredit tersisa.",
                        "Rinciannya, termasuk berapa lama disimpan dan siapa aja penyedianya, ada di dokumen Gesit Cloud.",
                    ],
                    links: [
                        {
                            name: "Kebijakan privasi Gesit Cloud",
                            url: cloud.id.privacy,
                        },
                        {
                            name: "Syarat dan ketentuan Gesit Cloud",
                            url: cloud.id.terms,
                        },
                        {
                            name: "Kebijakan refund Gesit Cloud",
                            url: cloud.id.refund,
                        },
                        {
                            name: "Daftar subprosesor Gesit Cloud",
                            url: cloud.id.subprocessors,
                        },
                    ],
                },
                {
                    h2: "Siapa berperan apa",
                    p: [
                        "Kamu, atau organisasimu, yang nentuin data apa yang diolah dan buat apa. Selama Gesit Cloud mati, pembuat Gesit cuma nyediain programnya dan nggak nerima datanya. Di Gesit Cloud kami ikut mengolah datanya, dan perannya dijelasin di dokumen Gesit Cloud.",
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
                                "Waktu kamu ngunduh Gesit, waktu Gesit ngunduh mesin suara, dan waktu kamu ngecek versi baru",
                                "Nyimpen file rilis",
                            ],
                            [
                                "Hugging Face",
                                "Waktu Gesit ngunduh model suara",
                                "Nyimpen file model",
                            ],
                            [
                                "Gesit Cloud",
                                "Cuma kalau kamu nyambungin dan nyalain",
                                "Keputusan cepat dan ngitung kredit",
                            ],
                            [
                                "Apple",
                                "Cuma kalau kamu milih pengenal suara bawaan macOS dan bahasanya diproses di server Apple",
                                "Ngubah suara jadi teks",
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
                        "Banyak penyedia AI dan layanan di atas punya server di luar Indonesia. Kalau datanya harus tetap di dalam komputer atau jaringanmu, pakai model lokal dan biarin Gesit Cloud mati.",
                    ],
                },
                {
                    h2: "Pengamannya",
                    p: [
                        "File pengaturan dan ingatan cuma bisa dibaca penggunamu. Kunci API dan kunci akses Gesit Cloud cuma dikirim lewat koneksi terenkripsi, kecuali ke komputer atau jaringanmu sendiri.",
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
            lead: "Aplikasi Gesit gratis dan open source, dan halaman ini berlaku buat aplikasi dan situs ini. Gesit Cloud punya ketentuan sendiri. Dengan makai Gesit atau situs ini, kamu setuju sama ketentuan di bawah.",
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
                    h2: "Aplikasi gratis dan Gesit Cloud",
                    p: [
                        "Aplikasinya gratis, kodenya terbuka, dan jalan tanpa akun. Gesit Cloud itu layanan berbayar yang terpisah, nggak wajib, dan belum dijual. Kerjanya cuma keputusan cepat. Mikir dan nulis tetap pakai AI-mu sendiri. Kalau nanti kamu pakai, kamu perlu akun di sana, beli kredit dengan sekali bayar, dan nggak ada langganan atau perpanjangan. Kreditnya nggak hangus. Kodenya nggak termasuk yang dirilis dengan lisensi MIT.",
                        "Gesit Cloud buat yang umurnya minimal 18 tahun dan nggak ditawarin di Wilayah Ekonomi Eropa, Inggris Raya, dan Swiss. Aplikasi gratisnya bisa dipakai di mana aja.",
                        "Pembelian kredit bisa dibatalin dalam 14 hari, dan harga kredit yang belum dipakai balik tanpa potongan. Tagihan yang salah atau pembelian yang nggak berfungsi dikembaliin penuh kapan aja.",
                        "Pembelian, kredit, dan pengembalian uang diatur dokumen Gesit Cloud. Kalau isinya beda dengan halaman ini soal Gesit Cloud, dokumen itu yang berlaku.",
                    ],
                    links: [
                        {
                            name: "Kebijakan privasi Gesit Cloud",
                            url: cloud.id.privacy,
                        },
                        {
                            name: "Syarat dan ketentuan Gesit Cloud",
                            url: cloud.id.terms,
                        },
                        {
                            name: "Kebijakan refund Gesit Cloud",
                            url: cloud.id.refund,
                        },
                        {
                            name: "Daftar subprosesor Gesit Cloud",
                            url: cloud.id.subprocessors,
                        },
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
                        "Dukungan sifatnya sukarela dan diproses oleh Ko-fi. Itu nggak beli fitur, prioritas, kredit Gesit Cloud, atau layanan tertentu. Semua fitur aplikasinya memang gratis.",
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
                "The Gesit app needs no account and has no tracking. What stays on your computer, what goes to the AI you use, and what Gesit Cloud receives while on.",
            h1: "Privacy policy",
            lead: "As long as Gesit Cloud is off, the maker of Gesit receives no data from the app. There is no account, no tracking and no server of ours in between. Gesit Cloud is an optional paid extra. It needs an account, and while it is on it receives the recording of what you say, to make quick decisions.",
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
                        "Sound from the microphone is turned into text on your own computer, and the recording is not kept. Three things send the sound out, and you turn each of them on yourself. The first is Gesit Cloud, explained below. The second is a speech server you choose. The third is the recognizer built into macOS, which uses Apple's servers for some languages.",
                        "Settings, Gesit's memory, API keys and meeting notes are files in your user folder. You can read, change and delete them at any time. The memory files hold notes about you, your computer and each application, including what you asked for in it.",
                        "The browser companion and the MCP server, which is the link to your AI app, run only on your computer. They send nothing to the maker of Gesit.",
                        "What you say is not written to a log, unless you turn on the detailed log yourself to look for a problem.",
                    ],
                },
                {
                    h2: "What goes to the AI you use",
                    p: [
                        "To carry out a request, Gesit passes a few things to the AI chosen in your settings. These are the text of your request, a picture of the screen, the parts of Gesit's memory that fit, the list of applications, the folder names in your home folder, and the text files the request needs.",
                        "When you ask in an AI app that uses Gesit, that app receives what it asks Gesit for, such as a picture of the screen, a file or a note from Gesit's memory. When the browser companion is used, the text of pages in the tabs you shared goes along too.",
                        "If you turn on listening to the computer's sound or Assist, the text of the talk is sent as well. With Assist, so is the text of a file or folder you give it. Both are off until you turn them on.",
                        "Once there, that data follows the privacy policy of that AI provider. Some free models may use what they are sent for training, so check their rules before you work on something confidential. With a model that runs locally, none of this leaves your computer.",
                    ],
                },
                {
                    h2: "If you turn on Gesit Cloud",
                    p: [
                        "Gesit Cloud is a separate paid service for quick decisions. It settles whether what you said is a command, something to write, something to think about, or not meant for Gesit. It does no thinking or writing itself. Your own AI does that. Gesit Cloud is not for sale yet, and it stays off until you connect it yourself. Before that, the app shows what will be sent and waits for you to agree.",
                        "While it is on, this goes to Gesit Cloud and from there to Cloudflare each time you say something to Gesit. The recording of what you said, its text where Gesit already has it, the title of the window in front, your last request and what came of it, the commands at hand, and a short note from Gesit's memory about this computer and that application. A picture of the screen goes along only if you allow that separately.",
                        "All of it serves one quick decision, and none of it is kept there. Your voice is still turned into text on your computer as well. Connecting also sends the computer's name and system. Once you turn Gesit Cloud off, the recording no longer goes there.",
                        "Your computer keeps one access key for this connection, in a file that only your user can read. The account, purchases and how long data is kept there are covered by the documents of Gesit Cloud.",
                    ],
                    links: [
                        {
                            name: "Gesit Cloud privacy policy",
                            url: cloud.en.privacy,
                        },
                        {
                            name: "Gesit Cloud terms of service",
                            url: cloud.en.terms,
                        },
                        {
                            name: "Gesit Cloud refund policy",
                            url: cloud.en.refund,
                        },
                        {
                            name: "Gesit Cloud subprocessors",
                            url: cloud.en.subprocessors,
                        },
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
                        "Everything in this table is processed because you asked for it. As long as Gesit Cloud is off, none of it passes through a server of Gesit's maker. If you turn it on, read the next section too.",
                    ],
                    table: {
                        head: ["", "Processed on", "What for", "Kept"],
                        rows: [
                            [
                                "Microphone sound",
                                "Your computer. Also Gesit Cloud, a speech server or Apple, if you turn that on",
                                "Turned into text, and for quick decisions in Gesit Cloud",
                                "Not kept by Gesit or Gesit Cloud",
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
                                "Memory files and vocabulary",
                                "Your computer. The parts that fit go to the AI you pick",
                                "Knowing your habits, your computer and where things are in an application",
                                "On your computer until you delete them",
                            ],
                            [
                                "Text of web pages",
                                "Your computer and the AI you pick",
                                "Working in the tabs you shared through the browser companion",
                                "Not kept",
                            ],
                            [
                                "Contents of text files",
                                "Your computer and the AI you pick",
                                "Answering requests that need the file",
                                "The file stays where it is",
                            ],
                            [
                                "Assist transcripts and notes",
                                "Your computer and the AI you pick",
                                "Only when you turn on Assist",
                                "In your Documents folder until you delete them",
                            ],
                            [
                                "API keys and the Gesit Cloud access key",
                                "Your computer",
                                "Reaching the provider you set up",
                                "In the settings files until you delete them",
                            ],
                        ],
                    },
                },
                {
                    h2: "Data in Gesit Cloud",
                    p: [
                        "Gesit Cloud makes quick decisions and does not replace the AI you pick. While it is on, its server and then Cloudflare receive the recording of what you said, its text where there is one already, the title of the window in front, your last request and what came of it, the commands at hand and a short note from Gesit's memory. A picture of the screen goes along only if you allow it. That content is not stored there. What it does store includes your account, the computers you linked, your purchases, a record of usage and your credits left.",
                        "The details, such as how long it is kept and which providers are involved, are in the documents of Gesit Cloud.",
                    ],
                    links: [
                        {
                            name: "Gesit Cloud privacy policy",
                            url: cloud.en.privacy,
                        },
                        {
                            name: "Gesit Cloud terms of service",
                            url: cloud.en.terms,
                        },
                        {
                            name: "Gesit Cloud refund policy",
                            url: cloud.en.refund,
                        },
                        {
                            name: "Gesit Cloud subprocessors",
                            url: cloud.en.subprocessors,
                        },
                    ],
                },
                {
                    h2: "Who has which role",
                    p: [
                        "You, or your organisation, decide which data is processed and why. As long as Gesit Cloud is off, the maker of Gesit only supplies the program and receives none of that data. With Gesit Cloud we do process it, and its documents explain our role.",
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
                                "When you download Gesit, when Gesit downloads a speech engine, and when you check for a new version",
                                "Holds the release files",
                            ],
                            [
                                "Hugging Face",
                                "When Gesit downloads a speech model",
                                "Holds the model files",
                            ],
                            [
                                "Gesit Cloud",
                                "Only when you connect it and turn it on",
                                "Quick decisions and counting credits",
                            ],
                            [
                                "Apple",
                                "Only when you pick the recognizer built into macOS and Apple handles the language on its servers",
                                "Turns speech into text",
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
                        "Many AI providers and the services above have servers in other countries. If data has to stay on your computer or in your network, use a local model and leave Gesit Cloud off.",
                    ],
                },
                {
                    h2: "How it is protected",
                    p: [
                        "Settings and memory can be read by your user only. API keys and the Gesit Cloud access key are sent over encrypted connections, except to your own computer or network.",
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
            lead: "The Gesit app is free and open source, and this page covers the app and this site. Gesit Cloud has terms of its own. By using Gesit or this site you agree to the terms below.",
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
                    h2: "The free app and Gesit Cloud",
                    p: [
                        "The app is free, its code is open and it runs without an account. Gesit Cloud is a separate paid service. It is optional and not for sale yet. It makes quick decisions only, and thinking and writing stay with your own AI. If you use it later, it needs an account, you buy credits with one payment, and there is no subscription or renewal. Credits do not expire. Its code is not part of what is released under the MIT license.",
                        "Gesit Cloud is for people aged 18 and over, and it is not offered in the European Economic Area, the United Kingdom and Switzerland. The free app works everywhere.",
                        "You can cancel a purchase of credits within 14 days and get the price of the unused credits back, without a fee. A wrong charge or a purchase that did not work is refunded in full at any time.",
                        "Purchases, credits and refunds are covered by the documents of Gesit Cloud. Where they differ from this page about Gesit Cloud, they apply.",
                    ],
                    links: [
                        {
                            name: "Gesit Cloud privacy policy",
                            url: cloud.en.privacy,
                        },
                        {
                            name: "Gesit Cloud terms of service",
                            url: cloud.en.terms,
                        },
                        {
                            name: "Gesit Cloud refund policy",
                            url: cloud.en.refund,
                        },
                        {
                            name: "Gesit Cloud subprocessors",
                            url: cloud.en.subprocessors,
                        },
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
                        "Support is voluntary and handled by Ko-fi. It does not buy a feature, priority, Gesit Cloud credits or a service. Every feature of the app is free.",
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
