import type { Guide } from "./types";

const voiceAccess = {
    name: "Microsoft, Set up voice access",
    url: "https://support.microsoft.com/en-us/accessibility/windows/voice-access/set-up-voice-access",
};

export const id: readonly Guide[] = [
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
                    "Kalau permintaannya berubah di tengah jalan, ngomong aja lagi. Permintaan baru langsung gantiin yang lama.",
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
                    "Pilih mikrofon di bagian Voice.",
                    "Coba satu permintaan kecil dulu, misalnya buka kalkulator.",
                ],
            },
            {
                h2: "Kapan belum cocok",
                p: [
                    "Gesit masih versi 0.1.1. Dia bisa salah dengar dan bisa salah baca jendela yang penuh tombol. Jawabannya juga berupa teks, jadi dia nggak ngomong balik.",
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
                            "Bisa, campur Inggris juga",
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
                    "Tulis bahasa yang kamu pakai di bagian Voice, misalnya Indonesia dan Inggris.",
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
                    "Banyak mesin suara minta kamu milih satu bahasa. Begitu kalimatnya campur, hasilnya ngaco. Di Gesit kamu bisa nulis dua bahasa sekaligus, dan dia milih di antara dua itu tiap kali kamu ngomong.",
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
                p: ["Semuanya jalan di laptopmu sendiri."],
                table: {
                    head: ["Mesin", "Bahasa Indonesia", "Catatan"],
                    rows: [
                        ["Whisper", "Bisa", "Udah ada di versi Mac dan Linux"],
                        [
                            "Qwen3-ASR",
                            "Bisa",
                            "Pilihan buat Windows, unduhannya sekitar 1 GB",
                        ],
                        ["Parakeet", "Nggak", "Khusus bahasa Inggris"],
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
                q: "Di Windows harus pilih mesin suara yang mana?",
                a: "Qwen3-ASR kalau kamu pakai bahasa Indonesia. Pilih di Settings bagian Voice.",
            },
            {
                q: "Rekaman suaraku dikirim ke mana?",
                a: "Nggak ke mana-mana. Suaranya jadi teks di laptopmu, lalu teksnya yang dikirim ke model AI pilihanmu bareng gambar layar.",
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
                q: "Bisa main game pakai suara?",
                a: "Nggak cocok. Ada jeda tiap permintaan karena model AI-nya mikir dulu.",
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
                a: "Bisa. Kasih permintaan baru, pakai tombol Stop, atau jalanin `gesit stop`.",
            },
            {
                q: "Dia jalan waktu aku nggak ada?",
                a: "Dia kerja cuma waktu diminta. Kalau layarnya dikunci, dia berhenti.",
            },
            {
                q: "Bisa ngerjain captcha atau curang di game?",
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
                a: "Installer Gesit kurang dari 10 MB. Mesin suaranya diunduh terpisah, mulai dari 60 MB buat Whisper sampai sekitar 1 GB buat Qwen3-ASR.",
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
                    "Buat nulis dan tanya jawab, versi gratis chatbot di browser udah cukup. Buat ngetik pakai suara, coba fitur dikte bawaan Windows dengan tombol Windows dan H.",
                    "Buat ngerjain sesuatu di aplikasi lain, kamu butuh agen desktop kayak Gesit. Buat data rahasia, jalanin model di laptop sendiri.",
                ],
            },
            {
                h2: "Apa yang gratis dari Gesit",
                p: [
                    "Semua fiturnya, buat pribadi maupun kerjaan. Nggak ada akun, iklan, atau paket berbayar. Suara jadi teks juga jalan di laptopmu tanpa biaya.",
                    "Yang bisa berbayar cuma model AI-nya. Kalau kamu udah punya langganan agen CLI atau kunci API, pakai itu. Kalau laptopmu kuat, pakai model lokal dan nggak ada tagihan pemakaian.",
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
                a: "Di Gesit nggak. Dia nggak punya akun atau analitik, dan kodenya bisa dicek siapa aja.",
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
];
