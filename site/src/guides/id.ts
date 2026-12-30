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
            "Daftarin Gesit di Claude Code, Codex, OpenCode, Antigravity CLI, atau Amp biar aplikasi itu bisa lihat layar, ngeklik, dan ngetik.",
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
                    "Buka Gesit dulu, login, lalu biarin jalan. Habis itu jalanin baris buat aplikasimu, cukup sekali. `gesit setup --mcp` juga nunjukin baris ini dengan alamat yang pas buat laptopmu, dan dia nggak ngubah apa-apa sendiri.",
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
                    "Browser juga cuma aplikasi buat dia. Dia kerja di browser yang udah kamu pakai lewat layar, pointer, dan keyboard, jadi akun yang udah login di situ ikut kepakai.",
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
                    "Baris di atas ngikutin dokumentasi tiap aplikasi per Desember 2026. Gesit dibuat di dan buat Linux. Di Windows dan Mac masih lebih jarang dicoba. Mulai dari hal kecil dulu.",
                ],
            },
        ],
        faq: [
            {
                q: "Perlu akun Gesit?",
                a: "Kamu login ke Gesit sekali di tiap komputer pakai email yang dipakai buat beli. Akun aplikasi AI-mu tetap ada di aplikasi itu dan nggak pernah dilihat Gesit.",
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
        title: "AI yang kerja di browser yang udah kamu pakai | Gesit",
        description:
            "Biarin AI ngisi formulir di browser yang udah kamu pakai, dengan akun yang udah login. Gesit kerja lewat layar, nggak perlu ekstensi.",
        h1: "AI yang kerja di browsermu sendiri",
        lead: "Banyak urusan di web ada di balik akunmu. AI yang datang dengan browsernya sendiri nggak bisa masuk ke situ. Gesit kerja di browser yang udah kebuka di laptopmu, lewat layar, pointer, dan keyboard.",
        demo: "browser",
        sections: [
            {
                h2: "Lewat layar, kayak kamu",
                p: [
                    "Buat Gesit, browser itu aplikasi biasa. Dia lihat gambar layar, ngeklik kolom, ngetik, dan gulir, sama kayak di aplikasi lain. Akun yang udah login di browsermu ikut kepakai, jadi formulir di balik akunmu juga kejangkau.",
                    "Nggak ada yang perlu dipasang di browsernya. Mintanya dari aplikasi AI-mu, atau langsung ke Gesit pakai suara atau ketikan.",
                ],
            },
            {
                h2: "Di mana dia berhenti",
                p: [
                    "Sebelum ngirim, bayar, beli, atau hapus sesuatu, dia nanya dulu. Kamu jawab lewat tombol Allow atau Deny, atau bilang yes atau no. Semenit nggak dijawab dihitung nggak.",
                    "Password, kode, dan data kartu mending tetap kamu yang ngetik. Dia juga nolak nyimpen yang kelihatan kayak password atau nomor kartu di ingatannya.",
                    "Yang dia lihat di layar, termasuk isi halamannya, ikut ke AI yang kamu pakai. Tutup tab yang nggak mau kamu tunjukin sebelum minta tolong.",
                ],
            },
            {
                h2: "Cara mulainya",
                p: ["Nggak ada langkah khusus buat browser."],
                steps: [
                    "Pasang Gesit dan buka.",
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Login, lalu pilih AI-mu dan centang bahasa yang kamu pakai di halaman Models.",
                    "Buka halaman yang mau diurus di browsermu.",
                    "Minta hasilnya, misalnya isi formulir ini pakai data di file alamat.",
                    "Cek kolomnya, lalu jawab pertanyaannya sebelum formulirnya dikirim.",
                ],
            },
            {
                h2: "Sejauh mana sekarang",
                p: [
                    "Gesit dibuat di dan buat Linux. Di Windows dan Mac masih lebih jarang dicoba. Coba dulu di halaman yang nggak penting, lalu cek lagi tiap kolomnya.",
                ],
            },
        ],
        faq: [
            {
                q: "Isi halamannya dikirim ke AI?",
                a: "Iya, lewat gambar layar yang dikirim ke AI yang kamu pakai. Gesit sendiri nggak ngirim apa pun ke pembuatnya.",
            },
            {
                q: "Bisa ngisi formulir pajak atau pemerintah?",
                a: "Itu salah satu tujuannya. Belum ada situs tertentu yang kami coba, jadi cek semua kolomnya sebelum kamu izinin dikirim.",
            },
            {
                q: "Halaman web bisa nyuruh-nyuruh dia?",
                a: "Gesit nerusin isi layar sebagai data dan bukan sebagai perintah. Itu ngurangin risikonya dan nggak ngilangin, jadi biarin pertanyaan sebelum ngirim tetap nyala.",
            },
            {
                q: "Perlu pasang ekstensi?",
                a: "Nggak. Dia kerja lewat layar, jadi browser apa aja yang kebuka di laptopmu bisa.",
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
        label: "Asisten rapat dan wawancara",
        title: "Asisten buat rapat, wawancara, dan telepon di laptop | Gesit",
        description:
            "Asisten di samping rapat, wawancara, atau diskusimu. Dia ngikutin obrolan dan nawarin usul jawaban yang tinggal kamu klik, pakai AI-mu sendiri.",
        h1: "Asisten di samping rapat dan wawancaramu",
        lead: "Ada yang nanya ke kamu dan kamu butuh waktu buat mikir. Assist nemenin di samping, ngikutin obrolannya, dan nawarin bantuan dalam bentuk gelembung yang tinggal kamu klik.",
        demo: "assist",
        sections: [
            {
                h2: "Di aplikasi apa aja",
                p: [
                    "Assist buat rapat, wawancara, telepon, atau diskusi, di Google Meet, Slack, WhatsApp, atau aplikasi lain. Nggak ada bot yang ikut masuk. Dia dengar suara laptopmu dan mikrofonmu, lalu nulis obrolannya di panel.",
                    "Kamu juga bisa ngasih tahu lagi ngurusin apa. Tulis beberapa baris di panel, atau kasih satu file atau folder, misalnya agenda atau proyek yang lagi kamu kerjain.",
                ],
            },
            {
                h2: "Gelembung yang bisa diklik",
                p: [
                    "Waktu obrolannya jeda, panelnya nawarin gelembung yang cocok. Nggak ada yang dikirim ke AI-mu sebelum kamu klik.",
                ],
                table: {
                    head: ["Gelembung", "Yang kamu dapat"],
                    rows: [
                        [
                            "Suggest a reply",
                            "Satu sampai tiga kalimat yang bisa langsung kamu ucapin",
                        ],
                        [
                            "Show the code solution",
                            "Idenya, kodenya dengan tombol salin, dan hitungan waktu dan memorinya",
                        ],
                        [
                            "Agree, Disagree, Neutral",
                            "Satu dua kalimat buat sisi yang kamu pilih",
                        ],
                        ["Ask a question", "Pertanyaan bagus buat diajuin"],
                        [
                            "Find the word",
                            "Kata bahasa Inggris yang lagi kamu cari, dengan artinya",
                        ],
                    ],
                },
            },
            {
                h2: "Bilang ke yang lain",
                p: [
                    "Panelnya jendela biasa yang selalu di atas. Orang yang lihat layar yang kamu bagiin atau rekamannya ikut lihat panelnya, dan Gesit nggak nyembunyiin itu.",
                    "Obrolannya ditulis ke file di laptopmu. Kasih tahu yang lain kalau omongannya ditulis, dan minta izin dulu kalau aturannya mengharuskan.",
                ],
            },
            {
                h2: "Yang perlu kamu tahu sebelum rapat pertama",
                p: [
                    "Assist mati sampai kamu nyalain. Suaranya diubah jadi teks di laptopmu, dan obrolannya baru dikirim ke AI yang kamu pakai waktu kamu klik gelembung atau ngetik pertanyaan di panel. Catatannya ada di folder Documents, di dalam folder Gesit.",
                    "Gesit ngerti {languages}, jadi rapat bahasa Indonesia juga ikut ditulis. Pertanyaan yang kamu ketik di panel boleh bahasa apa aja yang dingerti AI-mu.",
                    "Suara orang lain dia dengar dari suara laptopmu, dan itu baru bisa di Linux. Di Windows dan Mac dia cuma dengar mikrofonmu, dan kamu bisa ngetik di panelnya.",
                    "Coba dulu di rapat yang nggak terlalu penting.",
                ],
                steps: [
                    "Buka Gesit dan pilih Assist di menu tray, di Home, atau jalanin `gesit mode assist`.",
                    "Tulis di panel obrolannya soal apa, atau seret satu file ke situ.",
                    "Klik gelembung yang kamu butuhin, atau ketik pertanyaanmu di bawahnya.",
                    "Matiin Assist di akhir, lalu AI-mu nulis catatannya.",
                ],
            },
        ],
        faq: [
            {
                q: "Dia ikut masuk ke rapat sebagai bot?",
                a: "Nggak. Dia jalan di laptopmu sendiri dan nggak ada yang ikut masuk ke rapatnya.",
            },
            {
                q: "Bisa buat rapat bahasa Indonesia?",
                a: "Bisa. Centang bahasa Indonesia di halaman Models. Kalimat yang campur sama bahasa Inggris hasilnya masih kurang bagus.",
            },
            {
                q: "Dia bakal ngejalanin omongan orang di rapat?",
                a: "Nggak. Selama Assist nyala, dia cuma ngerjain yang diawali namanya.",
            },
            {
                q: "Rapatnya direkam?",
                a: "Suaranya nggak disimpan. Yang dibilang orang ditulis jadi teks di file di laptopmu, dan kalau nggak ada yang ngomong, filenya nggak disimpan.",
            },
        ],
        next: [
            "asisten-suara-laptop",
            "pakai-laptop-dari-aplikasi-ai",
            "apa-itu-ai-agent",
        ],
    },
    {
        slug: "asisten-suara-laptop",
        label: "Asisten suara buat laptop",
        title: "Asisten suara laptop yang bisa kerja di aplikasimu | Gesit",
        description:
            "Asisten suara buat laptop Windows, Mac, dan Linux. Kamu tinggal ngomong, Gesit yang buka aplikasi, ngeklik, dan ngetik langsung di layar laptopmu.",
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
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Login pakai email yang dipakai buat beli Gesit.",
                    "Pilih AI-mu di halaman Models, dan centang bahasa yang kamu pakai.",
                    "Di halaman System, pilih mikrofonmu.",
                    "Coba satu permintaan kecil dulu, misalnya bilang buka kalkulator.",
                ],
            },
            {
                h2: "Kapan belum cocok",
                p: [
                    "Dia bisa salah dengar dan bisa salah baca jendela yang penuh tombol. Jawabannya juga berupa teks, jadi dia nggak ngomong balik.",
                    "Dia ngerti {languages}. Bahasa yang mirip, kayak Indonesia dan Melayu, kadang masih ketuker. Tombol dan pengaturannya dalam bahasa Inggris.",
                    "Gesit dibuat di dan buat Linux. Installer Windows dan Mac masih lebih jarang dicoba.",
                ],
            },
        ],
        faq: [
            {
                q: "Berapa harga asisten suara laptop ini?",
                a: "Sekali bayar Rp49.000 buat lima komputer. Kalau kamu pakai model AI online, penyedianya bisa narik biaya pemakaian.",
            },
            {
                q: "Bisa dipanggil pakai nama?",
                a: "Bisa. Bilang aja mulai sekarang namamu Jarvis. Kata panggilan yang wajib di awal tiap permintaan ditulis di file pengaturannya, `wake_word` di bagian `[voice]`.",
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
            "asisten-rapat-di-laptop",
            "aplikasi-ai-gratis-untuk-laptop",
        ],
    },
    {
        slug: "kontrol-laptop-pakai-suara",
        label: "Kontrol laptop pakai suara",
        title: "Cara kontrol laptop pakai suara, Windows dan Mac | Gesit",
        description:
            "Cara kontrol laptop pakai suara di Windows, Mac, dan Linux. Mulai dari fitur bawaan yang gratis sampai Gesit, yang nerima permintaan utuh.",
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
                            "Bisa, diucapin dan diketik",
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
                    "Unduh dan pasang Gesit, lalu buka.",
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Login pakai email yang dipakai buat beli.",
                    "Pilih AI-mu di halaman Models dan centang bahasa yang kamu pakai. Modelnya harus bisa baca gambar.",
                    "Izinin mikrofon dan layar waktu laptopmu nanya.",
                    "Ngomong permintaan pertamamu, misalnya buka kalkulator.",
                ],
            },
            {
                h2: "Biar hasilnya bagus",
                p: [
                    "Sebut nama aplikasi dan hasil yang kamu mau, kayak lagi minta tolong ke teman kantor. Hindari lima permintaan sekaligus dalam satu kalimat.",
                    "Kalau sering salah dengar, coba headset. Waktu kamu benerin nama yang salah dengar, Gesit nyatet kata itu buat lain kali.",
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
            "cara-mengetik-dengan-suara-di-laptop",
        ],
    },
    {
        slug: "pakai-laptop-tanpa-mouse",
        label: "Pakai laptop tanpa mouse",
        title: "Pakai laptop tanpa mouse, cukup pakai suara | Gesit",
        description:
            "Touchpad rusak, tangan lagi sibuk, atau capek megang mouse? Ini cara pakai laptop tanpa mouse pakai keyboard, fitur bawaan, dan asisten suara.",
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
                    "Gesit gerakin pointer buat kamu. Kamu bisa minta pakai bahasa Indonesia. Waktu dia nanya boleh atau nggak, jawab aja ya atau tidak pakai suara.",
                ],
            },
            {
                h2: "Pasang Gesit tanpa mouse",
                p: ["Ini bisa dikerjain dari keyboard semua."],
                steps: [
                    "Buka halaman ini di browser, tekan Tab sampai tombol unduh, lalu Enter.",
                    "Buka file yang diunduh dari folder Downloads dengan panah dan Enter.",
                    "Cari Gesit dari menu aplikasi, lalu Enter.",
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Login pakai email yang dipakai buat beli.",
                    "Pilih AI-mu dan bahasamu di halaman Models, dan mikrofon di halaman System, pakai Tab dan Spasi.",
                ],
            },
            {
                h2: "Kalau kamu butuh ini tiap hari",
                p: [
                    "Buat yang memang nggak bisa pakai mouse, pakai fitur aksesibilitas bawaan sebagai alat utama. Voice access di Windows 11 dan Voice Control di Mac udah dites jauh lebih luas.",
                    "Gesit cocok jadi tambahan buat kerjaan yang langkahnya panjang. Dia bisa salah, jadi jangan dijadiin satu-satunya cara.",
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
                a: "Nggak. Dia yang ngeklik sendiri.",
            },
            {
                q: "Bisa sepakatin kata pendek?",
                a: "Bisa. Misalnya next dan back waktu presentasi. Begitu katanya kedengeran, tombolnya langsung dipencet tanpa nanya ke AI dulu.",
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
        lead: "Chatbot ngasih tahu caranya, lalu kamu yang ngerjain. Agen desktop ngerjain langsung di depan matamu. Gesit termasuk yang kedua.",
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
                a: "Ada, namanya agen desktop. Gesit salah satunya.",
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
            "ai-di-browser-sendiri",
            "aplikasi-ai-gratis-untuk-laptop",
            "pakai-laptop-tanpa-mouse",
        ],
    },
    {
        slug: "cara-mengunduh-ai-di-laptop",
        label: "Cara mengunduh AI di laptop",
        title: "Bagaimana cara mengunduh AI di laptop? | Gesit",
        description:
            "Bagaimana cara mengunduh AI di laptop? Kenali dulu tiga jenisnya, lalu ikuti langkah pasang di Windows, Mac, dan Linux dengan aman.",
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
                    "Buka Gesit dari menu Start.",
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Login pakai email yang dipakai buat beli, lalu pilih AI-mu dan centang bahasamu di halaman Models.",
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
                    "Peringatan pembuat nggak dikenal muncul karena file kami belum pakai sertifikat berbayar. Peringatan itu wajar dicurigai, jadi unduh cuma dari situs ini dan cocokin SHA-256 di catatan rilis.",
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
                a: "File buat bahasamu diunduh sekali waktu Gesit pertama kali dengerin, sekitar 35 MB buat bahasa Indonesia.",
            },
            {
                q: "Apakah harus bayar?",
                a: "Installer Gesit bisa diunduh gratis, dan buat pakai Gesit sekali bayar Rp49.000. Model AI online bisa berbayar, tergantung penyedianya.",
            },
            {
                q: "Cara hapusnya gimana?",
                a: "Sama kayak aplikasi lain, dari pengaturan aplikasi di Windows, tarik ke Trash di Mac, atau lewat pengelola paket di Linux.",
            },
        ],
        next: [
            "aplikasi-ai-gratis-untuk-laptop",
            "asisten-suara-laptop",
            "ai-lokal-di-laptop",
        ],
    },
    {
        slug: "aplikasi-ai-gratis-untuk-laptop",
        label: "Aplikasi AI gratis buat laptop",
        title: "Aplikasi AI apa yang gratis untuk laptop? | Gesit",
        description:
            "Aplikasi AI apa yang gratis untuk laptop? Kenali arti gratisnya, jenis aplikasinya, dan mana yang cocok buat nulis, kerja di aplikasi lain, atau data rahasia.",
        h1: "Aplikasi AI apa yang gratis untuk laptop?",
        lead: "Ada banyak, tapi arti gratisnya beda-beda. Ini cara bedain dan milih sesuai kebutuhanmu. Gesit, yang bikin halaman ini, adalah aplikasi berbayar.",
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
                    "Buat ngerjain sesuatu di aplikasi lain, kamu butuh agen desktop. Ada yang pakai langganan, dan Gesit sekali bayar. Buat data rahasia, jalanin model di laptop sendiri.",
                ],
            },
            {
                h2: "Pilihan gratis yang patut dicoba duluan",
                p: [
                    "Buat perintah suara, Voice access di Windows 11 dan Voice Control di Mac udah jadi bawaan sistem. Buat ngoding ada OpenCode yang kodenya terbuka dan bisa pakai model gratis.",
                    "Buat model yang jalan di laptop sendiri, Ollama dan LM Studio bisa diunduh gratis. Pastikan aja laptopmu cukup kuat buat jalanin modelnya.",
                    "Kalau Gesit, aplikasinya berbayar. Harganya Rp49.000 sekali bayar buat lima komputer, dan dia pakai AI yang udah kamu punya.",
                ],
            },
            {
                h2: "Mulai tanpa keluar uang",
                p: [
                    "Urutan ini bikin uangmu tetap aman di kantong selama mungkin.",
                ],
                steps: [
                    "Pakai chatbot di browser buat nulis dan tanya-tanya.",
                    "Nyalain kontrol suara bawaan yang udah ada di laptopmu.",
                    "Coba model lokal kalau datamu nggak boleh keluar dari laptop.",
                    "Baru bayar aplikasi kalau masih ada kerjaan harian yang bikin repot.",
                ],
            },
        ],
        faq: [
            {
                q: "Aplikasi AI gratis buat Windows 11 apa aja?",
                a: "Chatbot di browser, aplikasi Gemini dari Google, dan Voice access buat perintah suara.",
            },
            {
                q: "Gratis berarti dataku dijual?",
                a: "Nggak selalu, jadi baca dulu kebijakan privasinya. Beberapa model gratis mungkin pakai yang kamu kirim buat latihan.",
            },
            {
                q: "Ada yang gratis dan bisa offline?",
                a: "Ada. Ollama dan LM Studio bisa jalanin model tanpa internet sesudah modelnya diunduh.",
            },
            {
                q: "Bisa dipakai buat kantor?",
                a: "Cek lisensi tiap aplikasinya, dan cek juga aturan kantormu soal ngirim gambar layar atau berkas ke model AI.",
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
        title: "Cara membuat Jarvis di laptop, tanpa ngoding | Gesit",
        description:
            "Cara membuat Jarvis di laptop tanpa ngoding. Kasih nama, pasang kata panggilan, pilih AI-mu, lalu suruh dia buka aplikasi dan ngetik buat kamu.",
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
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Masuk pakai email yang kamu pakai waktu beli.",
                    "Di halaman Models, pilih AI yang udah kamu punya atau model lokal, dan centang bahasa yang kamu pakai.",
                    "Bilang mulai sekarang namamu Jarvis.",
                    'Kalau mau dia cuma dengar yang diawali Jarvis, tulis `wake_word = "jarvis"` di bagian `[voice]` file pengaturannya.',
                    "Bilang Jarvis, buka kalkulator lalu tambah 128 sama 64.",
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
                    "Gesit nggak pakai daftar perintah. Dia lihat layar dan nyari langkahnya sendiri. Kodenya tertutup, jadi kalau kamu emang mau ngoprek kode, bikin sendiri aja.",
                ],
            },
            {
                h2: "Biar nggak kepanggil terus",
                p: [
                    "Tanpa kata pembangkit, semua yang kedengeran dianggap permintaan. Kalau ada orang lain di ruangan atau ada video yang lagi jalan, pasang kata pembangkit di file pengaturannya atau matiin mode dengerin.",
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
                q: "Berapa harga Jarvis di laptop ini?",
                a: "Gesit sekali bayar Rp49.000. Model AI online bisa berbayar, tergantung penyedianya.",
            },
            {
                q: "Bisa di HP Android?",
                a: "Nggak. Gesit cuma buat laptop dan komputer.",
            },
            {
                q: "Laptop kentang kuat?",
                a: "Kalau modelnya online, laptopmu cuma ngubah suaramu jadi teks.",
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
                    "Unduh Gesit, lalu buka.",
                    "Pas pertama kali dibuka, baca lima baris soal apa yang Gesit kerjain dan apa yang keluar dari komputermu, lalu nyalain satu per satu.",
                    "Masuk pakai email yang kamu pakai waktu beli.",
                    "Pilih AI yang bisa baca gambar di halaman Models, dan centang bahasa yang kamu pakai.",
                    "Tulis kata panggilannya sebagai `wake_word` di bagian `[voice]` file pengaturannya. Hindari Ok Google, soalnya HP-mu ikut nyaut.",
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
                a: "Nggak. Kamu masuk ke Gesit pakai email yang kamu pakai waktu beli, dan itu boleh alamat email mana aja.",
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
                        ["Gesit", "Ada", "Nulis lewat permintaan"],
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
                    "Dikte nulis persis kata yang kamu ucapin. Gesit nerima permintaan, misalnya buka email ke Bu Rina dan tulis kalau rapatnya pindah ke hari Kamis jam sepuluh. Dia yang nyari jendelanya dan ngetik. Kamu bisa ngomong pakai bahasa Indonesia.",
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
                    "Di situ Gesit bisa bantu. Buka dokumennya, lalu minta dia nebelin judul atau nyimpen dengan nama baru. Dia lihat jendelanya dan ngeklik menunya. Coba dulu di salinan dokumen, soalnya dia bisa salah.",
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
            "kontrol-laptop-pakai-suara",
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
                    "Kalau yang kamu butuhin itu kerjaannya beres, minta Gesit. Dia bisa buka aplikasi, ngeklik kolom, dan ngetik isinya dari permintaan yang kamu ucapin dalam bahasa Indonesia.",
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
                    "Di Gesit, mikrofonnya dipilih di halaman System. Bar di layar nampilin kata yang dia dengar, jadi ketahuan dia salah dengar atau salah ngerti.",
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
                a: "Ada. OpenCode gratis dan kodenya terbuka. Model AI-nya bisa gratis atau berbayar, tergantung pilihanmu.",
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
                    "Ollama buka layanan di laptopmu di alamat `http://localhost:11434`. Di halaman Models Gesit, pilih API sendiri dan isi alamat itu dengan akhiran `/v1`, lalu tulis nama modelnya.",
                    "Pilih model yang bisa baca gambar, soalnya Gesit kerja dari gambar layar. Di situs Ollama modelnya bertanda vision. Kabarin kalau ada yang aneh.",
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
                    "Gesit nggak terikat satu AI. Kamu bisa pakai Codex dengan akun OpenAI-mu, AI lain, atau model di laptop sendiri. Kamu tinggal minta pakai suara di Windows, Mac, dan Linux.",
                    "Kalau kamu udah nyaman sama ChatGPT dan laptopmu didukung, Computer Use dari OpenAI lebih matang.",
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
                    "Gesit nerima permintaan utuh, lalu ngeklik dan ngetik di layar. Kamu bisa ngomong atau ngetik pakai bahasa Indonesia. Pertanyaannya bisa dijawab dengan bilang ya atau tidak. Itu bisa ngurangin jumlah klik kalau tanganmu cepat capek atau sakit.",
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
        lead: "Aplikasi yang nyala seharian mestinya nggak bikin laptop kerja seharian. Gesit itu satu program, dan dia baru lihat layar kalau ada yang berubah.",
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
                    "Yang pertama ngubah suara jadi teks. Ini jalan di prosesor laptopmu waktu kamu ngomong. Di Windows dan Mac kamu juga bisa pilih pengenal suara bawaan sistemnya. Yang kedua mikir harus klik apa, dan itu kerjaan model AI. Kalau modelnya online, yang kerja komputer penyedianya. Kalau modelnya lokal, laptopmu yang kerja, dan modelnya bakal jadi yang paling berat di situ.",
                ],
            },
            {
                h2: "Setelan buat laptop lama",
                p: ["Cukup diatur sekali di awal."],
                steps: [
                    "Di halaman Models, pilih model AI online, atau aplikasi AI yang udah kamu punya.",
                    "Pasang kata pemanggil di file pengaturannya, `wake_word` di bagian `[voice]`, biar obrolan orang di ruangan nggak dianggap permintaan.",
                    "Matiin mode dengerin kalau lagi nggak dipakai. Permintaannya masih bisa diketik.",
                ],
            },
            {
                h2: "Yang belum bisa kami bilang",
                p: [
                    "Di Windows dan Mac, Gesit harus lihat layarnya sendiri selama ada yang jalan, dan pemakaiannya di sana masih lebih jarang dicoba.",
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
