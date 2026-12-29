# MNIST subset

MNIST handwritten digits by Yann LeCun, Corinna Cortes and Christopher J.C. Burges.
IDX archives retrieved from [fgnt/mnist](https://github.com/fgnt/mnist).
Run `python3 web-app/scripts/prepare_mnist.py /path/to/archives` with NumPy to reproduce.

First 6,000 training and first 1,000 test examples, in source order.
Each record contains one label byte followed by 196 grayscale bytes in row-major order.
Each pixel is the mean of a 2 × 2 block, rounded down. The test split is used only for evaluation.
