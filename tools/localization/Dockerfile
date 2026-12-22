# Optional offline neural translation; never part of the rewritten game runtime.
FROM rust:1.100.1-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d
RUN apt-get update && apt-get install -y --no-install-recommends python3-venv \
    && rm -rf /var/lib/apt/lists/* \
    && python3 -m venv /opt/venv \
    && /opt/venv/bin/pip install --no-cache-dir ctranslate2==4.6.0 sentencepiece==0.2.0
COPY references/tool-downloads/translate-zh_en-1_9.argosmodel /tmp/zh-en.argosmodel
RUN /opt/venv/bin/python -c 'import zipfile,pathlib,hashlib; p=pathlib.Path("/tmp/zh-en.argosmodel"); assert hashlib.sha256(p.read_bytes()).hexdigest()=="62e7af5a3a48b530e47b7b3e5c78c2de79073ecd815750d2bf3ab35b4a67da2d"; z=zipfile.ZipFile(p); assert all(not pathlib.PurePosixPath(n).is_absolute() and ".." not in pathlib.PurePosixPath(n).parts for n in z.namelist()); z.extractall("/opt/argos"); p.unlink()'
ENV PATH=/opt/venv/bin:$PATH OMP_NUM_THREADS=4
WORKDIR /work
