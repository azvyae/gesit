"""Finds when each sound is said in the narrator's recordings and writes src/sounds.json, which moves her mouth.

Run by hand after a new recording, outside this package (torch is large; the model is 1.2 GB and goes to TORCH_HOME):
uv venv v && uv pip install --python v torch==2.8.0 torchaudio==2.8.0 librosa && v/bin/python align.py
"""

import json
from pathlib import Path

import librosa
import numpy as np
import torch
import torchaudio

here = Path(__file__).parent

# Start and end in the recording (as in src/script.ts), and the line spelled as it sounds.
LINES = {
"en":[
 (0.8,5.5,"samtaims wan smol thing on yor kampyuter teiks a dazen kliks and thri difrent eps"),
 (5.6,8.85,"wel nau ther iz gesit yu jast sei it"),
 (10.22,14.95,"sei yu ask it tu open the kalkyuleiter and ed wan twenti eit and siksti for"),
 (15.38,20.6,"gesit luks at yor skrin opens thi ep and taips for yu thi anser iz wan nainti tu"),
 (20.86,27.0,"wen a step iz riski laik deliting failz gesit stops and asks ferst yu meik the kol"),
 (27.31,31.9,"yor vois bikamz tekst on yor oun kampyuter and yu chuz thi ei ai model bihaind it"),
 (32.22,39.5,"gesit iz fri and open sors for windouz mek and linuks daunloud it nau at gesit dot azvya dot dev"),
],
"id":[
 (0,5.83,"buat satu hal kecil di leptop kadang kamu harus klik belasan kali dan pindah pindah aplikasi"),
 (5.87,9.2,"nah sekarang ada gesit kamu tinggal ngomong"),
 (9.33,16.15,"misalnya kamu minta dia buka kalkulator terus tambahin seratus dua puluh delapan sama enam puluh empat"),
 (16.36,22.3,"gesit lihat layarmu buka aplikasinya lalu ngetik sendiri hasilnya seratus sembilan puluh dua"),
 (22.6,28.7,"kalau langkahnya berisiko misalnya hapus fail gesit berhenti dan nanya dulu kamu yang mutusin"),
 (28.75,34.05,"suaramu diubah jadi teks di komputermu sendiri dan model ei ai nya bebas kamu pilih"),
 (34.25,41.7,"gesit gratis dan open sors buat windous mek dan linuks unduh sekarang di gesit titik azvya titik dev"),
]}

bundle = torchaudio.pipelines.MMS_FA
model = bundle.get_model(with_star=False)
tokenize, align = bundle.get_tokenizer(), bundle.get_aligner()
out = {}
for tongue, lines in LINES.items():
    wave, _ = librosa.load(here / f"public/voice-{tongue}.mp3", sr=16000, mono=True)
    loud = librosa.feature.rms(y=wave, frame_length=640, hop_length=160)[0]
    sounds = []
    for start, end, text in lines:
        words = text.split()
        first = max(0, start - 0.05)
        piece = torch.tensor(wave[int(first * 16000) : int((end + 0.1) * 16000)])[None]
        with torch.inference_mode():
            emission, _ = model(piece)
        step = piece.shape[1] / emission.shape[1] / 16000
        for word, spans in zip(words, align(emission[0], tokenize(words))):
            for n, (name, span) in enumerate(zip(word, spans)):
                at = round(first + span.start * step, 2)
                sounds.append([name, at, int(n == len(word) - 1)])
    peak = np.percentile(loud, 97)
    out[tongue] = {
        "loud": [round(float(min(1, v / peak)), 2) for v in loud[::3]],
        "sounds": sounds,
    }
(here / "src/sounds.json").write_text(json.dumps(out, separators=(",", ":")))
