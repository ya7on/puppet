"""Measure peak resident memory of release-mode checks with shared rotation tracks."""

import os
from pathlib import Path
import statistics
import subprocess
import sys
from tempfile import TemporaryDirectory


def peak_mib(model):
    with subprocess.Popen(["target/release/puppet", "check", model],
                          stdout=subprocess.DEVNULL) as process:
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        if process.returncode:
            raise SystemExit(f"check failed for {model}")
    # macOS reports bytes. Linux reports KiB.
    return usage.ru_maxrss / (1024 ** 2 if sys.platform == "darwin" else 1024)


def main():
    # Each interval needs all 4096 allowed steps of 120 degrees each.
    keys = "".join(f"[{i} {491520 * (i % 2)}]" for i in range(33))
    source = ('Model {input:ball output:"ball.glb"}\n'
              'Sphere ball {radius:1}\n'
              'Track spin {target:ball parameter:"rotation_y" keys:[' + keys + ']}\n')
    with TemporaryDirectory() as directory:
        model = Path(directory) / "shared.puppet"
        for clips in [1, 8]:
            model.write_text(source + "Animation {tracks:[spin]}\n" * clips, encoding="utf-8")
            peak = statistics.median(peak_mib(model) for _ in range(3))
            print(f"{clips} clips, median peak RSS {peak:.2f} MiB")


if __name__ == "__main__":
    main()
