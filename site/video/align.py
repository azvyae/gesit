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

# Start and end in the recording (as in src/script.ts and, for "x", src/quick.tsx), and the line spelled as it sounds.
LINES = {
"en":[
 (0.09,4.49,"samtaims wan smol thing on yor kampyuter teiks a dazen kliks and thri difrent eps"),
 (4.78,7.74,"wel nau ther iz gesit yu jast sei it"),
 (8.11,11.29,"sei yu ask it tu open the kalkyuleiter and ed wan twenti eit and siksti for"),
 (11.63,16.0,"gesit luks at yor skrin opens thi ep and taips for yu thi anser wan nainti tu"),
 (16.66,21.84,"wen a step iz riski laik deliting failz gesit stops and asks ferst yu meik the kol"),
 (22.32,26.13,"yor vois bikamz tekst on yor oun kampyuter and yu chuz thi ei ai model bihaind it"),
 (26.45,29.78,"and gesit iz fri and open sors for windouz mek and linuks"),
],
"id":[
 (0.04,4.35,"buat satu hal kecil di leptop kadang kamu harus klik belasan kali dan pindah pindah aplikasi"),
 (4.63,7.53,"nah sekarang ada gesit kamu tinggal ngomong"),
 (7.75,12.04,"misalnya kamu minta dia buka kalkulator terus tambahin seratus dua puluh delapan sama enam puluh empat"),
 (12.4,17.0,"gesit lihat layarmu buka aplikasinya lalu ngetik sendiri hasilnya seratus sembilan puluh dua"),
 (17.43,21.93,"kalau langkahnya berisiko misalnya hapus fail gesit berhenti dan nanya dulu kamu yang mutusin"),
 (22.36,26.33,"suaramu diubah jadi teks di komputermu sendiri dan model ei ai nya bebas kamu pilih"),
 (26.65,30.38,"dan gesit gratis open sors buat windous mek dan linuks"),
],
"x":[
 (0.15,6.33,"open a folder skrol serch kopi peist seiv as ug hu has taim for that"),
 (6.68,8.22,"there iz an izier wei"),
 (8.55,10.68,"mit gesit yu jast sei it"),
 (11.02,13.35,"open the kalkyuleiter and ed wan twenti eit and siksti for"),
 (13.63,14.77,"bum wan nainti tu"),
 (15.29,16.11,"rineim failz"),
 (16.22,17.01,"swich tu dark moud"),
 (17.18,17.81,"open yor nouts"),
 (17.95,18.67,"plei sam myuzik"),
 (18.88,19.65,"faind that resipi"),
 (20.01,21.45,"iven rait a thenk yu nout"),
 (21.79,23.45,"iz it riski it asks yu ferst"),
 (23.77,25.78,"and it werks with thi ei ai yu olredi hev"),
 (26.01,26.67,"klod koud"),
 (26.71,27.3,"koudeks"),
 (27.34,27.97,"open koud"),
 (27.99,28.75,"antigreviti"),
 (28.8,29.73,"an ei pi ai ki"),
 (29.8,30.95,"iven a loukal model"),
 (31.21,32.67,"windouz mek and linuks"),
 (32.88,33.97,"fri and open sors"),
 (34.3,35.5,"vizit this link for informeishen"),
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
