"""Run with the directory containing the four original MNIST IDX gzip archives."""
import gzip
import hashlib
import sys
from pathlib import Path

import numpy as np

source = Path(sys.argv[1])
target = Path(__file__).resolve().parents[1] / "public" / "mnist"
target.mkdir(exist_ok=True, parents=True)


def read(name, checksum, header):
    data = (source / (name + ".gz")).read_bytes()
    if hashlib.md5(data).hexdigest() != checksum:
        raise ValueError("Unexpected archive " + name)
    return np.frombuffer(gzip.decompress(data), dtype=np.uint8, offset=header)


for split, count, images, labels in [
    ("train", 6000, "f68b3c2dcbeaaa9fbdd348bbdeb94873", "d53e105ee54ea40749a09fcbcd1e9432"),
    ("t10k", 1000, "9fb629c4189551a2d022fa330f9573f3", "ec29112dd5afa0611ce80d1b7f02629c"),
]:
    x = read(split + "-images-idx3-ubyte", images, 16)
    y = read(split + "-labels-idx1-ubyte", labels, 8)
    pooled = x.reshape(-1, 14, 2, 14, 2)[:count].mean(axis=(2, 4))
    np.column_stack((y[:count], pooled.reshape(count, 196))).astype("uint8").tofile(
        target / (split + ".bin")
    )
