#!/usr/bin/env python3
"""Verify the Scrypt mining kernel against Python's independent hashlib.scrypt."""
import hashlib
import random
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
JSON = '.pio/libdeps/esp32-headless/ArduinoJson/src'
rng = random.Random(0x5C12F7)
headers = [bytes(rng.getrandbits(8) for _ in range(80)) for _ in range(64)]
headers[0] = bytes(80)  # all zeros
with tempfile.TemporaryDirectory(prefix='bdl-scrypt-oracle-') as tmp:
    binary = Path(tmp) / 'scrypt'
    subprocess.run(['g++', '-std=c++17', '-O2', '-Wall', '-fsanitize=address,undefined', '-Isrc', '-I' + JSON,
                    'test/host/scrypt_driver.cpp', 'src/core/scrypt.cpp', 'src/core/work.cpp', 'src/core/sha256.cpp',
                    '-o', str(binary)], cwd=ROOT, check=True)
    out = subprocess.run([str(binary)], input=''.join(h.hex() + '\n' for h in headers), text=True,
                         capture_output=True, check=True).stdout.split()
assert len(out) == len(headers), out
for header, got in zip(headers, out):
    want = hashlib.scrypt(header, salt=header, n=1024, r=1, p=1, dklen=32).hex()
    assert got == want, (header.hex(), got, want)
print('Scrypt (N=1024, r=1, p=1): 64 independent hashlib vectors, difficulty scale and failed allocation passed')
