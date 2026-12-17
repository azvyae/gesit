import type { Guide } from "./types";

const voiceAccess = {
    name: "Microsoft, Set up voice access",
    url: "https://support.microsoft.com/en-us/accessibility/windows/voice-access/set-up-voice-access",
};

const voiceTyping = {
    name: "Microsoft, Use voice typing",
    url: "https://support.microsoft.com/en-us/accessibility/windows/use-voice-typing-to-talk-instead-of-type-on-your-pc",
};
const wordDictate = {
    name: "Microsoft, Dictate in Word",
    url: "https://support.microsoft.com/en-us/word/dictate-your-documents-in-word-for-the-web",
};
const googleDocsVoice = {
    name: "Google, Mengetik dengan suara",
    url: "https://support.google.com/docs/answer/4492226?hl=id",
};
const mouseKeys = {
    name: "Microsoft, Use Mouse keys",
    url: "https://support.microsoft.com/en-us/accessibility/windows/use-mouse-keys-to-move-the-mouse-pointer",
};
const macFeatures = {
    name: "Apple, macOS Feature Availability",
    url: "https://www.apple.com/macos/feature-availability/",
};

export const id: readonly Guide[] = [
    {
        slug: "pakai-laptop-dari-aplikasi-ai",
        label: "Pakai laptop dari aplikasi AI",
        title: "Bikin aplikasi AI-mu bisa pakai laptop, lewat MCP | Gesit",
        description:
            "Daftarin Gesit di Claude Code, Codex, OpenCode, Antigravity CLI, T3 Code, atau Amp, lalu aplikasi itu bisa lihat layar, ngeklik, dan ngetik. Gratis.",
        h1: "Bikin AI-mu bisa kerja di laptopmu",
        lead: "Aplikasi AI-mu jago mikir, tapi berhenti di pinggir jendelanya sendiri. Daftarin Gesit sekali, dan dia bisa lihat layar, pakai pointer dan keyboard, dan nanya dulu sebelum langkah yang berisiko.",
        demo: "order",
        sections: [
            {
                h2: "Siapa ngerjain apa",
                p: [
                    "Yang mikir aplikasi AI-mu, pakai modelnya sendiri dan akunmu sendiri. Gesit jalan di laptopmu dan ngurusin lihat layar, ngeklik, dan ngetik. Dua-duanya ngobrol lewat MCP, cara umum aplikasi AI pakai alat lain, dan sambungan itu nggak keluar dari laptopmu.",
                    "Gesit cukup dipasang sekali. Semua aplikasi AI yang kamu daftarin pakai Gesit yang sama, dengan aturan dan catatan soal laptopmu yang sama juga.",
                ],
            },
            {
                h2: "Daftarin di aplikasimu",
                p: [
                    "Buka Gesit dulu dan biarin jalan. Habis itu jalanin baris buat aplikasimu, cukup sekali. `gesit setup --mcp` juga nunjukin baris ini dengan alamat yang pas buat laptopmu, dan dia nggak ngubah apa-apa sendiri.",
                ],
                table: {
                    head: ["Aplikasi", "Caranya"],
                    rows: [
                        [
                            "Claude Code",
                            "`claude mcp add --scope user gesit -- gesit mcp`",
                        ],
                        ["Codex", "`codex mcp add gesit -- gesit mcp`"],
                        [
                            "OpenCode",
                            "`opencode mcp add gesit --global -- gesit mcp`",
                        ],
                        ["Antigravity CLI", "`agy mcp add gesit gesit mcp`"],
                        [
                            "T3 Code",
                            "Di Settings, Tools, tambahin server bernama gesit dengan perintah `gesit mcp`",
                        ],
                        ["Amp", "`amp mcp add gesit -- gesit mcp`"],
                        [
                            "Aplikasi lain",
                            "Masukin perintah `gesit mcp` ke daftar server MCP-nya",
                        ],
                    ],
                },
            },
            {
                h2: "Yang bisa dia kerjain",
                p: [
                    "Dia bisa lihat layar, ngeklik, ngetik, mencet tombol, dan gulir. Dia juga bisa buka aplikasi atau file, dan nanya ke kamu, yang bisa dijawab pakai suara, lewat bar, atau diketik. Letak menu dan tombol bisa dia catat biar besok nggak nyari lagi.",
                    "Kalau pendamping browsernya tersambung, dia juga bisa kerja di tab yang kamu kasih.",
                ],
            },
            {
                h2: "Kendalinya tetap di kamu",
                p: [
                    "Semua langkah lewat pengecekan di Gesit. Yang ngirim, bayar, hapus, atau install nunggu kamu bilang ya. File pribadi tetap ketutup, layar yang dikunci bikin semuanya berhenti, dan bilang stop ngehentiin yang lagi dikerjain.",
                    "Aplikasi AI-mu punya aturannya sendiri. Yang dia kerjain di terminal atau filenya sendiri nggak lewat Gesit. Yang dia lihat di layarmu juga sampai ke model di balik aplikasi itu.",
                ],
            },
            {
                h2: "Sejauh mana sekarang",
                p: [
                    "Cara ini baru ada di versi 0.4.0. Tes otomatisnya lolos dengan layar tiruan, tapi belum pernah dipakai dari aplikasi AI asli di laptop sungguhan. Baris di atas ngikutin dokumentasi tiap aplikasi per Desember 2026.",
                ],
            },
        ],
        faq: [
            {
                q: "Perlu akun Gesit?",
                a: "Nggak. Kamu tetap login di aplikasi AI-mu, dan buat ini Gesit nggak butuh akun atau bayaran.",
            },
            {
                q: "Masih bisa ngomong langsung ke Gesit?",
                a: "Bisa. Omonganmu diterusin ke AI yang kamu pilih di pengaturannya, dan itu boleh aplikasi yang sama.",
            },
            {
                q: "Bisa dipakai dua aplikasi AI sekaligus?",
                a: "Dua-duanya boleh didaftarin, tapi kerjanya gantian. Satu langkah nunggu sampai permintaan yang lagi jalan selesai.",
            },
            {
                q: "Layarku dilihat terus?",
                a: "Nggak. Aplikasinya minta gambar layar waktu dia butuh aja.",
            },
        ],
        sources: [
            {
                name: "Model Context Protocol",
                url: "https://modelcontextprotocol.io/",
            },
        ],
        next: [
            "ai-di-browser-sendiri",
            "apa-itu-claude-code",
            "ai-yang-bisa-gerakin-mouse",
        ],
    },
    {
        slug: "ai-di-browser-sendiri",
        label: "AI di browser sendiri",
        title: "AI yang kerja di Chrome atau Firefox-mu sendiri | Gesit",
        description:
            "Biarin AI ngisi formulir di browser yang udah kamu pakai, dengan akunmu sendiri, dan cuma di tab yang kamu kasih. Ekstensi gratis buat Chrome dan Firefox.",
        h1: "AI yang kerja di browsermu sendiri",
        lead: "Banyak urusan di web ada di balik akunmu. Pendamping browser dari Gesit bikin AI-mu bisa baca halaman dan mencet isinya, di browsermu sendiri, dan cuma di tab yang kamu serahin.",
        demo: "browser",
        sections: [
            {
                h2: "Cuma tab yang kamu kasih",
                p: [
                    "Gesit cuma lihat tab di grup yang namanya Agent. Tab yang dia buka sendiri juga ada di situ. Seret tabmu ke grup itu buat ngasih, seret keluar buat ngambil lagi.",
                    "Di ekstensinya nggak ada obrolan. Tombolnya cuma nunjukin udah tersambung atau belum, dan tab mana yang boleh dipakai. Mintanya tetap dari aplikasi AI-mu atau langsung ke Gesit.",
                ],
            },
            {
                h2: "Di mana dia berhenti",
                p: [
                    "Sebelum mencet tombol yang ngirim, beli, bayar, atau hapus, kamu ditanya dulu. Kalau halamannya berubah waktu kamu jawab, tombolnya nggak jadi dipencet.",
                    "Password, kode, dan data kartu tetap kamu yang ngetik. Kolom kayak gitu dia tolak, dilihat dari jenis dan namanya. Kolom yang nyamar masih bisa lolos, jadi tetap perhatiin halamannya.",
                ],
            },
            {
                h2: "Nyambungin browsermu",
                p: [
                    "Ekstensinya belum ada di toko browser, jadi pasangnya masih manual.",
                ],
                steps: [
                    "Buka Gesit.",
                    "Jalanin `gesit setup --browser chrome`. Bisa juga chromium, edge, brave, atau firefox.",
                    "Muat folder yang dia sebutin. Di Chrome, pakai Load unpacked di halaman ekstensi dengan Developer mode nyala.",
                    "Lihat tombol ekstensinya buat mastiin udah tersambung.",
                ],
            },
            {
                h2: "Beda Chrome dan Firefox",
                p: ["Dua-duanya bisa, tapi ada yang perlu kamu tahu."],
                table: {
                    head: ["", "Chrome dan kerabatnya", "Firefox"],
                    rows: [
                        [
                            "Mencet tombol",
                            "Kayak orang, dan ada bar yang bilang browsernya lagi di-debug",
                            "Pakai klik buatan, yang dicuekin sebagian halaman",
                        ],
                        [
                            "Sesudah ditutup",
                            "Ekstensinya tetap ada",
                            "Harus dimuat lagi",
                        ],
                        [
                            "Tab yang dikasih",
                            "Grup bernama Agent",
                            "Grup yang sama, atau jendela khusus di versi lama",
                        ],
                    ],
                },
            },
            {
                h2: "Sejauh mana sekarang",
                p: [
                    "Sejauh ini dia baru jalan di Chrome kosong buat tes di Linux. Di situ dia baca halaman, ngetik, dan ngirim formulir. Belum pernah dicoba di Firefox, di Windows atau Mac, atau di browser yang dipakai orang kerja. Coba dulu di halaman yang nggak penting.",
                ],
            },
        ],
        faq: [
            {
                q: "Isi halamannya dikirim ke AI?",
                a: "Iya, teks halaman yang dia baca sampai ke AI yang kamu pakai, sama kayak gambar layar. Ekstensinya sendiri cuma ngobrol sama Gesit di laptopmu.",
            },
            {
                q: "Bisa ngisi formulir pajak atau pemerintah?",
                a: "Itu salah satu tujuannya. Belum ada situs tertentu yang kami coba, jadi cek semua kolomnya sebelum kamu izinin dikirim.",
            },
            {
                q: "Halaman web bisa nyuruh-nyuruh dia?",
                a: "Gesit nerusin isi halaman sebagai data dan bukan sebagai perintah. Itu ngurangin risikonya dan nggak ngilangin, jadi biarin pertanyaan sebelum ngirim tetap nyala.",
            },
            {
                q: "Bayar nggak?",
                a: "Nggak. Ini bagian dari aplikasi gratisnya, dan kodenya juga terbuka.",
            },
        ],
        next: [
            "pakai-laptop-dari-aplikasi-ai",
            "ai-yang-bisa-gerakin-mouse",
            "apa-itu-ai-agent",
        ],
    },
    {
        slug: "asisten-rapat-di-laptop",
        label: "Asisten rapat pakai kata biasa",
        title: "Asisten rapat yang jelasin pakai kata biasa | Gesit",
        description:
            "Asisten rapat buat waktu kamu ketinggalan obrolan. Dia ngulang pakai kata biasa, ngasih usul jawaban, dan nyatet. Gratis, pakai AI-mu sendiri.",
        h1: "Asisten rapat buat waktu kamu ketinggalan obrolan",
        lead: "Pikiranmu melayang sebentar, obrolannya udah pindah. Assist nemenin di samping, ngulang yang barusan dibilang pakai kata biasa, dan nunjukin jawaban yang bisa kamu pakai.",
        demo: "assist",
        sections: [
            {
                h2: "Kasih tahu kamu lagi ngurusin apa",
                p: [
                    "Tulis beberapa baris di panelnya, atau kasih satu file atau folder, misalnya agenda rapat atau proyek yang lagi kamu kerjain. Dari situ dan dari obrolannya, dia nyari apa yang bisa ngebantu kamu.",
                    "Modenya satu buat rapat dan buat kerja. Kamu nggak perlu bilang lagi yang mana.",
                ],
            },
            {
                h2: "Yang muncul di panel",
                p: [
                    "Satu baris di atas bilang obrolannya lagi soal apa. Sisanya muncul waktu kepakai.",
                ],
                table: {
                    head: ["Waktu", "Yang kamu lihat"],
                    rows: [
                        [
                            "Kamu ketinggalan",
                            "Yang barusan dibilang, pakai kata biasa",
                        ],
                        [
                            "Ada yang nanya ke kamu",
                            "Usul jawaban, dengan artinya di bahasamu",
                        ],
                        [
                            "Bahasa Inggrismu kepotong-potong",
                            "Cara bilangnya yang lebih enak",
                        ],
                        [
                            "Kamu ditanya soal kode",
                            "Idenya dan kode yang bisa disalin",
                        ],
                        [
                            "Obrolannya selesai",
                            "Catatan keputusan, tugas, dan yang belum kejawab",
                        ],
                    ],
                },
            },
            {
                h2: "Kalau kamu ADHD",
                p: [
                    "Kehilangan sepuluh detik sering berarti kehilangan sepuluh menit berikutnya, soalnya sisanya jadi nggak nyambung. Baris dengan kata biasa itu ada biar kamu bisa masuk lagi tanpa minta semua orang ngulang.",
                    "Ini alat bantu, bukan pengobatan, dan belum ada yang ngetes buat ini. Kasih tahu kami apa yang ngebantu dan apa yang ngehalangin.",
                ],
            },
            {
                h2: "Bilang ke yang lain",
                p: [
                    "Panelnya jendela biasa. Orang yang lihat layar yang kamu bagiin atau rekamannya ikut lihat panelnya, dan Gesit nggak nyembunyiin itu.",
                    "Kasih tahu yang lain kalau omongannya ditulis, dan minta izin dulu kalau aturannya mengharuskan.",
                ],
            },
            {
                h2: "Yang perlu kamu tahu sebelum rapat pertama",
                p: [
                    "Assist mati sampai kamu nyalain. Suaranya diubah jadi teks di laptopmu, lalu teks obrolannya dikirim ke AI yang kamu pakai. Catatannya berupa file teks di folder Documents.",
                    "Mesin suara bawaannya cuma ngerti Inggris. Buat rapat bahasa Indonesia, ganti ke Qwen3-ASR atau Fun-ASR di bagian Voice.",
                    "Suara orang lain dia dengar dari suara laptopmu, dan itu baru bisa di Linux. Di Windows dan Mac dia cuma dengar mikrofonmu, dan kamu bisa ngetik di panelnya.",
                    "Ini masih baru. Tes otomatisnya lolos, tapi belum pernah dipakai di rapat beneran.",
                ],
                steps: [
                    "Buka Gesit dan pilih Assist di menu tray, atau jalanin `gesit mode assist`.",
                    "Tulis di panel rapatnya soal apa, atau seret satu file ke situ.",
                    "Minta kata biasa atau usul jawaban lewat tombolnya kapan aja.",
                    "Matiin Assist di akhir, lalu dia nulis catatannya.",
                ],
            },
        ],
        faq: [
            {
                q: "Dia ikut masuk ke rapat sebagai bot?",
                a: "Nggak. Dia jalan di laptopmu sendiri dan nggak ada yang ikut masuk ke rapatnya.",
            },
            {
                q: "Bisa rapat bahasa Inggris, dijelasin pakai bahasa Indonesia?",
                a: "Dibuat buat itu juga. Tulis Indonesia di bahasa yang kamu pakai, dan penjelasannya muncul pakai bahasa itu.",
            },
            {
                q: "Dia bakal ngejalanin omongan orang di rapat?",
                a: "Nggak. Selama Assist nyala, dia cuma ngerjain yang diawali namanya.",
            },
            {
                q: "Rapatnya direkam?",
                a: "Suaranya nggak disimpan. Yang dibilang orang ditulis jadi teks di file di laptopmu.",
            },
        ],
        next: [
            "asisten-suara-laptop",
            "pakai-laptop-dari-aplikasi-ai",
            "asisten-ai-bahasa-indonesia",
        ],
    },
    {
        slug: "asisten-suara-laptop",
        label: "Asisten suara buat laptop",
        title: "Asisten suara laptop yang bisa kerja di aplikasimu | Gesit",
        description:
            "Asisten suara laptop gratis buat Windows, Mac, dan Linux. Kamu tinggal ngomong, Gesit yang buka aplikasi, ngeklik, dan ngetik langsung di layar laptopmu.",
        h1: "Asisten suara laptop yang beneran ngerjain",
        lead: "Di HP kamu udah biasa nyuruh pakai suara. Di laptop biasanya masih klik satu-satu. Gesit bikin laptopmu bisa disuruh juga, dan kerjanya kelihatan di layar.",
        demo: "say",
        sections: [
            {
                h2: "Bedanya sama asisten di HP",
                p: [
                    "Asisten di HP punya daftar hal yang dia bisa, kayak pasang alarm atau nyalain lampu. Di luar daftar itu dia cuma ngasih hasil pencarian.",
                    "Gesit kerjanya lihat layar. Aplikasi akuntansi lama, form di browser, atau jendela pengaturan semuanya sama aja buat dia. Selama tombolnya kelihatan, dia bisa coba klik.",
                ],
            },
            {
                h2: "Contoh yang enak disuruh",
                p: [
                    "Minta dia buka folder pajak, cari file invoice bulan Maret, atau hitung dua angka di kalkulator. Bisa juga minta dibacain isi rencana di folder Documents dan ditanya mana yang jatuh tempo minggu ini.",
                    "Kalau permintaannya berubah di tengah jalan, bilang stop dulu, lalu ngomong lagi. Permintaan baru yang diucapin selagi dia kerja bakal nunggu giliran.",
                ],
            },
            {
                h2: "Yang perlu kamu siapin",
                p: [
                    "Laptop Windows 10 atau 11, Mac dengan Apple Silicon, atau Linux. Terus mikrofon yang jalan dan satu model AI yang bisa baca gambar.",
                ],
                steps: [
                    "Unduh installer sesuai laptopmu, lalu buka.",
                    "Buka Gesit dan pilih model AI di bagian Model.",
                    "Di bagian Voice, pilih mikrofon, dan ganti mesin suaranya ke Qwen3-ASR kalau kamu ngomong bahasa Indonesia.",
                    "Coba satu permintaan kecil dulu, misalnya buka kalkulator.",
                ],
            },
            {
                h2: "Kapan belum cocok",
                p: [
                    "Gesit masih versi awal. Dia bisa salah dengar dan bisa salah baca jendela yang penuh tombol. Jawabannya juga berupa teks, jadi dia nggak ngomong balik.",
                    "Pemakaian harian sejauh ini baru di Linux. Di Windows dan Mac installernya baru dites sampai nyala di mesin tes.",
                ],
            },
        ],
        faq: [
            {
                q: "Asisten suara laptop ini gratis?",
                a: "Gesit gratis dan open source. Kalau kamu pakai model AI online, penyedianya bisa narik biaya pemakaian.",
            },
            {
                q: "Bisa dipanggil pakai nama?",
                a: "Bisa. Nama dan kata pembangkitnya kamu yang tentuin di pengaturan.",
            },
            {
                q: "Mikrofonnya nyala terus?",
                a: "Cuma selama mode dengerin nyala. Kalau kamu matiin, tutup Gesit, atau kunci layar, mikrofonnya ikut ditutup.",
            },
            {
                q: "Bisa diketik aja kalau lagi di tempat umum?",
                a: "Bisa. Semua permintaan bisa diketik.",
            },
        ],
        next: [
            "kontrol-laptop-pakai-suara",
            "asisten-ai-bahasa-indonesia",
            "aplikasi-ai-gratis-untuk-laptop",
        ],
    },
    {
        slug: "kontrol-laptop-pakai-suara",
        label: "Kontrol laptop pakai suara",
        title: "Cara kontrol laptop pakai suara, Windows dan Mac | Gesit",
        description:
            "Cara kontrol laptop pakai suara di Windows, Mac, dan Linux. Mulai dari fitur bawaan yang gratis sampai Gesit, yang bisa disuruh pakai bahasa Indonesia.",
        h1: "Cara kontrol laptop pakai suara",
        lead: "Ada dua cara. Fitur bawaan laptop ngikutin perintah satu per satu, sedangkan Gesit nerima permintaan utuh lalu nyari langkahnya sendiri. Ini cara pakai dua-duanya.",
        demo: "say",
        sections: [
            {
                h2: "Pakai fitur bawaan dulu",
                p: [
                    "Di Windows 11 versi 22H2 ke atas ada Voice access. Buka Settings, Accessibility, Speech, lalu nyalain. Di Mac ada Voice Control di System Settings bagian Accessibility, dan suaranya diproses di Mac itu sendiri.",
                    "Dua-duanya bagus buat klik dan dikte. Kendalanya, bahasa Indonesia belum ada di daftar bahasa Voice access yang dipasang Microsoft, jadi perintahnya harus pakai bahasa lain kayak Inggris.",
                ],
            },
            {
                h2: "Perintah atau permintaan",
                p: ["Dua cara ini beda cara ngomongnya."],
                table: {
                    head: ["", "Fitur bawaan", "Gesit"],
                    rows: [
                        [
                            "Yang kamu bilang",
                            "Tiap langkah",
                            "Hasil yang kamu mau",
                        ],
                        [
                            "Bahasa Indonesia",
                            "Belum ada di Voice access",
                            "Bisa dengan Qwen3-ASR atau Fun-ASR",
                        ],
                        ["Butuh model AI", "Nggak", "Iya, bebas pilih"],
                        [
                            "Cocok buat",
                            "Satu klik, dikte",
                            "Kerjaan beberapa langkah",
                        ],
                    ],
                },
            },
            {
                h2: "Kontrol pakai Gesit",
                p: ["Siapin sekitar sepuluh menit buat pertama kali."],
                steps: [
                    "Unduh dan pasang Gesit.",
                    "Sambungin model AI yang bisa baca gambar.",
                    "Izinin mikrofon dan layar waktu laptopmu nanya.",
                    "Di bagian Voice, pilih Qwen3-ASR dan tulis bahasa yang kamu pakai, misalnya Indonesia dan Inggris.",
                    "Ngomong permintaan pertamamu.",
                ],
            },
            {
                h2: "Biar hasilnya bagus",
                p: [
                    "Sebut nama aplikasi dan hasil yang kamu mau, kayak lagi minta tolong ke teman kantor. Hindari lima permintaan sekaligus dalam satu kalimat.",
                    "Kalau sering salah dengar, coba headset atau ganti mesin suaranya. Nama orang dan istilah yang sering kamu pakai bisa ditambahin supaya dia kenal.",
                ],
            },
        ],
        faq: [
            {
                q: "Apakah laptop Windows 10 bisa dikontrol pakai suara?",
                a: "Bisa. Windows 10 punya Windows Speech Recognition yang lebih lama, dan Gesit juga jalan di Windows 10.",
            },
            {
                q: "Bisa tanpa internet?",
                a: "Pengenalan suaranya bisa. Biar semuanya tanpa internet, kamu perlu model AI yang jalan di laptop sendiri.",
            },
            {
                q: "Aman nggak kalau dia salah dengar?",
                a: "Sebelum hapus, kirim, bayar, atau install, Gesit nanya dulu. Kamu tinggal pencet Deny atau bilang tidak.",
            },
            {
                q: "Bisa buat ngetik panjang?",
                a: "Bisa, tapi fitur dikte bawaan lebih cepat kalau kamu cuma butuh ngetik.",
            },
        ],
        sources: [voiceAccess],
        next: [
            "pakai-laptop-tanpa-mouse",
            "asisten-suara-laptop",
            "asisten-ai-bahasa-indonesia",
        ],
    },
    {
        slug: "asisten-ai-bahasa-indonesia",
        label: "Asisten AI bahasa Indonesia",
        title: "Asisten AI bahasa Indonesia buat laptop, gratis | Gesit",
        description:
            "Asisten AI yang ngerti bahasa Indonesia sehari-hari, termasuk yang campur Inggris. Gratis buat Windows, Mac, dan Linux, dan bisa kerja langsung di layar.",
        h1: "Asisten AI yang ngerti bahasa Indonesia sehari-hari",
        lead: "Kita jarang ngomong baku. Seringnya campur, kayak minta tolong open file yang kemarin di-download. Gesit dibuat di Indonesia dan dari awal dipakai dengan cara ngomong begitu.",
        demo: "say",
        sections: [
            {
                h2: "Campur Inggris nggak masalah",
                p: [
                    "Banyak mesin suara minta kamu milih satu bahasa. Begitu kalimatnya campur, hasilnya ngaco. Di Gesit, mesin suara Qwen3-ASR bisa dikasih dua bahasa sekaligus, dan dia milih di antara dua itu tiap kali kamu ngomong.",
                    "Ini juga nyegah kejadian kocak waktu ucapan bahasa Indonesia tiba-tiba ditulis jadi bahasa lain.",
                ],
            },
            {
                h2: "Dia belajar istilahmu",
                p: [
                    "Nama orang, nama kantor, dan singkatan biasanya paling sering salah. Waktu kamu benerin, Gesit nyatet kata itu dan makainya lagi lain kali.",
                    "Catatannya berupa file teks di laptopmu. Kamu bisa baca, ubah, atau hapus kapan aja.",
                ],
            },
            {
                h2: "Mesin suara mana yang dipilih",
                p: [
                    "Tiga mesin ini jalan di laptopmu sendiri. Gesit disetel buat bahasa Inggris dulu, jadi buat bahasa Indonesia mesinnya perlu kamu ganti, dan hasilnya bisa kurang rapi.",
                ],
                table: {
                    head: ["Mesin", "Bahasa Indonesia", "Catatan"],
                    rows: [
                        [
                            "Parakeet",
                            "Nggak",
                            "Bawaannya, khusus bahasa Inggris",
                        ],
                        [
                            "Qwen3-ASR",
                            "Bisa",
                            "Ngerti dua bahasa yang kamu tulis, unduhannya mulai sekitar 1 GB",
                        ],
                        ["Fun-ASR", "Bisa", "Unduhannya sekitar 1,3 GB"],
                    ],
                },
            },
            {
                h2: "Yang belum bahasa Indonesia",
                p: [
                    "Tombol dan pengaturannya masih bahasa Inggris, kayak Allow dan Deny. Permintaan dan jawabannya bisa bahasa Indonesia, tergantung model AI yang kamu sambungin.",
                    "Logat daerah yang kental atau suara yang jauh dari mikrofon masih bisa bikin dia salah dengar.",
                ],
            },
        ],
        faq: [
            {
                q: "Bisa bahasa daerah kayak Jawa atau Sunda?",
                a: "Belum bisa kami janjiin. Bahasa Indonesia dan Inggris yang udah kami coba.",
            },
            {
                q: "Harus ngomong baku?",
                a: "Nggak. Ngomong aja kayak biasa.",
            },
            {
                q: "Harus pilih mesin suara yang mana?",
                a: "Qwen3-ASR kalau kamu pakai bahasa Indonesia, atau Fun-ASR sebagai pilihan kedua. Gantinya di Settings bagian Voice.",
            },
            {
                q: "Rekaman suaraku dikirim ke mana?",
                a: "Dengan tiga mesin di atas, nggak ke mana-mana. Suaranya jadi teks di laptopmu, lalu teksnya yang dikirim ke model AI pilihanmu bareng gambar layar. Rekamannya baru keluar kalau kamu sendiri nyalain Gesit Cloud atau milih server suara di luar.",
            },
        ],
        next: [
            "asisten-suara-laptop",
            "ai-yang-bisa-gerakin-mouse",
            "kontrol-laptop-pakai-suara",
        ],
    },
    {
        slug: "pakai-laptop-tanpa-mouse",
        label: "Pakai laptop tanpa mouse",
        title: "Pakai laptop tanpa mouse, cukup pakai suara | Gesit",
        description:
            "Touchpad rusak, tangan lagi sibuk, atau capek megang mouse? Ini cara pakai laptop tanpa mouse dengan keyboard, fitur bawaan, dan asisten suara yang gratis.",
        h1: "Pakai laptop tanpa mouse waktu tangan lagi sibuk",
        lead: "Touchpad ngadat, mouse ketinggalan, atau tanganmu lagi megang yang lain. Kerjaan tetap bisa jalan. Mulai dari tombol keyboard, lalu tambahin suara buat yang langkahnya banyak.",
        demo: "ask",
        sections: [
            {
                h2: "Yang darurat dulu, pakai keyboard",
                p: ["Tombol ini cukup buat bertahan sampai mouse-nya ketemu."],
                table: {
                    head: ["Mau apa", "Windows", "Mac"],
                    rows: [
                        ["Pindah aplikasi", "Alt dan Tab", "Command dan Tab"],
                        [
                            "Cari dan buka aplikasi",
                            "Tombol Windows, lalu ketik",
                            "Command dan Spasi, lalu ketik",
                        ],
                        ["Pindah ke tombol berikutnya", "Tab", "Tab"],
                        ["Tutup jendela", "Alt dan F4", "Command dan W"],
                    ],
                },
            },
            {
                h2: "Terus, pakai suara",
                p: [
                    "Keyboard enak buat satu dua langkah. Kalau harus buka folder, cari file, lalu ganti namanya, kamu bakal nekan Tab puluhan kali. Di situ lebih enak bilang hasilnya aja.",
                    "Gesit gerakin pointer buat kamu. Waktu dia nanya boleh atau nggak, jawab aja ya atau tidak pakai suara.",
                ],
            },
            {
                h2: "Pasang Gesit tanpa mouse",
                p: ["Ini bisa dikerjain dari keyboard semua."],
                steps: [
                    "Buka halaman ini di browser, tekan Tab sampai tombol unduh, lalu Enter.",
                    "Buka file yang diunduh dari folder Downloads dengan panah dan Enter.",
                    "Cari Gesit dari menu aplikasi, lalu Enter.",
                    "Pilih model AI dan mikrofon pakai Tab dan Spasi.",
                ],
            },
            {
                h2: "Kalau kamu butuh ini tiap hari",
                p: [
                    "Buat yang memang nggak bisa pakai mouse, pakai fitur aksesibilitas bawaan sebagai alat utama. Voice access di Windows 11 dan Voice Control di Mac udah dites jauh lebih luas.",
                    "Gesit cocok jadi tambahan buat kerjaan yang langkahnya panjang. Dia masih versi awal, jadi jangan dijadiin satu-satunya cara.",
                ],
            },
        ],
        faq: [
            {
                q: "Touchpad laptop nggak bisa gerak, harus gimana?",
                a: "Cek dulu tombol pengunci touchpad di baris F, lalu coba nyalain ulang. Sambil nunggu, pakai keyboard atau suara.",
            },
            {
                q: "Apakah Gesit butuh mouse terpasang?",
                a: "Nggak. Dia gerakin pointer sistem langsung.",
            },
            {
                q: "Bisa sepakatin kata pendek?",
                a: "Bisa. Misalnya lanjut dan mundur waktu presentasi. Begitu katanya kedengeran, tombolnya langsung dipencet tanpa nanya ke AI dulu.",
            },
            {
                q: "Bisa sambil masak?",
                a: "Bisa, asal mikrofonnya dengar kamu. Headset ngebantu banget di dapur yang berisik.",
            },
        ],
        next: [
            "kontrol-laptop-pakai-suara",
            "ai-yang-bisa-gerakin-mouse",
            "asisten-suara-laptop",
        ],
    },
    {
        slug: "ai-yang-bisa-gerakin-mouse",
        label: "AI yang bisa gerakin mouse",
        title: "AI yang bisa gerakin mouse dan ngetik sendiri | Gesit",
        description:
            "AI yang bisa gerakin mouse, ngeklik, dan ngetik sendiri di laptop. Gimana cara kerjanya, bedanya sama chatbot, dan cara jaga supaya dia nggak salah hapus.",
        h1: "AI yang bisa gerakin mouse dan ngetik sendiri",
        lead: "Chatbot ngasih tahu caranya, lalu kamu yang ngerjain. Agen desktop ngerjain langsung di depan matamu. Gesit termasuk yang kedua, gratis, dan kodenya terbuka.",
        demo: "ask",
        sections: [
            {
                h2: "Cara dia tahu harus klik di mana",
                p: [
                    "Gesit ngambil gambar layar terbaru dan ngirimnya bareng permintaanmu ke model AI. Modelnya jawab dengan langkah kecil, misalnya klik di titik ini lalu ketik kata itu. Gesit yang jalanin.",
                    "Habis itu dia nunggu layarnya tenang dan lihat lagi. Jadi kalau muncul jendela yang nggak disangka, dia bisa nyesuain.",
                ],
            },
            {
                h2: "Bedanya sama yang lain",
                p: ["Istilahnya sering ketuker, jadi ini ringkasnya."],
                table: {
                    head: ["Jenis", "Ngapain", "Contoh kerjaan"],
                    rows: [
                        [
                            "Chatbot",
                            "Jawab pakai teks",
                            "Nulis email, tanya jawab",
                        ],
                        [
                            "Makro",
                            "Ngulang klik yang direkam",
                            "Langkah yang selalu sama",
                        ],
                        [
                            "Agen desktop",
                            "Lihat layar dan mutusin langkah",
                            "Kerjaan kecil yang berubah-ubah",
                        ],
                    ],
                },
            },
            {
                h2: "Biar nggak salah hapus",
                p: [
                    "Wajar kalau kamu ragu ngasih mouse ke AI. Sebelum hapus, kirim, bayar, install, atau jalanin perintah, Gesit berhenti dan nanya. Kalau kamu diam semenit, dianggap tidak.",
                    "Gesit juga ngecek perintah berisiko sendiri, jadi nggak cuma ngandelin modelnya. Pengecekan ini ngurangin risiko dan nggak bisa ngilangin semuanya, jadi tetap perhatiin layarnya.",
                ],
            },
            {
                h2: "Coba dari yang aman",
                p: ["Mulai dari kerjaan yang kalau salah pun nggak apa-apa."],
                steps: [
                    "Minta dia buka kalkulator dan hitung dua angka.",
                    "Minta dia cari satu file dan sebutin letaknya.",
                    "Minta dia hapus file percobaan, lalu lihat dia nanya dulu.",
                    "Kalau udah percaya, baru kasih kerjaan harianmu.",
                ],
            },
        ],
        faq: [
            {
                q: "Ada nggak AI yang bisa kontrol komputer sendiri?",
                a: "Ada, namanya agen desktop. Gesit salah satunya dan bisa dipakai gratis.",
            },
            {
                q: "Bisa dihentiin di tengah jalan?",
                a: "Bisa. Bilang stop, pakai tombol Stop, atau jalanin `gesit stop`.",
            },
            {
                q: "Dia jalan waktu aku nggak ada?",
                a: "Dia kerja cuma waktu diminta. Kalau layarnya dikunci, dia berhenti.",
            },
            {
                q: "Bisa ngerjain captcha?",
                a: "Gesit nggak dibuat buat itu.",
            },
        ],
        next: [
            "asisten-ai-bahasa-indonesia",
            "aplikasi-ai-gratis-untuk-laptop",
            "pakai-laptop-tanpa-mouse",
        ],
    },
    {
        slug: "cara-mengunduh-ai-di-laptop",
        label: "Cara mengunduh AI di laptop",
        title: "Bagaimana cara mengunduh AI di laptop? | Gesit",
        description:
            "Bagaimana cara mengunduh AI di laptop? Kenali dulu tiga jenisnya, lalu ikuti langkah pasang di Windows, Mac, dan Linux dengan aman, gratis, dan tanpa ribet.",
        h1: "Bagaimana cara mengunduh AI di laptop?",
        lead: "Tentuin dulu AI yang kamu maksud, karena ada yang cukup dibuka di browser dan ada yang memang dipasang. Habis itu unduh dari situs resminya dan buka filenya.",
        demo: "local",
        sections: [
            {
                h2: "Tiga hal yang sama-sama disebut AI",
                p: ["Yang kamu unduh beda-beda, tergantung kebutuhannya."],
                table: {
                    head: ["Jenis", "Perlu diunduh?", "Cocok buat"],
                    rows: [
                        [
                            "Chatbot di web",
                            "Nggak, cukup browser",
                            "Tanya jawab, nulis",
                        ],
                        [
                            "Aplikasi AI",
                            "Iya, kayak aplikasi biasa",
                            "Kerja langsung di laptop",
                        ],
                        [
                            "Model AI lokal",
                            "Iya, ukurannya besar",
                            "Data yang nggak boleh keluar",
                        ],
                    ],
                },
            },
            {
                h2: "Langkah di Windows",
                p: [
                    "Contohnya pakai Gesit, asisten yang bisa disuruh pakai suara.",
                ],
                steps: [
                    "Unduh file `.exe` dari situs ini.",
                    "Buka filenya dari folder Downloads.",
                    "Kalau Windows bilang pembuatnya nggak dikenal, pilih More info lalu Run anyway.",
                    "Buka Gesit dari menu Start, lalu pilih mesin suara dan model AI.",
                ],
            },
            {
                h2: "Langkah di Mac dan Linux",
                p: [
                    "Di Mac dengan Apple Silicon, buka file `.dmg` dan tarik Gesit ke Applications. Buka sekali, lalu pilih Open Anyway di System Settings bagian Privacy & Security.",
                    "Di Linux, pakai `.deb` buat Debian dan Ubuntu, `.rpm` buat Fedora, atau `.AppImage` buat yang lain.",
                ],
            },
            {
                h2: "Cara ngecek unduhan yang aman",
                p: [
                    "Unduh dari situs pembuatnya, jangan dari iklan atau situs kumpulan aplikasi. Hati-hati sama aplikasi yang ngaku versi gratis dari layanan terkenal.",
                    "Peringatan pembuat nggak dikenal muncul karena file kami belum pakai sertifikat berbayar. Peringatan itu wajar dicurigai, makanya kode Gesit dibuka dan sidik jari SHA-256 tiap file ada di catatan rilis.",
                ],
            },
        ],
        faq: [
            {
                q: "Laptop kentang bisa pakai AI?",
                a: "Bisa, kalau model AI-nya jalan online. Laptopmu cuma ngubah suara jadi teks dan gerakin pointer.",
            },
            {
                q: "Berapa besar unduhannya?",
                a: "Installer Gesit sendiri kecil. Mesin suara bawaannya diunduh sekali waktu pertama dibuka, sekitar 450 MB. Qwen3-ASR buat bahasa Indonesia mulai sekitar 1 GB.",
            },
            {
                q: "Apakah harus bayar?",
                a: "Gesit nggak. Model AI online bisa berbayar, tergantung penyedianya.",
            },
            {
                q: "Cara hapusnya gimana?",
                a: "Sama kayak aplikasi lain, dari pengaturan aplikasi di Windows, tarik ke Trash di Mac, atau lewat pengelola paket di Linux.",
            },
        ],
        next: [
            "aplikasi-ai-gratis-untuk-laptop",
            "asisten-suara-laptop",
            "asisten-ai-bahasa-indonesia",
        ],
    },
    {
        slug: "aplikasi-ai-gratis-untuk-laptop",
        label: "Aplikasi AI gratis buat laptop",
        title: "Aplikasi AI apa yang gratis untuk laptop? | Gesit",
        description:
            "Aplikasi AI apa yang gratis untuk laptop? Kenali arti gratisnya, jenis aplikasinya, dan mana yang cocok buat nulis, kerja di aplikasi lain, atau data rahasia.",
        h1: "Aplikasi AI apa yang gratis untuk laptop?",
        lead: "Ada banyak, tapi arti gratisnya beda-beda. Gesit gratis penuh dan open source buat nyuruh laptop pakai suara. Ini cara milih sesuai kebutuhanmu.",
        demo: "local",
        sections: [
            {
                h2: "Cek dulu arti gratisnya",
                p: ["Sebelum daftar di mana pun, lihat kamu masuk yang mana."],
                table: {
                    head: ["Jenis gratis", "Artinya", "Yang perlu dicek"],
                    rows: [
                        [
                            "Gratis terbatas",
                            "Ada jatah, lebihnya bayar",
                            "Berapa jatahnya",
                        ],
                        [
                            "Masa coba",
                            "Bayar sesudah beberapa hari",
                            "Cara berhentinya",
                        ],
                        [
                            "Open source",
                            "Boleh dipakai terus",
                            "Biaya model AI di baliknya",
                        ],
                    ],
                },
            },
            {
                h2: "Pilih dari kebutuhan",
                p: [
                    "Buat nulis dan tanya jawab, versi gratis chatbot di browser udah cukup. Buat ngetik bahasa Indonesia pakai suara, coba menu Dikte di Google Dokumen.",
                    "Buat ngerjain sesuatu di aplikasi lain, kamu butuh agen desktop kayak Gesit. Buat data rahasia, jalanin model di laptop sendiri.",
                ],
            },
            {
                h2: "Apa yang gratis dari Gesit",
                p: [
                    "Semua fitur aplikasinya, buat pribadi maupun kerjaan. Nggak perlu akun dan nggak ada iklan. Suara jadi teks juga jalan di laptopmu tanpa biaya.",
                    "Yang bisa berbayar cuma model AI-nya. Kalau kamu udah punya langganan agen CLI atau kunci API, pakai itu. Kalau laptopmu kuat, pakai model lokal dan nggak ada tagihan pemakaian.",
                    "Ada juga Gesit Cloud, tambahan berbayar yang nggak wajib dan belum dijual. Kerjanya cuma keputusan cepat, yaitu milah omonganmu itu perintah, sesuatu yang perlu dipikirin, atau bukan buat Gesit. Mikir dan nulis tetap pakai AI-mu sendiri, jadi Gesit Cloud nggak ngegantiin itu.",
                ],
            },
            {
                h2: "Mulai tanpa keluar uang",
                p: ["Urutan ini bikin kamu bisa nyoba dulu."],
                steps: [
                    "Unduh Gesit buat Windows, Mac, atau Linux.",
                    "Jalanin model lokal yang bisa baca gambar, atau pakai akses yang udah kamu punya.",
                    "Coba tiga kerjaan kecil dari harimu sendiri.",
                    "Lanjutin kalau kebantu, hapus kalau nggak.",
                ],
            },
        ],
        faq: [
            {
                q: "Aplikasi AI gratis buat Windows 11 apa aja?",
                a: "Chatbot di browser, Voice access bawaan buat perintah suara, dan Gesit buat nyuruh laptop ngerjain sesuatu.",
            },
            {
                q: "Gratis berarti dataku dijual?",
                a: "Di Gesit nggak. Aplikasinya jalan tanpa akun dan tanpa analitik, dan kodenya bisa dicek siapa aja.",
            },
            {
                q: "Ada yang gratis dan bisa offline?",
                a: "Ada. Gesit dengan model lokal bisa jalan tanpa internet sesudah semuanya diunduh.",
            },
            {
                q: "Bisa dipakai buat kantor?",
                a: "Lisensinya ngebolehin. Cek juga aturan kantormu soal ngirim gambar layar ke model AI.",
            },
        ],
        next: [
            "cara-mengunduh-ai-di-laptop",
            "ai-yang-bisa-gerakin-mouse",
            "asisten-suara-laptop",
        ],
    },
    {
        slug: "cara-membuat-jarvis-di-laptop",
        label: "Cara bikin Jarvis di laptop",
        title: "Cara membuat Jarvis di laptop, gratis tanpa ngoding | Gesit",
        description:
            "Cara membuat Jarvis di laptop tanpa ngoding. Kasih nama, pasang kata panggilan, sambungin AI, lalu suruh buka aplikasi dan ngetik pakai bahasa Indonesia.",
        h1: "Cara membuat Jarvis di laptop tanpa ngoding",
        lead: "Banyak tutorial Jarvis mulai dari kode Python. Kalau yang kamu mau itu laptop yang nurut waktu dipanggil, pasang Gesit, ganti namanya jadi Jarvis, lalu ngomong.",
        demo: "say",
        sections: [
            {
                h2: "Langkahnya",
                p: [
                    "Siapin laptop, mikrofon, dan satu model AI yang bisa baca gambar.",
                ],
                steps: [
                    "Unduh Gesit buat Windows, Mac, atau Linux, lalu buka.",
                    "Di bagian Voice, pilih Qwen3-ASR supaya bahasa Indonesianya kebaca.",
                    "Di bagian Model, sambungin AI yang udah kamu punya atau model lokal.",
                    "Tulis Jarvis sebagai nama dan kata pembangkitnya.",
                    "Bilang, Jarvis, buka kalkulator terus tambahin 128 sama 64.",
                ],
            },
            {
                h2: "Mana yang beneran bisa, mana yang cuma di film",
                p: ["Biar nggak kecewa, ini batasnya sekarang."],
                table: {
                    head: ["Kemampuan", "Di Gesit"],
                    rows: [
                        ["Dipanggil pakai nama", "Bisa, namanya bebas"],
                        ["Buka aplikasi, klik, ngetik", "Bisa"],
                        [
                            "Nyari dan baca file teks",
                            "Bisa, di folder pribadimu",
                        ],
                        ["Ngomong balik", "Belum, jawabannya teks"],
                        ["Ngatur lampu rumah", "Nggak ada fitur khususnya"],
                        ["Kerja sendiri tanpa disuruh", "Nggak"],
                    ],
                },
            },
            {
                h2: "Bikin sendiri pakai Python atau pakai yang jadi",
                p: [
                    "Bikin sendiri seru kalau tujuannya belajar. Biasanya kamu gabungin pengenalan suara, satu model AI, dan daftar perintah yang kamu tulis satu-satu. Perintah di luar daftar itu nggak jalan.",
                    "Gesit nggak pakai daftar perintah. Dia lihat layar dan nyari langkahnya. Kodenya terbuka dengan lisensi MIT, jadi kamu tetap bisa baca dan ngoprek.",
                ],
            },
            {
                h2: "Biar nggak kepanggil terus",
                p: [
                    "Tanpa kata pembangkit, semua yang kedengeran dianggap permintaan. Kalau ada orang lain di ruangan atau ada video yang lagi jalan, pasang kata pembangkit atau matiin mode dengerin.",
                    "Pilih kata yang jarang muncul di obrolan. Jarvis aman, sedangkan nama teman sekantor jelas nggak.",
                ],
            },
        ],
        faq: [
            {
                q: "Apakah aplikasi Jarvis itu beneran ada?",
                a: "Jarvis itu tokoh film, jadi nggak ada aplikasi resminya. Banyak aplikasi memakai nama itu, dan Gesit bisa kamu namain begitu.",
            },
            {
                q: "Jarvis di laptop ini gratis?",
                a: "Gesit gratis. Model AI online bisa berbayar, tergantung penyedianya.",
            },
            {
                q: "Bisa di HP Android?",
                a: "Nggak. Gesit cuma buat laptop dan komputer.",
            },
            {
                q: "Laptop kentang kuat?",
                a: "Kalau modelnya online, beban di laptop cuma pengenalan suara. Di laptop kami, Parakeet makan memori sekitar 600 MB selama Gesit jalan, dan Qwen3-ASR yang kecil sekitar 1,5 GB.",
            },
        ],
        next: [
            "asisten-suara-laptop",
            "google-assistant-di-laptop",
            "apa-itu-ai-agent",
        ],
    },
    {
        slug: "google-assistant-di-laptop",
        label: "Google Assistant di laptop",
        title: "Cara pakai Google Assistant di laptop Windows | Gesit",
        description:
            "Bisa nggak pakai Google Assistant atau bilang Ok Google di laptop Windows? Ini yang resmi dari Google, yang perlu dihindari, dan pengganti buat nyuruh laptop.",
        h1: "Google Assistant di laptop, bisa atau nggak?",
        lead: "Kami nggak nemu aplikasi Google Assistant resmi buat Windows. Yang ada dari Google itu aplikasi Gemini. Kalau kamu pengen bilang sesuatu lalu laptopnya kerja, ada cara lain.",
        demo: "say",
        sections: [
            {
                h2: "Yang resmi dari Google buat laptop",
                p: [
                    "September 2026 Google ngerilis aplikasi Gemini buat Windows 10 ke atas. Gratis diunduh, dan bisa dibuka di atas kerjaanmu pakai Alt dan Spasi. Aplikasinya dibuat buat nanya dan nulis.",
                    "Banyak tutorial Ok Google sebenarnya dibuat buat HP atau Chromebook. Jadi cek dulu perangkatnya sebelum ngikutin langkahnya di laptop Windows.",
                ],
            },
            {
                h2: "Hati-hati sama cara yang nggak resmi",
                p: [
                    "Tutorial lama nyuruh pasang emulator Android atau program buatan orang lain. Dua-duanya minta kamu login akun Google di software yang nggak dibuat Google.",
                    "Akun itu biasanya nyimpen email, foto, dan file kerjaanmu. Risikonya nggak sebanding sama bisa bilang Ok Google.",
                ],
            },
            {
                h2: "Pilih dari kebutuhannya",
                p: [
                    "Yang orang cari dari Ok Google biasanya salah satu dari ini.",
                ],
                table: {
                    head: ["Kamu mau", "Pakai"],
                    rows: [
                        [
                            "Nanya atau minta dibikinin teks",
                            "Aplikasi Gemini atau chatbot lain",
                        ],
                        ["Pasang alarm, nyalain lampu", "Asisten di HP"],
                        ["Nyuruh laptop buka aplikasi dan ngerjain", "Gesit"],
                        ["Ngetik pakai suara", "Dikte di Google Dokumen"],
                    ],
                },
            },
            {
                h2: "Bikin laptopmu bangun waktu dipanggil",
                p: [
                    "Gesit bisa punya kata panggilan sendiri, di Windows 10 maupun 11.",
                ],
                steps: [
                    "Unduh dan buka Gesit.",
                    "Pilih mesin suara Qwen3-ASR di bagian Voice.",
                    "Sambungin model AI yang bisa baca gambar di bagian Model.",
                    "Tulis kata panggilannya. Hindari Ok Google, soalnya HP-mu ikut nyaut.",
                    "Panggil, lalu bilang apa yang kamu mau.",
                ],
            },
        ],
        faq: [
            {
                q: "Cara mengaktifkan Ok Google di laptop gimana?",
                a: "Di Windows kami nggak nemu cara resminya. Kebanyakan panduannya dibuat buat HP atau Chromebook.",
            },
            {
                q: "Apa bedanya Gemini sama Gesit?",
                a: "Gemini dibuat buat jawab dan nulis. Gesit gerakin mouse dan ngetik di aplikasi lain, pakai model AI yang kamu pilih.",
            },
            {
                q: "Gesit perlu akun Google?",
                a: "Nggak. Aplikasi Gesit jalan tanpa akun. Yang pakai akun cuma Gesit Cloud, tambahan berbayar yang nggak wajib.",
            },
            {
                q: "Gesit buatan Google?",
                a: "Nggak. Gesit proyek independen. Google Assistant dan Gemini milik Google.",
            },
        ],
        sources: [
            {
                name: "Yahoo Tech, Google puts Gemini on Windows",
                url: "https://tech.yahoo.com/ai/gemini/articles/google-just-put-gemini-windows-183010411.html",
            },
            googleDocsVoice,
        ],
        next: [
            "asisten-suara-laptop",
            "cara-membuat-jarvis-di-laptop",
            "cara-mengetik-dengan-suara-di-laptop",
        ],
    },
    {
        slug: "cara-mengetik-dengan-suara-di-laptop",
        label: "Mengetik dengan suara di laptop",
        title: "Cara mengetik dengan suara di laptop, bahasa Indonesia | Gesit",
        description:
            "Cara mengetik dengan suara di laptop pakai bahasa Indonesia. Shortcut Windows + H belum mendukungnya, jadi ini cara yang jalan, gratis, di Windows dan Mac.",
        h1: "Cara mengetik dengan suara di laptop pakai bahasa Indonesia",
        lead: "Shortcut yang sering disaranin itu Windows dan H. Sayangnya bahasa Indonesia nggak ada di daftar bahasanya. Yang gratis dan bisa bahasa Indonesia ada di Google Dokumen.",
        demo: "local",
        sections: [
            {
                h2: "Mana yang bisa bahasa Indonesia",
                p: [
                    "Kami cek daftar bahasa resminya satu-satu di bulan Desember 2026.",
                ],
                table: {
                    head: ["Cara", "Bahasa Indonesia", "Catatan"],
                    rows: [
                        [
                            "Google Dokumen",
                            "Ada",
                            "Lewat Chrome, Edge, atau Safari",
                        ],
                        ["Dikte di Mac", "Ada", "Bisa di aplikasi mana aja"],
                        ["Windows dan H", "Belum ada", "Butuh internet"],
                        [
                            "Dikte di Word",
                            "Belum ada",
                            "Khusus pelanggan Microsoft 365",
                        ],
                        ["Gesit", "Bisa", "Nulis lewat permintaan"],
                    ],
                },
            },
            {
                h2: "Di Windows, lewat Google Dokumen",
                p: [
                    "Hasilnya tinggal kamu salin ke Word, WhatsApp Web, atau ke mana aja.",
                ],
                steps: [
                    "Buka Google Dokumen di Chrome atau Edge dan bikin dokumen kosong.",
                    "Klik menu Alat, lalu Dikte.",
                    "Pilih Bahasa Indonesia di atas gambar mikrofon.",
                    "Klik mikrofonnya dan izinin waktu browser nanya.",
                    "Ngomong dengan jelas, lalu klik mikrofonnya lagi kalau udah selesai.",
                ],
            },
            {
                h2: "Di Mac, langsung di aplikasinya",
                p: [
                    "Buka System Settings, Keyboard, lalu nyalain Dictation dan tambahin bahasa Indonesia. Habis itu taruh kursor di kolom teks mana aja dan mulai dari tombol mikrofon di keyboard.",
                    "Di pengaturan yang sama kamu bisa lihat apakah suaranya diproses di Mac atau dikirim ke server.",
                ],
            },
            {
                h2: "Kapan Gesit lebih pas",
                p: [
                    "Dikte nulis persis kata yang kamu ucapin. Gesit nerima permintaan, misalnya buka email ke Bu Rina dan tulis kalau rapatnya pindah ke hari Kamis jam sepuluh. Dia yang nyari jendelanya dan ngetik.",
                    "Buat naskah panjang, dikte tetap lebih cepat. Gesit lewat model AI dulu, jadi ada jeda tiap permintaan.",
                ],
            },
        ],
        faq: [
            {
                q: "Apa shortcut ngetik pakai suara di laptop?",
                a: "Di Windows, tombol Windows dan H. Bahasa Indonesianya belum ada, jadi cocok buat teks bahasa Inggris.",
            },
            {
                q: "Bisa tanpa internet?",
                a: "Windows dan H butuh internet. Pengenalan suara Gesit jalan di laptopmu sendiri.",
            },
            {
                q: "Kenapa suaraku nggak ketangkap?",
                a: "Biasanya izin mikrofonnya mati atau mikrofon yang kepilih salah. Cek di panduan mikrofon kami.",
            },
            {
                q: "Bisa ngetik WhatsApp pakai suara di laptop?",
                a: "Bisa. Dikte di Google Dokumen lalu salin ke WhatsApp Web, atau minta Gesit yang ngetik di kolomnya. Gesit nanya dulu sebelum ngirim.",
            },
        ],
        sources: [voiceTyping, googleDocsVoice, wordDictate, macFeatures],
        next: [
            "cara-dikte-di-word-bahasa-indonesia",
            "cara-mengaktifkan-mikrofon-di-laptop",
            "kontrol-laptop-pakai-suara",
        ],
    },
    {
        slug: "cara-dikte-di-word-bahasa-indonesia",
        label: "Dikte di Word bahasa Indonesia",
        title: "Cara dikte di Word bahasa Indonesia, yang beneran bisa | Gesit",
        description:
            "Tombol Dictate di Word belum punya bahasa Indonesia. Ini cara dikte yang tetap jalan buat Word, gratis, plus penyebab tombol dikte nggak muncul di laptopmu.",
        h1: "Cara dikte di Word pakai bahasa Indonesia",
        lead: "Tombol Dictate di Word ada di menu Home, tapi daftar bahasanya belum memuat bahasa Indonesia. Jalan keluarnya, dikte di tempat lain lalu pindahin ke Word.",
        demo: "local",
        sections: [
            {
                h2: "Kenapa hasil diktenya ngaco",
                p: [
                    "Word ngikutin bahasa yang dipilih di pengaturan dikte. Kalau kamu ngomong bahasa Indonesia sementara yang kepilih Inggris, kata-katanya dipaksa jadi kata Inggris yang bunyinya mirip.",
                    "Microsoft bilang mereka masih nambah bahasa. Waktu kami cek di bulan Desember 2026, bahasa Indonesia belum masuk, termasuk di daftar yang masih percobaan.",
                ],
            },
            {
                h2: "Cara yang jalan sekarang",
                p: ["Gratis dan nggak butuh langganan."],
                steps: [
                    "Buka Google Dokumen di Chrome, Edge, atau Safari.",
                    "Pilih menu Alat, Dikte, lalu ganti bahasanya ke Bahasa Indonesia.",
                    "Dikte sampai selesai satu bagian.",
                    "Salin semua teksnya dan tempel di Word.",
                    "Rapiin tanda baca dan nama orang di Word.",
                ],
            },
            {
                h2: "Kalau tombol Dictate-nya nggak ada",
                p: [
                    "Tombol itu cuma buat pelanggan Microsoft 365 dan kamu harus login. Di Word yang dibeli sekali bayar, tombolnya memang nggak muncul.",
                    "Word versi web juga punya Dictate kalau kamu login. Batas bahasanya sama.",
                ],
            },
            {
                h2: "Nyuruh, sekalian ngatur dokumennya",
                p: [
                    "Dikte cuma ngurus kata-katanya. Judul tebal, daftar bernomor, dan simpan file tetap kamu klik sendiri.",
                    "Di situ Gesit bisa bantu. Buka dokumennya, lalu minta dia nebelin judul atau nyimpen dengan nama baru. Dia lihat jendelanya dan ngeklik menunya. Coba dulu di salinan dokumen, soalnya Gesit masih versi awal.",
                ],
            },
        ],
        faq: [
            {
                q: "Cara mengaktifkan dikte di Word gimana?",
                a: "Login ke Microsoft 365, buka dokumen, lalu pilih Home dan Dictate. Izinin mikrofonnya waktu diminta.",
            },
            {
                q: "Kalau pakai WPS bisa?",
                a: "Pakai cara yang sama, dikte di Google Dokumen lalu tempel di WPS.",
            },
            {
                q: "Bisa dikte rumus atau tabel?",
                a: "Nggak enak. Ketik rumusnya, dikte paragrafnya.",
            },
            {
                q: "Apakah rekaman suaraku disimpan Gesit?",
                a: "Nggak. Suaranya diubah jadi teks di laptopmu dan rekamannya nggak disimpan.",
            },
        ],
        sources: [wordDictate, googleDocsVoice],
        next: [
            "cara-mengetik-dengan-suara-di-laptop",
            "cara-mengaktifkan-mikrofon-di-laptop",
            "asisten-ai-bahasa-indonesia",
        ],
    },
    {
        slug: "touchpad-laptop-tidak-berfungsi",
        label: "Touchpad laptop tidak berfungsi",
        title: "Touchpad laptop tidak berfungsi? Cek urutan ini | Gesit",
        description:
            "Touchpad laptop tidak berfungsi atau kursor nggak gerak? Cek dari yang paling gampang sampai driver, semuanya bisa dikerjain dari keyboard tanpa mouse.",
        h1: "Touchpad laptop tidak berfungsi, cek ini dulu",
        lead: "Seringnya touchpad cuma kekunci dari tombol keyboard. Coba dari langkah paling gampang, dan semuanya bisa kamu kerjain tanpa mouse.",
        demo: "ask",
        sections: [
            {
                h2: "Cek dua menit pertama",
                p: ["Urutannya dari yang paling sering jadi penyebab."],
                steps: [
                    "Cari tombol bergambar touchpad di baris F1 sampai F12. Tekan, atau tekan bareng tombol Fn.",
                    "Cabut mouse USB dan matiin Bluetooth. Ada laptop yang matiin touchpad waktu mouse tersambung.",
                    "Lap touchpad sampai kering. Tangan basah atau berminyak bikin gerakannya ngaco.",
                    "Nyalain ulang laptopnya. Tekan Alt dan F4 di desktop, pilih Restart pakai panah, lalu Enter.",
                ],
            },
            {
                h2: "Nyalain lagi dari pengaturan Windows",
                p: [
                    "Tekan tombol Windows dan I buat buka Settings. Di Windows 11 masuk ke Bluetooth & devices, lalu Touchpad. Di Windows 10 namanya Devices, lalu Touchpad.",
                    "Pindah pakai Tab dan panah, lalu tekan Spasi buat nyalain tombolnya.",
                ],
            },
            {
                h2: "Kalau belum juga, urus drivernya",
                p: [
                    "Microsoft nyaranin lewat Windows Update dulu. Kalau nggak ada yang baru, buka Device Manager dan cari touchpad di Human Interface Devices atau Mice and other pointing devices.",
                    "Hapus perangkatnya dari situ lalu nyalain ulang, nanti Windows masang drivernya lagi. Kalau tetap mati, hubungi pembuat laptopnya karena bisa jadi kabel atau touchpadnya yang rusak.",
                ],
            },
            {
                h2: "Sambil nunggu, kerja tetap jalan",
                p: [
                    "Kalau keyboardmu punya tombol angka di kanan, nyalain Mouse keys di Settings, Accessibility, Mouse. Angka 8, 4, 6, dan 2 gerakin kursor, angka 5 buat klik.",
                    "Buat kerjaan yang langkahnya banyak, Gesit bisa gerakin kursor dari suaramu. Pasang selagi kamu masih bisa pakai mouse pinjaman, biar gampang.",
                ],
            },
        ],
        faq: [
            {
                q: "Kenapa touchpad nggak bisa scroll dua jari?",
                a: "Biasanya pilihan scroll-nya mati. Cek di halaman Touchpad yang sama, di bagian Scroll & zoom.",
            },
            {
                q: "Kenapa touchpad nggak bisa klik kanan?",
                a: "Coba ketuk pakai dua jari. Dari keyboard, Shift dan F10 ngebuka menu yang sama.",
            },
            {
                q: "Tombol touchpad di ASUS, Lenovo, HP, dan Acer yang mana?",
                a: "Beda tiap model, jadi cari gambar touchpadnya di baris F atau buku panduannya.",
            },
            {
                q: "Gesit bisa benerin touchpad?",
                a: "Nggak. Dia cuma bantu kamu tetap kerja selagi touchpadnya mati.",
            },
        ],
        sources: [
            {
                name: "Microsoft, Fix touchpad problems in Windows",
                url: "https://support.microsoft.com/en-us/windows/hardware/input-devices/fix-touchpad-problems-in-windows",
            },
            mouseKeys,
        ],
        next: [
            "pakai-laptop-tanpa-mouse",
            "keyboard-laptop-tidak-berfungsi",
            "kontrol-laptop-pakai-suara",
        ],
    },
    {
        slug: "keyboard-laptop-tidak-berfungsi",
        label: "Keyboard laptop tidak berfungsi",
        title: "Keyboard laptop tidak berfungsi? Ini cara tetap ngetik | Gesit",
        description:
            "Keyboard laptop tidak berfungsi sebagian atau semua? Cara cek penyebabnya, buka keyboard layar, login tanpa keyboard, dan tetap ngetik pakai suara.",
        h1: "Keyboard laptop tidak berfungsi, gini cara tetap ngetik",
        lead: "Mulai dari cari tahu yang rusak itu tombolnya atau pengaturannya. Sambil dibenerin, kamu bisa ngetik pakai keyboard di layar atau pakai suara.",
        demo: "say",
        sections: [
            {
                h2: "Baca gejalanya dulu",
                p: ["Gejalanya sering udah nunjukin penyebabnya."],
                table: {
                    head: ["Gejala", "Kemungkinan", "Coba ini"],
                    rows: [
                        [
                            "Beberapa huruf mati",
                            "Kotoran atau tombol rusak",
                            "Matiin laptop, bersihin sela tombol",
                        ],
                        [
                            "Huruf jadi angka",
                            "Num Lock nyala",
                            "Tekan Num Lock atau Fn dan Num Lock",
                        ],
                        [
                            "Harus ditekan lama",
                            "Filter keys nyala",
                            "Matiin di Accessibility, Keyboard",
                        ],
                        [
                            "Simbolnya ketuker",
                            "Bahasa keyboard berubah",
                            "Tekan Windows dan Spasi",
                        ],
                        [
                            "Mati semua",
                            "Driver atau kabel",
                            "Nyalain ulang, coba keyboard USB",
                        ],
                    ],
                },
            },
            {
                h2: "Munculin keyboard di layar",
                p: [
                    "Di Windows, buka Settings, Accessibility, Keyboard, lalu nyalain On-Screen Keyboard. Kamu ngetik dengan ngeklik hurufnya dan nggak perlu layar sentuh.",
                    "Belum bisa login? Di layar masuk, klik gambar Accessibility di pojok kanan bawah, lalu pilih On-Screen Keyboard. Password bisa kamu klik dari situ.",
                ],
            },
            {
                h2: "Ngetik pakai suara",
                p: [
                    "Ngeklik huruf satu-satu cukup buat password, tapi capek buat satu halaman. Buat teks panjang bahasa Indonesia, pakai menu Dikte di Google Dokumen.",
                    "Kalau yang kamu butuhin itu kerjaannya beres, minta Gesit. Dia bisa buka aplikasi, ngeklik kolom, dan ngetik isinya dari omonganmu.",
                ],
            },
            {
                h2: "Kapan dibawa servis",
                p: [
                    "Coba keyboard USB pinjaman. Kalau keyboard itu normal, berarti keyboard laptopnya yang bermasalah dan biasanya perlu diganti.",
                    "Kalau habis ketumpahan air, matiin laptopnya sekarang, cabut charger, dan jangan dinyalain buat ngetes. Bawa ke servis secepatnya.",
                ],
            },
        ],
        faq: [
            {
                q: "Kenapa keyboard laptop tidak bisa mengetik huruf tertentu?",
                a: "Kalau cuma beberapa tombol, biasanya kotor atau jalurnya rusak. Keyboard layar bisa bantu ngecek, karena hurufnya tetap keluar kalau diklik.",
            },
            {
                q: "Gimana cara login kalau keyboardnya mati?",
                a: "Pakai On-Screen Keyboard dari tombol Accessibility di layar masuk.",
            },
            {
                q: "Bisa pakai HP sebagai keyboard?",
                a: "Ada aplikasinya, tapi dia bisa lihat semua yang kamu ketik. Pilih yang pembuatnya jelas.",
            },
            {
                q: "Gesit bisa dipakai buat ngisi password?",
                a: "Jangan. Password yang diucapin kedengeran orang dan teksnya sampai ke model AI. Pakai keyboard layar.",
            },
        ],
        sources: [
            {
                name: "Microsoft, Use the On-Screen Keyboard",
                url: "https://support.microsoft.com/en-us/accessibility/windows/use-the-on-screen-keyboard-osk-to-type",
            },
            googleDocsVoice,
        ],
        next: [
            "touchpad-laptop-tidak-berfungsi",
            "cara-mengetik-dengan-suara-di-laptop",
            "fitur-aksesibilitas-laptop",
        ],
    },
    {
        slug: "cara-mengaktifkan-mikrofon-di-laptop",
        label: "Cara mengaktifkan mikrofon laptop",
        title: "Cara mengaktifkan mikrofon di laptop Windows dan Mac | Gesit",
        description:
            "Cara mengaktifkan mikrofon di laptop Windows 11, Windows 10, dan Mac, plus cara ngetes suaranya sebelum Zoom, Google Meet, atau perintah suara.",
        h1: "Cara mengaktifkan mikrofon di laptop",
        lead: "Mikrofon yang diam biasanya karena izinnya mati, mikrofon yang kepilih salah, atau tombol mute-nya nyala. Cek tiga hal itu dan tes suaranya sebelum nyalahin laptop.",
        demo: "local",
        sections: [
            {
                h2: "Windows 11",
                p: ["Dua halaman pengaturan ini beresin kebanyakan kasus."],
                steps: [
                    "Buka Settings, Privacy & security, Microphone.",
                    "Nyalain Microphone access dan Let apps access your microphone.",
                    "Nyalain juga Let desktop apps access your microphone. Zoom versi unduhan dan Gesit masuk ke sini.",
                    "Pindah ke Settings, System, Sound, lalu pilih mikrofonnya di bagian Input.",
                    "Buka mikrofon itu, tekan Start test, ngomong, lalu putar hasilnya.",
                ],
            },
            {
                h2: "Windows 10 dan Mac",
                p: [
                    "Di Windows 10, izinnya ada di Settings, Privacy, Microphone. Pilihan mikrofonnya di Settings, System, Sound.",
                    "Di Mac, buka System Settings, Privacy & Security, Microphone, dan nyalain aplikasinya. Pilih mikrofonnya di Sound, bagian Input, lalu lihat batang suaranya gerak waktu kamu ngomong.",
                ],
            },
            {
                h2: "Jalan di satu aplikasi, mati di yang lain",
                p: [
                    "Google Meet jalan di browser, jadi izinnya ada dua lapis. Cek izin browser di Windows, lalu klik gambar di sebelah alamat web dan izinin mikrofonnya.",
                    "Zoom dan Teams punya pilihan mikrofon sendiri. Habis nyolokin headset, aplikasinya bisa masih pakai mikrofon yang lama.",
                ],
            },
            {
                h2: "Biar perintah suara kebaca",
                p: [
                    "Suara yang pelan masih kedengeran di telepon, tapi sering bikin perintah suara salah tulis. Naikin volume input, dan dekatin mikrofonnya. Headset murah biasanya ngalahin mikrofon laptop di ruangan yang rame.",
                    "Di Gesit, mikrofonnya dipilih di bagian Voice. Bar di layar nampilin kata yang dia dengar, jadi ketahuan dia salah dengar atau salah ngerti.",
                ],
            },
        ],
        faq: [
            {
                q: "Kenapa mikrofon laptop tidak berfungsi saat Zoom?",
                a: "Cek Let desktop apps access your microphone di Windows, lalu pilih mikrofon yang benar di pengaturan Audio Zoom.",
            },
            {
                q: "Tombol mikrofon di keyboard buat apa?",
                a: "Di banyak laptop itu tombol mute. Kalau lampunya nyala, mikrofonnya biasanya lagi dimatiin.",
            },
            {
                q: "Mikrofonnya kebaca tapi suaranya pelan?",
                a: "Naikin Input volume di halaman Sound, lalu tes lagi.",
            },
            {
                q: "Aman nggak mikrofonnya nyala terus?",
                a: "Windows dan Mac nampilin tanda waktu mikrofon dipakai. Gesit cuma dengerin selama modenya nyala, dan mikrofonnya ditutup waktu layar dikunci.",
            },
        ],
        sources: [
            {
                name: "Microsoft, Fix microphone problems",
                url: "https://support.microsoft.com/en-us/windows/hardware/drivers/fix-microphone-problems",
            },
        ],
        next: [
            "cara-mengetik-dengan-suara-di-laptop",
            "kontrol-laptop-pakai-suara",
            "asisten-suara-laptop",
        ],
    },
    {
        slug: "apa-itu-ai-agent",
        label: "Apa itu AI agent",
        title: "Apa itu AI agent? Contoh dan bedanya dengan chatbot | Gesit",
        description:
            "AI agent adalah AI yang ngejalanin langkah sendiri buat nyampai ke tujuanmu. Ini contohnya, perbedaan AI agent dan chatbot, plus risiko yang perlu kamu tahu.",
        h1: "Apa itu AI agent, dan apa bedanya dengan chatbot?",
        lead: "AI agent adalah program yang dikasih tujuan, lalu milih dan ngejalanin langkahnya sendiri pakai alat yang dia punya. Chatbot berhenti di jawaban, agent lanjut sampai ke tindakan.",
        demo: "ask",
        sections: [
            {
                h2: "Perbedaan AI agent dan chatbot",
                p: [
                    "Model AI di baliknya bisa sama. Bedanya di apa yang boleh dia lakuin.",
                ],
                table: {
                    head: ["", "Chatbot", "AI agent"],
                    rows: [
                        ["Kamu ngasih", "Pertanyaan", "Tujuan"],
                        ["Kamu dapat", "Teks", "Kerjaan yang udah dijalanin"],
                        [
                            "Alatnya",
                            "Percakapan",
                            "Browser, file, layar, atau terminal",
                        ],
                        [
                            "Kalau salah",
                            "Jawabannya keliru",
                            "Ada yang beneran berubah",
                        ],
                    ],
                },
            },
            {
                h2: "Cara kerjanya",
                p: [
                    "Agent muter di satu lingkaran. Dia lihat keadaan sekarang, milih satu langkah, ngejalanin, lalu lihat hasilnya. Lingkaran itu berhenti waktu tujuannya kecapai atau waktu dia perlu nanya kamu.",
                    "Contohnya kamu minta ganti nama file invoice. Agent buka foldernya, nemu filenya, ngetik nama barunya, lalu ngecek namanya udah berubah.",
                ],
            },
            {
                h2: "Contoh AI agent",
                p: [
                    "Buat ngoding ada Claude Code, Codex, dan OpenCode. Mereka baca proyekmu, ngubah kode, dan jalanin tesnya. Buat alur kerja kantor, ada alat kayak n8n yang nyambungin layanan satu ke yang lain.",
                    "Buat dipakai di layar laptop ada agen desktop. Gesit termasuk di sini. Kamu ngomong, dia yang ngeklik dan ngetik di aplikasi yang kebuka.",
                ],
            },
            {
                h2: "Risikonya",
                p: [
                    "Karena bisa bertindak, agent bisa salah bertindak. Dia juga bisa kepancing tulisan di halaman web yang nyamar jadi perintah. Serangan ini namanya prompt injection, dan OWASP bilang belum jelas ada cara yang nahan semuanya.",
                    "Jadi pilih agent yang nanya sebelum hapus, kirim, atau bayar. Mulai dari kerjaan yang gampang dibatalin.",
                ],
            },
        ],
        faq: [
            {
                q: "Apakah ChatGPT itu AI agent?",
                a: "Waktu cuma jawab pertanyaan, dia chatbot. Waktu dia pakai browser atau aplikasi buat nyelesaiin tugas, dia kerja sebagai agent.",
            },
            {
                q: "Ada AI agent gratis?",
                a: "Ada. Gesit dan OpenCode programnya gratis. Model AI-nya bisa gratis atau berbayar, tergantung pilihanmu.",
            },
            {
                q: "AI agent untuk apa aja?",
                a: "Ngoding, ngumpulin data, ngisi form, ngerapiin file, dan kerjaan lain yang langkahnya berubah-ubah.",
            },
            {
                q: "Apa bedanya sama makro atau RPA?",
                a: "Makro dan RPA ngulang langkah yang udah ditentuin. Agent mutusin langkahnya dari keadaan saat itu.",
            },
        ],
        sources: [
            {
                name: "OWASP, Prompt Injection",
                url: "https://genai.owasp.org/llmrisk/llm01-prompt-injection/",
            },
        ],
        next: [
            "ai-yang-bisa-gerakin-mouse",
            "apa-itu-claude-code",
            "auto-klik-di-laptop",
        ],
    },
    {
        slug: "ai-lokal-di-laptop",
        label: "AI lokal dan offline di laptop",
        title: "AI lokal di laptop, jalan offline tanpa internet | Gesit",
        description:
            "AI lokal adalah model AI yang jalan di laptopmu sendiri, bisa offline dan gratis. Ini spesifikasi yang dibutuhin, cara mulai, dan kapan lebih baik online.",
        h1: "AI lokal di laptop, bisa jalan tanpa internet",
        lead: "AI lokal adalah model AI yang file dan prosesnya ada di laptopmu. Datanya nggak keluar dan nggak ada tagihan per pemakaian. Gantinya, laptopmu yang kerja keras.",
        demo: "local",
        sections: [
            {
                h2: "Untung ruginya",
                p: ["Nggak ada yang selalu menang, jadi lihat kebutuhanmu."],
                table: {
                    head: ["", "AI lokal", "AI online"],
                    rows: [
                        ["Data", "Tetap di laptop", "Dikirim ke penyedia"],
                        ["Internet", "Cuma buat unduh", "Selalu perlu"],
                        [
                            "Biaya",
                            "Listrik dan perangkat",
                            "Gratis terbatas atau bayar",
                        ],
                        [
                            "Kepintaran",
                            "Tergantung ukuran yang muat",
                            "Biasanya lebih tinggi",
                        ],
                        [
                            "Kecepatan",
                            "Tergantung laptopmu",
                            "Tergantung jaringan",
                        ],
                    ],
                },
            },
            {
                h2: "Kira-kira butuh laptop kayak apa",
                p: [
                    "Lihat ukuran file modelnya dulu. Model itu harus muat di memori kartu grafis, atau di RAM kalau nggak ada kartu grafisnya. Sisain juga buat Windows dan browser.",
                    "Laptop RAM 8 GB cukup buat nyoba model kecil. RAM 16 GB lebih lega. Kalau modelnya nggak muat, laptopnya jadi lemot banget dan itu tandanya pilih ukuran yang lebih kecil.",
                ],
            },
            {
                h2: "Cara mulai",
                p: [
                    "Ollama dan LM Studio dua pilihan yang umum dan gratis diunduh.",
                ],
                steps: [
                    "Pasang salah satunya dari situs resminya.",
                    "Unduh satu model yang ukurannya jauh di bawah RAM-mu.",
                    "Coba ngobrol dan rasain kecepatannya.",
                    "Matiin internet, lalu tanya lagi buat mastiin dia beneran lokal.",
                ],
            },
            {
                h2: "Bikin AI lokalnya bisa kerja",
                p: [
                    "Biasanya ujungnya cuma jendela obrolan. Kalau modelnya bisa baca gambar, kamu bisa nyambungin dia ke Gesit. Suaramu udah diproses di laptop, jadi dengan model lokal, gambar layarnya juga nggak ke mana-mana.",
                    "Model kecil lebih sering salah klik dibanding model besar. Mulai dari permintaan pendek dan biarin pengaturan minta izinnya nyala.",
                ],
            },
        ],
        faq: [
            {
                q: "Apakah AI lokal gratis?",
                a: "Aplikasinya dan banyak modelnya gratis. Cek lisensi tiap model kalau mau dipakai buat bisnis.",
            },
            {
                q: "Bisa tanpa kartu grafis?",
                a: "Bisa buat model kecil, cuma lebih pelan.",
            },
            {
                q: "Ada aplikasi AI offline buat PC selain chatbot?",
                a: "Ada. Pengenalan suara juga bisa jalan offline, dan Gesit pakai itu buat ngubah omonganmu jadi teks.",
            },
            {
                q: "AI lokal bisa bahasa Indonesia?",
                a: "Banyak yang bisa, tapi kualitasnya beda-beda. Tes pakai pertanyaan dari kerjaanmu sendiri.",
            },
        ],
        next: [
            "cara-install-ollama-di-windows",
            "aplikasi-ai-gratis-untuk-laptop",
            "cara-mengunduh-ai-di-laptop",
            "ai-agent-ringan-untuk-laptop",
        ],
    },
    {
        slug: "cara-install-ollama-di-windows",
        label: "Cara install Ollama di Windows",
        title: "Cara install Ollama di Windows dan fungsinya | Gesit",
        description:
            "Ollama adalah aplikasi gratis buat jalanin model AI di laptop sendiri. Ini cara install Ollama di Windows, pindahin ke drive D, dan nyambungin ke Gesit.",
        h1: "Cara install Ollama di Windows, dari unduh sampai dipakai",
        lead: "Ollama itu aplikasi buat ngunduh dan ngejalanin model AI di laptopmu sendiri. Pasangnya kayak aplikasi biasa dan nggak perlu hak administrator.",
        demo: "local",
        sections: [
            {
                h2: "Yang perlu dicek dulu",
                p: [
                    "Dokumentasi Ollama minta Windows 10 versi 22H2 atau yang lebih baru. Siapin minimal 4 GB buat programnya, di luar modelnya. Satu model bisa beberapa GB sampai puluhan GB.",
                    "Kartu grafis NVIDIA dan AMD Radeon didukung. Tanpa itu dia tetap jalan di prosesor, lebih pelan.",
                ],
            },
            {
                h2: "Langkah pasangnya",
                p: ["Sekitar sepuluh menit, di luar waktu unduh model."],
                steps: [
                    "Unduh `OllamaSetup.exe` dari ollama.com.",
                    "Buka filenya dan ikuti sampai selesai.",
                    "Buka PowerShell, lalu jalanin `ollama run gemma4`.",
                    "Tunggu modelnya keunduh, lalu ketik pertanyaan pertamamu.",
                    "Ketik `/bye` buat keluar. Ollama tetap nyala di belakang.",
                ],
            },
            {
                h2: "Pindahin model ke drive D",
                p: [
                    "Drive C cepat penuh karena model. Buka pengaturan environment variables di Windows, bikin variabel `OLLAMA_MODELS`, dan isi dengan folder di drive D.",
                    "Habis itu keluar dari Ollama lewat ikonnya di pojok kanan bawah dan buka lagi. Waktu Ollama dihapus, model di folder pindahan ini nggak ikut kehapus, jadi hapus sendiri.",
                ],
            },
            {
                h2: "Sambungin ke Gesit",
                p: [
                    "Ollama buka layanan di laptopmu di alamat `http://localhost:11434`. Di Gesit, pilih penyedia yang cocok dengan OpenAI dan isi alamat itu dengan akhiran `/v1`, lalu tulis nama modelnya.",
                    "Pilih model yang bisa baca gambar, soalnya Gesit kerja dari gambar layar. Di situs Ollama modelnya bertanda vision. Sambungan ini udah dites dengan server tiruan dan belum dengan Ollama langsung, jadi kabarin kami kalau ada yang aneh.",
                ],
            },
        ],
        faq: [
            {
                q: "Ollama untuk apa?",
                a: "Buat ngejalanin model AI di komputer sendiri dan nyediain model itu ke aplikasi lain.",
            },
            {
                q: "Apakah Ollama gratis?",
                a: "Aplikasi dan model lokalnya gratis diunduh. Ollama juga punya model cloud yang jalan di server mereka, dan itu beda urusan sama yang lokal.",
            },
            {
                q: "Model apa yang ringan?",
                a: "Pilih yang ukuran unduhannya paling jauh di bawah RAM-mu. Daftarnya di ollama.com bisa disaring dari ukuran.",
            },
            {
                q: "Cara hapusnya?",
                a: "Lewat Add or remove programs di pengaturan Windows.",
            },
        ],
        sources: [
            { name: "Ollama, Windows", url: "https://docs.ollama.com/windows" },
            {
                name: "Ollama, Vision",
                url: "https://docs.ollama.com/capabilities/vision",
            },
        ],
        next: [
            "ai-lokal-di-laptop",
            "cara-mengunduh-ai-di-laptop",
            "aplikasi-ai-gratis-untuk-laptop",
        ],
    },
    {
        slug: "cara-rename-banyak-file",
        label: "Cara rename banyak file",
        title: "Cara rename banyak file sekaligus di Windows dan Mac | Gesit",
        description:
            "Cara rename banyak file sekaligus di laptop, dengan nama berurutan atau nama berbeda. Pakai File Explorer, PowerRename, Finder di Mac, atau tinggal nyuruh.",
        h1: "Cara rename banyak file sekaligus",
        lead: "Buat nama yang berurutan, File Explorer udah cukup. Buat ganti sebagian kata, pakai PowerRename. Kalau tiap file butuh nama yang beda dari isinya, baru enak pakai AI.",
        demo: "say",
        sections: [
            {
                h2: "Nama berurutan, tanpa aplikasi tambahan",
                p: ["Hasilnya kayak Liburan (1), Liburan (2), dan seterusnya."],
                steps: [
                    "Buka foldernya di File Explorer.",
                    "Pilih semua file pakai Ctrl dan A.",
                    "Tekan F2, ketik nama barunya, lalu Enter.",
                    "Salah? Langsung tekan Ctrl dan Z.",
                ],
            },
            {
                h2: "Ganti atau hapus kata di banyak nama",
                p: [
                    "PowerRename ada di dalam PowerToys, aplikasi gratis dari Microsoft. Habis dipasang, pilih filenya, klik kanan, lalu pilih Rename with PowerRename. Isi kata yang dicari dan penggantinya.",
                    "Yang enak, ada pratinjau sebelum kamu setuju. Di Mac fiturnya bawaan. Pilih filenya di Finder, klik kanan, pilih Rename, lalu pilih Replace Text, Add Text, atau Format.",
                ],
            },
            {
                h2: "Nama yang beda-beda",
                p: [
                    "Ini bagian yang paling makan waktu. Pilih caranya dari jumlah filenya.",
                ],
                table: {
                    head: ["Jumlah file", "Cara yang pas"],
                    rows: [
                        [
                            "Di bawah sepuluh",
                            "F2 lalu Tab, langsung pindah ke file berikutnya",
                        ],
                        [
                            "Belasan, namanya dari isi file",
                            "Suruh Gesit, lalu cek hasilnya",
                        ],
                        [
                            "Ratusan, ada daftarnya di Excel",
                            "Skrip atau perintah ren di Command Prompt",
                        ],
                    ],
                },
            },
            {
                h2: "Kalau nyuruh Gesit",
                p: [
                    "Buka foldernya, lalu bilang misalnya ganti nama tiap invoice jadi bulan dan nama tokonya. Gesit lihat layarnya dan ngetik nama barunya satu-satu. Enak buat belasan file, terlalu lambat buat ratusan.",
                    "Salin foldernya dulu. Nama file yang salah gampang dibenerin kalau aslinya masih ada.",
                ],
            },
        ],
        faq: [
            {
                q: "Cara rename file di laptop yang paling cepat?",
                a: "Klik filenya sekali, tekan F2, ketik, lalu Enter.",
            },
            {
                q: "Cara rename banyak file pakai CMD?",
                a: "Buka Command Prompt di folder itu. Contohnya `ren *.jpeg *.jpg` buat ganti semua akhirannya.",
            },
            {
                q: "Kenapa filenya nggak bisa diganti nama?",
                a: "Biasanya lagi kebuka di aplikasi lain. Tutup dulu, lalu coba lagi.",
            },
            {
                q: "Akhiran kayak .pdf boleh dihapus?",
                a: "Jangan. Windows pakai akhiran itu buat tahu file dibuka pakai apa.",
            },
        ],
        sources: [
            {
                name: "Microsoft, PowerRename",
                url: "https://learn.microsoft.com/en-us/windows/powertoys/powerrename",
            },
            {
                name: "Apple, Rename files on Mac",
                url: "https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-on-mac-mchlp1144/mac",
            },
        ],
        next: [
            "auto-klik-di-laptop",
            "ai-yang-bisa-gerakin-mouse",
            "asisten-suara-laptop",
        ],
    },
    {
        slug: "chatgpt-di-laptop",
        label: "ChatGPT di laptop",
        title: "Cara download ChatGPT di laptop dan batasannya | Gesit",
        description:
            "Cara download ChatGPT di laptop Windows, Mac, dan Linux dari situs resminya, syarat sistemnya, dan apa ChatGPT bisa mengontrol laptopmu.",
        h1: "Cara download ChatGPT di laptop",
        lead: "Aplikasi resminya ada di chatgpt.com/download buat Windows dan Mac. Kalau laptopmu pas-pasan, versi browser juga cukup dan nggak perlu pasang apa-apa.",
        demo: "ask",
        sections: [
            {
                h2: "Syarat dan tempat unduhnya",
                p: ["Dari halaman bantuan OpenAI, dicek Desember 2026."],
                table: {
                    head: ["Laptop", "Syarat", "Unduh dari"],
                    rows: [
                        [
                            "Windows",
                            "Windows 10 versi 17763 ke atas",
                            "chatgpt.com/download",
                        ],
                        [
                            "Mac",
                            "macOS 14 ke atas, Apple atau Intel",
                            "chatgpt.com/download",
                        ],
                        [
                            "Linux",
                            "Masih preview, Ubuntu dan Fedora",
                            "Panduan Linux OpenAI",
                        ],
                        ["Yang lain", "Browser", "chatgpt.com"],
                    ],
                },
            },
            {
                h2: "Langkahnya",
                p: [
                    "Hati-hati sama iklan di hasil pencarian. Ketik alamatnya sendiri.",
                ],
                steps: [
                    "Buka `chatgpt.com/download` di browser.",
                    "Pilih versi buat laptopmu dan buka filenya.",
                    "Login pakai akunmu, atau daftar dulu.",
                    "Cari ChatGPT di menu aplikasi kalau mau buka lagi.",
                ],
            },
            {
                h2: "Bisa nggak ChatGPT ngontrol laptop?",
                p: [
                    "Bisa, lewat fitur Computer Use di aplikasi desktopnya buat Mac dan Windows, di wilayah yang didukung. Nyalainnya dari Settings, Computer use. Dia minta izin sebelum pakai satu aplikasi.",
                    "Di Windows dia makai layar yang lagi kamu pakai, jadi pointernya gerak dan kamu nunggu dulu. Ada juga Skydive yang lebih cepat dan bisa disuruh pakai suara, tapi waktu diumumin cuma buat Mac dengan paket Pro dan Business Premium.",
                ],
            },
            {
                h2: "Di mana Gesit masuk",
                p: [
                    "Gesit nggak terikat satu AI. Kamu bisa pakai Codex dengan akun OpenAI-mu, AI lain, atau model di laptop sendiri. Dia disuruh pakai suara di Windows, Mac, dan Linux, dan kodenya terbuka.",
                    "Kalau kamu udah nyaman sama ChatGPT dan laptopmu didukung, Computer Use dari OpenAI lebih matang. Gesit masih versi awal.",
                ],
            },
        ],
        faq: [
            {
                q: "Apakah ChatGPT di laptop gratis?",
                a: "Aplikasinya gratis diunduh dan ada paket gratisnya. Fitur dan jatahnya beda di tiap paket.",
            },
            {
                q: "Kenapa ChatGPT di laptop lemot?",
                a: "Coba obrolan baru, soalnya obrolan yang panjang banget bikin halamannya berat. Tutup juga tab yang nggak dipakai.",
            },
            {
                q: "Bisa pasang file APK ChatGPT di laptop?",
                a: "Nggak perlu. APK itu buat Android, dan versi laptopnya udah ada.",
            },
            {
                q: "Gesit buatan OpenAI?",
                a: "Nggak. Gesit proyek independen. ChatGPT, Codex, dan Skydive milik OpenAI.",
            },
        ],
        sources: [
            {
                name: "OpenAI, Download ChatGPT",
                url: "https://chatgpt.com/download/",
            },
            {
                name: "OpenAI, ChatGPT for Windows",
                url: "https://help.openai.com/en/articles/9982051-using-the-chatgpt-windows-app",
            },
            {
                name: "OpenAI, ChatGPT for macOS",
                url: "https://help.openai.com/en/articles/9275200-downloading-the-chatgpt-macos-app",
            },
            {
                name: "OpenAI, Computer Use",
                url: "https://learn.chatgpt.com/docs/computer-use",
            },
            {
                name: "OpenAI community, Meet Skydive",
                url: "https://community.openai.com/t/meet-skydive-use-your-computer-at-the-speed-of-thought/1431315",
            },
        ],
        next: [
            "cara-mengunduh-ai-di-laptop",
            "ai-yang-bisa-gerakin-mouse",
            "apa-itu-claude-code",
        ],
    },
    {
        slug: "apa-itu-claude-code",
        label: "Apa itu Claude Code",
        title: "Apa itu Claude Code? Fungsi, harga, cara pakai | Gesit",
        description:
            "Claude Code adalah asisten ngoding dari Anthropic yang jalan di terminal. Ini fungsinya, apa bisa gratis, cara install di Windows, dan nyuruhnya pakai suara.",
        h1: "Apa itu Claude Code, dan bisa dipakai gratis nggak?",
        lead: "Claude Code adalah alat ngoding dari Anthropic. Dia baca proyekmu, ngubah file, dan ngejalanin perintah dari terminal. Paket gratis Claude belum termasuk Claude Code.",
        demo: "say",
        sections: [
            {
                h2: "Fungsinya",
                p: [
                    "Kamu nulis permintaan biasa, misalnya benerin error di halaman login. Claude Code nyari filenya, ngubah kodenya, lalu bisa jalanin tes buat mastiin. Selain terminal, ada juga di aplikasi desktop, web, dan editor kayak VS Code.",
                    "Kalau kamu nggak ngoding, dia tetap bisa bantu ngolah file di satu folder. Buat nulis dan tanya jawab, aplikasi Claude biasa lebih nyaman.",
                ],
            },
            {
                h2: "Bisa gratis?",
                p: [
                    "Ini kata dokumentasi dan halaman harga Anthropic di bulan Desember 2026.",
                ],
                table: {
                    head: ["Cara", "Claude Code", "Biaya"],
                    rows: [
                        ["Paket Free", "Nggak termasuk", "0 dolar"],
                        [
                            "Paket Pro",
                            "Termasuk",
                            "20 dolar sebulan, lebih murah kalau tahunan",
                        ],
                        ["Akun Console", "Bisa", "Sesuai pemakaian"],
                    ],
                },
            },
            {
                h2: "Install di Windows",
                p: [
                    "Butuh Windows 10 versi 1809 ke atas dan RAM 4 GB. Nggak perlu hak administrator.",
                ],
                steps: [
                    "Buka PowerShell.",
                    "Jalanin `irm https://claude.ai/install.ps1 | iex`.",
                    "Tutup, buka PowerShell baru, lalu ketik `claude --version`.",
                    "Masuk ke folder proyekmu dan ketik `claude`.",
                    "Login lewat browser yang kebuka.",
                ],
            },
            {
                h2: "Dipakai sebagai otaknya Gesit",
                p: [
                    "Kalau Claude Code udah login di laptopmu, Gesit bisa pakai itu. Kamu ngomong, Claude yang mikir, dan Gesit yang ngeklik dan ngetik di layar. Gesit nggak minta dan nggak nyimpen akunmu. Bisa juga sebaliknya. Daftarin Gesit di Claude Code, lalu minta dari situ waktu kamu butuh sesuatu di layar.",
                    "Pemakaiannya motong jatah paketmu sendiri. Kombinasi ini yang paling sering kami jalanin, di laptop Linux.",
                ],
            },
        ],
        faq: [
            {
                q: "Apa bedanya Claude dan Claude Code?",
                a: "Claude itu asisten buat ngobrol dan nulis. Claude Code kerja langsung di file proyek dan terminal.",
            },
            {
                q: "Apakah harus bisa ngoding?",
                a: "Nggak wajib, tapi kamu perlu bisa ngecek hasilnya. Selalu simpan cadangan.",
            },
            {
                q: "Ada alternatif yang gratis?",
                a: "OpenCode itu open source dan bisa dipasangin berbagai model, termasuk yang gratis. Gesit juga bisa pakai OpenCode.",
            },
            {
                q: "Gesit buatan Anthropic?",
                a: "Nggak. Gesit proyek independen. Claude dan Claude Code milik Anthropic.",
            },
        ],
        sources: [
            {
                name: "Anthropic, Claude Code overview",
                url: "https://code.claude.com/docs/en/overview",
            },
            {
                name: "Anthropic, Claude Code setup",
                url: "https://code.claude.com/docs/en/setup",
            },
            { name: "Anthropic, Pricing", url: "https://claude.com/pricing" },
        ],
        next: [
            "apa-itu-ai-agent",
            "chatgpt-di-laptop",
            "ai-yang-bisa-gerakin-mouse",
        ],
    },
    {
        slug: "auto-klik-di-laptop",
        label: "Auto klik di laptop",
        title: "Cara auto klik di laptop, pilih alat yang pas | Gesit",
        description:
            "Cara auto klik di laptop dengan aman. Kapan pakai auto clicker, makro, atau AI yang lihat layar, plus cara menghindari aplikasi klik otomatis yang nakal.",
        h1: "Cara auto klik di laptop, pilih dari kerjaannya",
        lead: "Klik yang sama berulang-ulang paling enak pakai auto clicker. Urutan yang tetap cocok pakai makro. Kalau tombolnya pindah-pindah, butuh alat yang bisa lihat layar.",
        demo: "ask",
        sections: [
            {
                h2: "Tiga jenis alatnya",
                p: ["Salah pilih alat bikin kamu kerja dua kali."],
                table: {
                    head: ["Alat", "Bisanya", "Lemahnya"],
                    rows: [
                        [
                            "Auto clicker",
                            "Klik cepat di satu titik",
                            "Nggak tahu apa yang dia klik",
                        ],
                        [
                            "Makro",
                            "Ngulang urutan klik dan ketikan",
                            "Kacau kalau jendelanya geser",
                        ],
                        [
                            "Agen desktop",
                            "Lihat layar, lalu mutusin",
                            "Lebih pelan, butuh model AI",
                        ],
                    ],
                },
            },
            {
                h2: "Auto klik sederhana di Windows",
                p: [
                    "AutoHotkey gratis dan open source, dan udah lama dipakai buat urusan ini. Kamu nulis satu baris buat klik dan satu baris buat jeda, lalu kasih tombol buat berhenti.",
                    "Selalu siapin tombol berhenti sebelum mulai. Klik yang jalan terus di tempat yang salah bisa ngehapus atau ngirim sesuatu.",
                ],
            },
            {
                h2: "Kalau tombolnya nggak selalu di tempat yang sama",
                p: [
                    "Contohnya nutup jendela persetujuan yang beda-beda, atau mindahin data dari satu form ke form lain. Auto clicker nggak bisa baca layar, jadi di sini dia nyasar.",
                    "Gesit lihat layarnya tiap langkah. Kamu cukup bilang hasil yang kamu mau. Dia nggak cocok buat ribuan klik cepat, soalnya tiap keputusan lewat model AI.",
                ],
            },
            {
                h2: "Hati-hati waktu ngunduh",
                p: [
                    "Auto clicker sering jadi umpan buat nyelipin program nakal.",
                ],
                steps: [
                    "Unduh dari situs pembuatnya atau dari GitHub-nya.",
                    "Tolak tawaran pasang aplikasi lain waktu instalasi.",
                    "Cek filenya pakai antivirus bawaan Windows.",
                    "Jangan matiin antivirus cuma karena tutorialnya nyuruh.",
                ],
            },
        ],
        faq: [
            {
                q: "Bisa auto klik di laptop tanpa aplikasi?",
                a: "Windows nggak punya auto clicker bawaan. Mouse keys bisa bikin kamu klik dari keyboard, tapi tetap kamu yang nekan.",
            },
            {
                q: "Auto clicker itu virus?",
                a: "Nggak otomatis. Programnya sederhana, tapi banyak salinan yang diselipin macam-macam.",
            },
            {
                q: "Gesit bisa ngulang kerjaan tiap hari?",
                a: "Dia kerja waktu kamu minta. Buat yang terjadwal dan langkahnya tetap, skrip lebih pas.",
            },
        ],
        sources: [
            { name: "AutoHotkey", url: "https://www.autohotkey.com/" },
            mouseKeys,
        ],
        next: [
            "ai-yang-bisa-gerakin-mouse",
            "cara-rename-banyak-file",
            "apa-itu-ai-agent",
        ],
    },
    {
        slug: "fitur-aksesibilitas-laptop",
        label: "Fitur aksesibilitas laptop",
        title: "Fitur aksesibilitas laptop di Windows dan Mac | Gesit",
        description:
            "Fitur aksesibilitas laptop yang udah ada di Windows dan Mac buat tunanetra, tuli, dan yang susah pakai mouse atau keyboard, plus yang belum bahasa Indonesia.",
        h1: "Fitur aksesibilitas laptop yang udah kamu punya",
        lead: "Windows dan Mac punya pembaca layar, kaca pembesar, takarir, dan kontrol suara tanpa biaya tambahan. Banyak yang nggak tahu karena letaknya di satu menu yang jarang dibuka.",
        demo: "say",
        sections: [
            {
                h2: "Cara bukanya",
                p: [
                    "Di Windows, tekan tombol Windows dan U. Di Mac, buka System Settings lalu Accessibility. Di layar masuk Windows, gambar Accessibility ada di pojok kanan bawah, jadi bisa dipakai sebelum login.",
                    "Kalau ada yang nyala tanpa sengaja, misalnya laptop tiba-tiba ngebacain layar, matiin dari halaman yang sama.",
                ],
            },
            {
                h2: "Pilih dari kebutuhannya",
                p: [
                    "Semua yang ada di tabel ini bawaan, kecuali NVDA yang diunduh gratis.",
                ],
                table: {
                    head: ["Kebutuhan", "Windows", "Mac"],
                    rows: [
                        ["Layar dibacain", "Narrator atau NVDA", "VoiceOver"],
                        ["Tulisan lebih besar", "Magnifier", "Zoom"],
                        [
                            "Takarir dari suara laptop",
                            "Live captions",
                            "Live Captions",
                        ],
                        ["Susah pakai mouse", "Mouse keys", "Mouse Keys"],
                        [
                            "Susah pakai keyboard",
                            "On-Screen Keyboard",
                            "Accessibility Keyboard",
                        ],
                        [
                            "Kontrol pakai suara",
                            "Voice access",
                            "Voice Control",
                        ],
                    ],
                },
            },
            {
                h2: "Kendala bahasa Indonesia",
                p: [
                    "Waktu kami cek di bulan Desember 2026, bahasa Indonesia belum ada di daftar bahasa Voice access maupun Voice Control. Perintahnya harus bahasa Inggris atau bahasa lain yang didukung.",
                    "Buat ngetik, dikte di Mac dan di Google Dokumen udah bisa bahasa Indonesia.",
                ],
            },
            {
                h2: "Di mana Gesit bisa bantu",
                p: [
                    "Dengan mesin suara Qwen3-ASR atau Fun-ASR, Gesit nerima permintaan bahasa Indonesia sehari-hari, lalu ngeklik dan ngetik di layar. Pertanyaannya bisa dijawab dengan bilang ya atau tidak. Itu bisa ngurangin jumlah klik kalau tanganmu cepat capek atau sakit.",
                    "Batasnya juga perlu kamu tahu. Gesit nggak bacain isi layar, dan belum pernah dites orang yang bergantung pada alat bantu. Pakai sebagai tambahan, dan tetap andalin alat yang udah kamu percaya.",
                ],
            },
        ],
        faq: [
            {
                q: "Aplikasi laptop untuk tunanetra yang gratis apa?",
                a: "NVDA, pembaca layar gratis buat Windows yang dibuat komunitas tunanetra. Narrator dan VoiceOver udah ada di Windows dan Mac.",
            },
            {
                q: "Cara mematikan aksesibilitas di laptop?",
                a: "Tekan Windows dan U, lalu matiin fitur yang nyala satu-satu. Narrator bisa dimatiin dengan Windows, Ctrl, dan Enter.",
            },
            {
                q: "Apa itu teknologi asistif?",
                a: "Alat atau program yang bantu orang dengan disabilitas ngelakuin sesuatu, dari kursi roda sampai pembaca layar.",
            },
            {
                q: "Aku pengguna alat bantu, bisa kasih masukan?",
                a: "Bisa banget. Pakai tombol Kirim masukan di bawah halaman dan ceritain apa yang ngehalangin kamu.",
            },
        ],
        sources: [
            voiceAccess,
            mouseKeys,
            macFeatures,
            {
                name: "NV Access, About NVDA",
                url: "https://www.nvaccess.org/about-nvda/",
            },
        ],
        next: [
            "pakai-laptop-tanpa-mouse",
            "kontrol-laptop-pakai-suara",
            "cara-mengetik-dengan-suara-di-laptop",
        ],
    },
    {
        slug: "ai-agent-ringan-untuk-laptop",
        label: "AI agent yang ringan",
        title: "AI agent ringan untuk laptop, cukup satu program | Gesit",
        description:
            "Cari AI agent ringan untuk laptop? Ini cara Gesit nungguin layar tanpa ngecek terus-terusan, bagian mana yang tetap berat, dan setelan buat laptop lama.",
        h1: "AI agent ringan untuk laptop, diam kalau nggak ada kerjaan",
        lead: "Aplikasi yang nyala seharian mestinya nggak bikin laptop kerja seharian. Gesit itu satu program yang ditulis pakai Rust, dan dia baru lihat layar kalau ada yang berubah.",
        demo: "local",
        sections: [
            {
                h2: "Dia nunggu, nggak ngecek terus",
                p: [
                    "Cara gampang buat mantau layar itu motret terus, lalu dibandingin sama gambar sebelumnya. Laptopnya jadi sibuk padahal di layar nggak ada apa-apa.",
                    "Di Linux, sistemnya yang ngasih gambar ke Gesit, dan cuma waktu ada yang berubah. Selama layarnya diam, nggak ada gambar yang masuk sama sekali. Jumlah gambar per detiknya juga dibatasin, jadi layar yang rame nggak bikin dia kewalahan.",
                ],
                table: {
                    head: ["Lagi ada apa", "Gesit ngapain"],
                    rows: [
                        ["Layarnya diam", "Nggak nerima gambar"],
                        [
                            "Kamu nonton video dan nggak minta apa-apa",
                            "Nggak bandingin gambar",
                        ],
                        [
                            "Dia baru aja ngeklik",
                            "Lanjut begitu layarnya tenang",
                        ],
                        [
                            "Kamu minta dia jagain satu bagian",
                            "Lihat waktu bagian itu berubah",
                        ],
                    ],
                },
            },
            {
                h2: "Habis ngeklik, nggak pakai jeda tetap",
                p: [
                    "Skrip otomatis biasanya dikasih jeda yang sama tiap habis ngeklik, biar aplikasi yang paling lambat sempat kebuka. Gesit tahu kapan layarnya udah tenang, dan dia lanjut saat itu juga. Aplikasi yang cepat nggak ikut nunggu.",
                    "Kalau layarnya gerak terus, misalnya ada video yang lagi jalan, dia langsung ambil gambar.",
                ],
            },
            {
                h2: "Yang beneran makan tenaga",
                p: [
                    "Ada dua kerjaan yang berat, dan dua-duanya bisa kamu atur.",
                    "Yang pertama ngubah suara jadi teks. Ini jalan di laptopmu waktu kamu ngomong. Parakeet yang paling enteng dan cuma ngerti Inggris. Qwen3-ASR minta memori lebih banyak, apalagi yang ukuran besar. Yang kedua mikir harus klik apa, dan itu kerjaan model AI. Kalau modelnya online, yang kerja komputer penyedianya. Kalau modelnya lokal, laptopmu yang kerja, dan modelnya bakal jadi yang paling berat di situ.",
                ],
            },
            {
                h2: "Setelan buat laptop lama",
                p: ["Cukup diatur sekali di awal."],
                steps: [
                    "Sambungin model AI online, atau aplikasi AI yang udah kamu punya.",
                    "Di bagian Voice, pilih mesin suara yang kecil dan sebutin bahasa yang kamu pakai.",
                    "Pasang kata pemanggil biar obrolan orang di ruangan nggak dianggap permintaan.",
                    "Matiin mode dengerin kalau lagi nggak dipakai. Permintaannya masih bisa diketik.",
                ],
            },
            {
                h2: "Yang belum bisa kami bilang",
                p: [
                    "Cara nunggu layar ini masih baru dan belum pernah dicoba buat pemakaian sehari-hari. Di Windows dan Mac, Gesit harus lihat layarnya sendiri selama ada yang jalan, dan belum ada orang yang pakai dia langsung di sana.",
                    "Kami juga nggak nulis angka pemakaian prosesor dan RAM di sini, soalnya hasilnya tergantung model suara, layar, dan laptopmu. Buka aja Task Manager di sebelahnya, terus lihat sendiri.",
                ],
            },
        ],
        faq: [
            {
                q: "Laptop tanpa kartu grafis bisa pakai AI agent?",
                a: "Bisa, pakai model AI online. Ngubah suara jadi teks cukup pakai prosesor biasa. Kartu grafis baru kerasa perlu kalau modelnya kamu jalanin sendiri di laptop.",
            },
            {
                q: "Bikin lemot waktu nonton nggak?",
                a: "Waktu kamu nonton dan nggak minta apa-apa, Gesit nggak bandingin gambar. Waktu dia lagi kerja, dia memang harus lihat layarnya, dan jumlah gambarnya dibatasin.",
            },
            {
                q: "Kalau ringan, jawabnya jadi lebih cepat?",
                a: "Sedikit. Yang paling lama itu nunggu model AI-nya mikir, jadi milih model yang cepat lebih kerasa.",
            },
            {
                q: "Jendelanya ditutup, dia masih jalan?",
                a: "Masih, biar dia tetap bisa dengerin kamu. Kalau nggak mau, matiin di pengaturan, dan Gesit ikut berhenti waktu jendelanya ditutup.",
            },
        ],
        next: ["ai-lokal-di-laptop", "apa-itu-ai-agent"],
    },
];
