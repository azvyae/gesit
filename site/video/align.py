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
 (0,5.0,"yor ei ai ep kan tel yu hau tu du samthing on yor kampyuter bat the kliking iz stil yors"),
 (5.31,9.85,"wel nau ther iz gesit it givz yor ei ai hendz aiz end irz"),
 (10.28,15.06,"taip or sei wat yu nid in thi ei ai ep yu olredi yuz laik filing in a form from a spredshit"),
 (15.34,21.18,"yor ei ai daz the thinking gesit luks at yor skrin kliks end taips iven in yor oun brauzer"),
 (21.41,26.46,"bifor it sendz peiz or dilits enithing gesit stops end asks ferst yu meik the kol"),
 (26.85,30.76,"in a miting asist sez wat waz jast sed in plein werdz so yu ken kech ap"),
 (31.1,34.98,"end gesit iz fri end open sors for windouz mek end linuks"),
],
"id":[
 (0.2,4.41,"ei ai kamu bisa jelasin cara ngerjain sesuatu di leptop tapi yang ngeklik tetap kamu"),
 (4.61,10.48,"nah sekarang ada gesit dia jadi tangan mata dan telinga buat ei ai kamu"),
 (10.81,17.02,"ketik atau ngomong aja di aplikasi ei ai yang udah kamu pakai misalnya isi formulir dari data di spredshit"),
 (17.43,23.15,"ei ai kamu yang mikir gesit lihat layarmu ngeklik dan ngetik termasuk di brauser kamu sendiri"),
 (23.5,29.0,"sebelum ngirim bayar atau hapus apa pun gesit berhenti dan nanya dulu kamu yang mutusin"),
 (29.38,34.89,"lagi rapat asis nyebutin ulang yang barusan dibahas pakai kata kata sederhana biar kamu bisa nyusul"),
 (35.2,39.38,"dan gesit gratis open sors buat windous mek dan linuks"),
],
"x":[
 (0,6.2,"yor ei ai telz yu wat tu klik open this kopi thet peist it ther ug wai iz the kliking stil yors"),
 (6.33,7.8,"ther iz en izier wei"),
 (8.13,10.66,"mit gesit hendz for yor ei ai"),
 (11.02,12.8,"ask yor ei ai ep tu fil in thet form"),
 (12.91,14.04,"bum dan"),
 (14.28,15.385,"fil in formz"),
 (15.4,16.46,"taidi yor failz"),
 (16.467,17.4,"rineim foutouz"),
 (17.5,18.44,"werk in yor brauzer"),
 (18.55,19.48,"teik miting nouts"),
 (19.58,20.63,"iven sei it aut laud"),
 (21.03,22.78,"iz it riski it asks yu ferst"),
 (23.1,25.3,"end it werks with thi ei ai yu olredi hev"),
 (25.65,26.31,"klod koud"),
 (26.43,26.99,"koudeks"),
 (27.07,27.64,"open koud"),
 (27.69,28.4,"antigreviti"),
 (28.59,29.33,"ti thri koud"),
 (29.5,31.05,"enithing thet spiks em si pi"),
 (31.45,32.87,"windouz mek end linuks"),
 (33.09,34.31,"fri end open sors"),
 (34.55,36.03,"vizit this link for informeishen"),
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
